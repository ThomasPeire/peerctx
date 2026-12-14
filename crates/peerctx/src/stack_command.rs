//! `peerctx stack`: code style per language. The style skill asks the choices
//! of a style bank; these commands record the picks and generate the
//! enforceable file, such as `.editorconfig`.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use clap::Subcommand;
use serde::Serialize;

use crate::config::{Config, Paths};
use crate::content::{Choices, Content};
use crate::git::Repo;
use crate::stack_bank::{self, Choice, StackBank};

#[derive(Subcommand)]
pub enum StackCommand {
    /// Show the stacks of the content repo and the style banks peerctx ships.
    List,
    /// Show the choices of a style bank and what was picked.
    Choices {
        stack: String,
        /// Machine-readable output for the style skill.
        #[arg(long)]
        json: bool,
    },
    /// Record a pick and regenerate the stack's file.
    Choose {
        stack: String,
        choice: String,
        option: String,
    },
    /// Regenerate the stack's file from the picks, for example after an update of peerctx.
    Build { stack: String },
    /// Copy the stack's files into the repo of the current directory, to commit there.
    Copy {
        stack: String,
        /// Replace files that already exist.
        #[arg(long)]
        force: bool,
    },
}

pub fn run(paths: &Paths, command: StackCommand) -> Result<()> {
    let config = Config::load(paths)?;
    let content = Content::load(&config.content)?;
    match command {
        StackCommand::List => list(&content),
        StackCommand::Choices { stack, json } => choices(&content, &stack, json)?,
        StackCommand::Choose {
            stack,
            choice,
            option,
        } => choose(&content, &stack, &choice, &option)?,
        StackCommand::Build { stack } => {
            let picks = &content
                .stacks
                .get(&stack)
                .with_context(|| format!("no stack `{stack}` in the content repo"))?
                .picks;
            let path = build(&content.root, &style_bank(&stack)?, picks)?;
            println!("Wrote {}.", path.display());
        }
        StackCommand::Copy { stack, force } => copy(&content, &stack, force)?,
    }
    Ok(())
}

fn style_bank(stack: &str) -> Result<StackBank> {
    stack_bank::bank(stack).with_context(|| {
        let ids: Vec<String> = stack_bank::banks().into_iter().map(|b| b.id).collect();
        format!(
            "peerctx has no style bank `{stack}`; banks: {}",
            ids.join(", ")
        )
    })
}

fn list(content: &Content) {
    for (name, stack) in &content.stacks {
        let bank = stack_bank::bank(name);
        let picks = match &bank {
            Some(bank) => format!("{}/{} choices", stack.picks.len(), bank.choices.len()),
            None => "no style bank".to_string(),
        };
        let principles = if stack.principles.is_some() {
            "principles.md"
        } else {
            "no principles.md"
        };
        let used: Vec<&str> = content
            .scopes
            .iter()
            .filter(|(_, scope)| scope.stacks.contains(name))
            .map(|(scope, _)| scope.as_str())
            .collect();
        let used = if used.is_empty() {
            "no scope uses it".to_string()
        } else {
            format!("scopes {}", used.join(", "))
        };
        let title = stack.title.as_deref().unwrap_or(name);
        println!("{name:<12} {title:<16} {picks:<16} {principles:<18} {used}");
    }
    for bank in stack_bank::banks() {
        if !content.stacks.contains_key(&bank.id) {
            println!(
                "{:<12} style bank, not started: `peerctx stack choices {}`",
                bank.id, bank.id
            );
        }
    }
}

#[derive(Serialize)]
struct ChoicesView<'a> {
    stack: &'a str,
    title: &'a str,
    file: &'a str,
    language: &'a str,
    /// The first choice without a pick, in bank order.
    next: Option<&'a str>,
    choices: Vec<ChoiceView<'a>>,
}

#[derive(Serialize)]
struct ChoiceView<'a> {
    #[serde(flatten)]
    choice: &'a Choice,
    picked: Option<&'a str>,
}

fn choices(content: &Content, stack: &str, json: bool) -> Result<()> {
    let bank = style_bank(stack)?;
    let empty = BTreeMap::new();
    let picks = content.stacks.get(stack).map_or(&empty, |s| &s.picks);
    let view = ChoicesView {
        stack: &bank.id,
        title: &bank.title,
        file: &bank.file,
        language: &bank.language,
        next: bank
            .choices
            .iter()
            .find(|c| !picks.contains_key(&c.id))
            .map(|c| c.id.as_str()),
        choices: bank
            .choices
            .iter()
            .map(|choice| ChoiceView {
                choice,
                picked: picks.get(&choice.id).map(String::as_str),
            })
            .collect(),
    };
    if json {
        println!("{}", serde_json::to_string_pretty(&view)?);
        return Ok(());
    }
    println!(
        "{} ({} of {} picked)",
        bank.title,
        picks.len(),
        bank.choices.len()
    );
    for choice in &view.choices {
        let options: Vec<String> = choice
            .choice
            .options
            .iter()
            .map(|o| {
                if Some(o.id.as_str()) == choice.picked {
                    format!("[{}]", o.id)
                } else {
                    o.id.clone()
                }
            })
            .collect();
        println!("  {:<24} {}", choice.choice.id, options.join("  "));
    }
    if let Some(next) = view.next {
        println!("Next: {next}");
    }
    Ok(())
}

/// Records the pick in `stacks/<stack>/choices.toml`, creating the stack on
/// the first pick, and regenerates its file.
fn choose(content: &Content, stack: &str, choice: &str, option: &str) -> Result<()> {
    let bank = style_bank(stack)?;
    let picked = bank.choice(choice)?.option(option)?;

    let dir = content.root.join("stacks").join(stack);
    let manifest = dir.join("stack.toml");
    if !manifest.exists() {
        fs::create_dir_all(&dir)?;
        fs::write(
            &manifest,
            format!(
                "title = \"{}\"\n# Written into every mapped folder whose scope uses this stack.\nfiles = [\"{}\"]\n",
                bank.title, bank.file
            ),
        )?;
    }
    let mut picks = content
        .stacks
        .get(stack)
        .map(|s| s.picks.clone())
        .unwrap_or_default();
    picks.insert(choice.to_string(), option.to_string());
    fs::write(
        dir.join("choices.toml"),
        toml::to_string(&Choices {
            picks: picks.clone(),
        })?,
    )?;
    build(&content.root, &bank, &picks)?;
    println!("{stack}: {choice} = {option} ({})", picked.label);
    Ok(())
}

/// Writes the generated file into the stack folder of the content repo.
fn build(root: &Path, bank: &StackBank, picks: &BTreeMap<String, String>) -> Result<PathBuf> {
    let path = root.join("stacks").join(&bank.id).join(&bank.file);
    fs::write(&path, bank.render(picks)?)
        .with_context(|| format!("cannot write {}", path.display()))?;
    Ok(path)
}

fn copy(content: &Content, stack: &str, force: bool) -> Result<()> {
    let found = content
        .stacks
        .get(stack)
        .with_context(|| format!("no stack `{stack}` in the content repo"))?;
    ensure!(!found.files.is_empty(), "stack `{stack}` has no files");
    let repo = Repo::containing(&std::env::current_dir()?)?
        .context("the current directory is not in a git repo")?;
    let source = content.root.join("stacks").join(stack);
    for file in &found.files {
        let target = repo.root.join(file);
        ensure!(
            force || !target.exists(),
            "{} already exists; pass --force to replace it",
            target.display()
        );
        fs::copy(source.join(file), &target)?;
        println!("Wrote {}.", target.display());
    }
    println!(
        "Review and commit it in the repo: it is the repo's own file now, not managed by peerctx."
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choices_serialize_with_samples_for_the_skill() {
        let bank = stack_bank::bank("dotnet").unwrap();
        let view = ChoiceView {
            choice: &bank.choices[0],
            picked: Some("tabs"),
        };
        let json = serde_json::to_value(&view).unwrap();
        assert_eq!(json["id"], "indent");
        assert_eq!(json["picked"], "tabs");
        assert!(json["options"][0]["sample"].is_string());
    }
}
