//! `peerctx coverage`: what is known per domain, what is missing or stale,
//! and which domain the interview should take up next.

use std::path::Path;

use anyhow::Result;
use serde::Serialize;

use crate::answers::Answers;
use crate::bank::{self, Domain};
use crate::date;
use crate::gaps::{Gap, Gaps};
use crate::progress::{MAX_DEPTH, Progress, Status};

#[derive(Serialize)]
pub struct Coverage {
    pub language: Option<String>,
    pub today: String,
    /// The domain to take up next: domains with gaps or stale answers first,
    /// then breadth first, required before optional.
    pub next: Option<String>,
    pub domains: Vec<DomainCoverage>,
}

#[derive(Serialize)]
pub struct DomainCoverage {
    pub id: String,
    pub title: String,
    pub group: String,
    pub optional: bool,
    pub status: Status,
    pub depth: u8,
    pub facts_covered: usize,
    pub facts_total: usize,
    /// Minimum facts without an answer.
    pub missing: Vec<String>,
    pub answers: usize,
    pub last_answer: Option<String>,
    /// No answer for longer than the domain's `stale_after_days`.
    pub stale: bool,
    /// Answers older than `stale_after_days`: worth confirming in a refresh.
    pub stale_answers: usize,
    /// Things agents had to guess while working (`peerctx gap add`).
    pub gaps: Vec<Gap>,
    pub open: Vec<String>,
    pub note: Option<String>,
}

pub fn compute(content_root: &Path, language: Option<String>, today: &str) -> Result<Coverage> {
    let progress = Progress::load(content_root)?;
    let gaps = Gaps::load(content_root)?;
    let domains = bank::domains()
        .into_iter()
        .map(|domain| domain_coverage(content_root, &progress, &gaps, domain, today))
        .collect::<Result<Vec<_>>>()?;
    Ok(Coverage {
        language,
        today: today.to_string(),
        next: next(&domains),
        domains,
    })
}

fn domain_coverage(
    content_root: &Path,
    progress: &Progress,
    gaps: &Gaps,
    domain: Domain,
    today: &str,
) -> Result<DomainCoverage> {
    let answers = Answers::load(content_root, &domain.id)?;
    let state = progress.domain(&domain.id);
    let missing: Vec<String> = domain
        .facts
        .iter()
        .filter(|fact| !answers.covers(&fact.id))
        .map(|fact| fact.id.clone())
        .collect();
    let last_answer = answers.last_date().map(str::to_string);
    let stale = match &last_answer {
        Some(last) => date::days_between(last, today)? > domain.stale_after_days,
        None => false,
    };
    let domain_gaps = gaps.in_domain(&domain.id).cloned().collect();
    let mut stale_answers = 0;
    for answer in &answers.items {
        if date::days_between(&answer.date, today)? > domain.stale_after_days {
            stale_answers += 1;
        }
    }
    // Answers without a recorded status still mean the domain was started.
    let status = match state.status {
        Status::NotStarted if !answers.items.is_empty() => Status::InProgress,
        status => status,
    };

    Ok(DomainCoverage {
        facts_covered: domain.facts.len() - missing.len(),
        facts_total: domain.facts.len(),
        answers: answers.items.len(),
        id: domain.id,
        title: domain.title,
        group: domain.group,
        optional: domain.optional,
        status,
        depth: state.depth,
        missing,
        last_answer,
        stale,
        stale_answers,
        gaps: domain_gaps,
        open: state.open,
        note: state.note,
    })
}

/// Domains with gaps from agents come first, even when finished: those are
/// questions that came up in real work. Then breadth first: the shallowest
/// unfinished (or stale) domain, required before optional, in interview order.
fn next(domains: &[DomainCoverage]) -> Option<String> {
    domains
        .iter()
        .enumerate()
        .filter(|(_, d)| !d.status.is_finished() || d.stale || !d.gaps.is_empty())
        .min_by_key(|(index, d)| {
            let depth = if d.stale { 0 } else { d.depth };
            (d.gaps.is_empty(), d.optional, depth, *index)
        })
        .map(|(_, d)| d.id.clone())
}

pub fn print(coverage: &Coverage) {
    println!(
        "{:<16} {:<20} {:>6} {:<6} {:>7}  {:<10}  Status",
        "Domain", "Group", "Facts", "Depth", "Answers", "Last"
    );
    for d in &coverage.domains {
        let facts = format!("{}/{}", d.facts_covered, d.facts_total);
        let status = match (d.stale, d.optional) {
            (true, _) => format!("{}, stale", d.status.label()),
            (false, true) => format!("{} (optional)", d.status.label()),
            (false, false) => d.status.label().to_string(),
        };
        println!(
            "{:<16} {:<20} {:>6} {:<6} {:>7}  {:<10}  {}",
            d.id,
            d.group,
            facts,
            depth_bar(d.depth),
            d.answers,
            d.last_answer.as_deref().unwrap_or("-"),
            status
        );
    }

    let finished = coverage
        .domains
        .iter()
        .filter(|d| d.status.is_finished())
        .count();
    let covered: usize = coverage.domains.iter().map(|d| d.facts_covered).sum();
    let total: usize = coverage.domains.iter().map(|d| d.facts_total).sum();
    println!();
    println!(
        "{finished}/{} domains finished, {covered}/{total} minimum facts known",
        coverage.domains.len()
    );

    let started_gaps: Vec<_> = coverage
        .domains
        .iter()
        .filter(|d| d.status == Status::InProgress && (!d.missing.is_empty() || !d.open.is_empty()))
        .collect();
    if !started_gaps.is_empty() {
        println!();
        println!("Gaps in started domains");
        for d in started_gaps {
            if !d.missing.is_empty() {
                println!("  {:<16} missing: {}", d.id, d.missing.join(", "));
            }
            for thread in &d.open {
                println!("  {:<16} open: {thread}", d.id);
            }
        }
    }
    let gaps: Vec<&Gap> = coverage.domains.iter().flat_map(|d| &d.gaps).collect();
    if !gaps.is_empty() {
        println!();
        println!("Gaps from agents");
        for gap in gaps {
            println!(
                "  {:<16} #{} {}",
                gap.details.domain, gap.id, gap.details.question
            );
        }
    }
    let stale: Vec<String> = coverage
        .domains
        .iter()
        .filter(|d| d.stale_answers > 0)
        .map(|d| format!("{} ({})", d.id, d.stale_answers))
        .collect();
    if !stale.is_empty() {
        println!();
        println!("Answers to confirm: {}", stale.join(", "));
    }
    if let Some(next) = &coverage.next {
        println!();
        println!("Next: {next}");
    }
}

fn depth_bar(depth: u8) -> String {
    (1..=MAX_DEPTH)
        .map(|level| if level <= depth { '●' } else { '○' })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::answers::Answer;
    use crate::progress::Update;
    use crate::sensitivity::Sensitivity;

    fn add(root: &Path, domain: &str, fact: &str, date: &str) {
        let mut answers = Answers::load(root, domain).unwrap();
        answers.items.push(Answer {
            id: answers.next_id(),
            fact: Some(fact.into()),
            thread: None,
            question: "Q?".into(),
            answer: "A".into(),
            sensitivity: Sensitivity::Private,
            date: date.into(),
        });
        answers.save(root, domain).unwrap();
    }

    fn find<'a>(coverage: &'a Coverage, id: &str) -> &'a DomainCoverage {
        coverage.domains.iter().find(|d| d.id == id).unwrap()
    }

    #[test]
    fn empty_content_starts_with_the_first_domain() {
        let dir = tempfile::tempdir().unwrap();
        let coverage = compute(dir.path(), None, "2026-12-14").unwrap();
        assert_eq!(coverage.next.as_deref(), Some("identity"));
        assert!(coverage.domains.iter().all(|d| d.facts_covered == 0));
    }

    #[test]
    fn answers_cover_facts_and_start_the_domain() {
        let dir = tempfile::tempdir().unwrap();
        add(dir.path(), "hobbies", "activities", "2026-12-14");
        let coverage = compute(dir.path(), None, "2026-12-14").unwrap();
        let hobbies = find(&coverage, "hobbies");
        assert_eq!(hobbies.status, Status::InProgress);
        assert_eq!(hobbies.facts_covered, 1);
        assert!(!hobbies.missing.contains(&"activities".to_string()));
    }

    #[test]
    fn breadth_first_skips_deeper_and_finished_domains() {
        let dir = tempfile::tempdir().unwrap();
        let mut progress = Progress::default();
        progress
            .domain_mut("identity")
            .apply(Update {
                status: Some(Status::Saturated),
                depth: Some(3),
                ..Update::default()
            })
            .unwrap();
        progress
            .domain_mut("family-home")
            .apply(Update {
                depth: Some(1),
                ..Update::default()
            })
            .unwrap();
        progress.save(dir.path()).unwrap();
        let coverage = compute(dir.path(), None, "2026-12-14").unwrap();
        assert_eq!(coverage.next.as_deref(), Some("values"));
    }

    #[test]
    fn a_gap_puts_a_finished_domain_first() {
        let dir = tempfile::tempdir().unwrap();
        let mut progress = Progress::default();
        progress.domain_mut("testing").status = Status::Saturated;
        progress.save(dir.path()).unwrap();
        crate::gaps::run(
            dir.path(),
            crate::gaps::GapCommand::Add {
                domain: "testing".into(),
                question: "Real database in integration tests?".into(),
                why: None,
            },
        )
        .unwrap();
        let coverage = compute(dir.path(), None, "2026-12-14").unwrap();
        assert_eq!(coverage.next.as_deref(), Some("testing"));
        assert_eq!(find(&coverage, "testing").gaps.len(), 1);
    }

    #[test]
    fn old_answers_make_a_finished_domain_stale_and_next() {
        let dir = tempfile::tempdir().unwrap();
        add(dir.path(), "goals", "short-term", "2025-01-01");
        let mut progress = Progress::default();
        for id in bank::domains().iter().map(|d| d.id.clone()) {
            progress.domain_mut(&id).status = Status::Saturated;
        }
        progress.save(dir.path()).unwrap();
        let coverage = compute(dir.path(), None, "2026-12-14").unwrap();
        assert!(find(&coverage, "goals").stale);
        assert_eq!(find(&coverage, "goals").stale_answers, 1);
        assert_eq!(coverage.next.as_deref(), Some("goals"));
    }
}
