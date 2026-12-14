//! The commands the interview skill uses: read the coverage maps, record
//! answers and keep track of progress. The skill does the talking; these
//! commands keep the content repo valid.

use std::collections::HashSet;
use std::path::Path;

use anyhow::{Result, ensure};
use clap::Subcommand;
use serde::Serialize;

use crate::answers::{Answer, Answers};
use crate::bank;
use crate::content::Content;
use crate::date;
use crate::progress::{Progress, Status, Update};
use crate::sensitivity::Sensitivity;

#[derive(Subcommand)]
pub enum BankCommand {
    /// List the domains of the interview, in interview order.
    List,
    /// Show the coverage map of one domain.
    Show { domain: String },
}

#[derive(Subcommand)]
pub enum AnswerCommand {
    /// Record an answer; prints its id.
    Add {
        domain: String,
        #[arg(long)]
        question: String,
        #[arg(long)]
        answer: String,
        /// The minimum fact this answer covers.
        #[arg(long)]
        fact: Option<String>,
        /// The thread it belongs to, such as one hobby.
        #[arg(long)]
        thread: Option<String>,
        /// Defaults to the domain's sensitivity.
        #[arg(long, value_enum)]
        sensitivity: Option<Sensitivity>,
    },
    /// Correct an answer after the person reviewed it.
    Amend {
        domain: String,
        id: u32,
        #[arg(long)]
        answer: Option<String>,
        #[arg(long)]
        fact: Option<String>,
        #[arg(long)]
        thread: Option<String>,
        #[arg(long, value_enum)]
        sensitivity: Option<Sensitivity>,
    },
    /// Show the answers of one domain.
    List {
        domain: String,
        /// Only answers older than the domain's `stale_after_days`.
        #[arg(long)]
        stale: bool,
    },
    /// Mark answers as still true today, after the person confirmed them.
    Confirm {
        domain: String,
        #[arg(required = true)]
        ids: Vec<u32>,
    },
    /// All answers of every domain as JSON, for distilling.
    Export,
}

#[derive(Subcommand)]
pub enum InterviewCommand {
    /// Update the progress of a domain.
    Set {
        domain: String,
        #[arg(long, value_enum)]
        status: Option<Status>,
        /// 0 nothing, 1 the minimum facts, 2 deepened, 3 saturated.
        #[arg(long)]
        depth: Option<u8>,
        /// A thread worth coming back to; repeatable.
        #[arg(long)]
        open: Vec<String>,
        /// Close an open thread; repeatable.
        #[arg(long)]
        close: Vec<String>,
        /// A note for the next session; an empty string removes it.
        #[arg(long)]
        note: Option<String>,
    },
}

pub fn bank(command: BankCommand) -> Result<()> {
    match command {
        BankCommand::List => {
            for domain in bank::domains() {
                let optional = if domain.optional { " (optional)" } else { "" };
                println!(
                    "{:<16} {:<20} {}{optional}",
                    domain.id, domain.group, domain.title
                );
            }
        }
        BankCommand::Show { domain } => print!("{}", bank::source(&domain)?),
    }
    Ok(())
}

pub fn answer(content_root: &Path, command: AnswerCommand) -> Result<()> {
    match command {
        AnswerCommand::Add {
            domain,
            question,
            answer,
            fact,
            thread,
            sensitivity,
        } => {
            let bank = bank::domain(&domain)?;
            check_fact(&bank, fact.as_deref())?;
            let mut answers = Answers::load(content_root, &domain)?;
            let new = Answer {
                id: answers.next_id(),
                fact,
                thread,
                question,
                answer,
                sensitivity: sensitivity.unwrap_or(bank.sensitivity),
                date: date::today(),
            };
            new.validate()?;
            println!("{}", new.id);
            answers.items.push(new);
            answers.save(content_root, &domain)
        }
        AnswerCommand::Amend {
            domain,
            id,
            answer,
            fact,
            thread,
            sensitivity,
        } => {
            let bank = bank::domain(&domain)?;
            check_fact(&bank, fact.as_deref())?;
            let mut answers = Answers::load(content_root, &domain)?;
            let item = answers.get_mut(id)?;
            if let Some(answer) = answer {
                item.answer = answer;
            }
            item.fact = fact.or(item.fact.take());
            item.thread = thread.or(item.thread.take());
            item.sensitivity = sensitivity.unwrap_or(item.sensitivity);
            item.date = date::today();
            item.validate()?;
            answers.save(content_root, &domain)
        }
        AnswerCommand::Export => {
            let content = Content::load(content_root)?;
            let cited: HashSet<String> = content
                .context
                .iter()
                .chain(&content.profile)
                .flat_map(|file| file.sources.iter().map(ToString::to_string))
                .collect();
            let mut all = serde_json::Map::new();
            for domain in bank::domains() {
                let answers = Answers::load(content_root, &domain.id)?;
                let items: Vec<ExportedAnswer> = answers
                    .items
                    .into_iter()
                    .map(|answer| ExportedAnswer {
                        cited: cited.contains(&format!("{}#{}", domain.id, answer.id)),
                        answer,
                    })
                    .collect();
                if !items.is_empty() {
                    all.insert(domain.id, serde_json::to_value(items)?);
                }
            }
            println!("{}", serde_json::to_string_pretty(&all)?);
            Ok(())
        }
        AnswerCommand::Confirm { domain, ids } => {
            bank::domain(&domain)?;
            let mut answers = Answers::load(content_root, &domain)?;
            let today = date::today();
            for id in ids {
                answers.get_mut(id)?.date = today.clone();
            }
            answers.save(content_root, &domain)
        }
        AnswerCommand::List { domain, stale } => {
            let bank = bank::domain(&domain)?;
            let today = date::today();
            for item in Answers::load(content_root, &domain)?.items {
                if stale && date::days_between(&item.date, &today)? <= bank.stale_after_days {
                    continue;
                }
                let tags: Vec<&str> = [item.fact.as_deref(), item.thread.as_deref()]
                    .into_iter()
                    .flatten()
                    .collect();
                println!(
                    "#{} [{}] {} {}",
                    item.id,
                    tags.join(", "),
                    item.sensitivity,
                    item.date
                );
                println!("  Q: {}", item.question);
                println!("  A: {}", item.answer);
            }
            Ok(())
        }
    }
}

pub fn interview(content_root: &Path, command: InterviewCommand) -> Result<()> {
    let InterviewCommand::Set {
        domain,
        status,
        depth,
        open,
        close,
        note,
    } = command;
    bank::domain(&domain)?;
    let mut progress = Progress::load(content_root)?;
    progress.domain_mut(&domain).apply(Update {
        status,
        depth,
        open,
        close,
        note,
    })?;
    progress.save(content_root)
}

/// An answer with whether a context or profile file already cites it.
#[derive(Serialize)]
struct ExportedAnswer {
    #[serde(flatten)]
    answer: Answer,
    cited: bool,
}

fn check_fact(domain: &bank::Domain, fact: Option<&str>) -> Result<()> {
    if let Some(fact) = fact {
        let known: Vec<&str> = domain.facts.iter().map(|f| f.id.as_str()).collect();
        ensure!(
            domain.has_fact(fact),
            "`{fact}` is not a fact of `{}` (facts: {})",
            domain.id,
            known.join(", ")
        );
    }
    Ok(())
}
