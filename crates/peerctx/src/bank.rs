//! Coverage maps for the interview: one per domain, built into the binary
//! from `banks/domains/`. A map says what must minimally be known about a
//! domain and how to go deeper; it is not a fixed list of questions.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::sensitivity::Sensitivity;

/// The domains in interview order: broad strokes about the person first, then
/// their work, life, environment, how agents should work with them, and code.
const BANKS: &[&str] = &[
    include_str!("../../../banks/domains/identity.toml"),
    include_str!("../../../banks/domains/family-home.toml"),
    include_str!("../../../banks/domains/values.toml"),
    include_str!("../../../banks/domains/personality.toml"),
    include_str!("../../../banks/domains/decisions.toml"),
    include_str!("../../../banks/domains/career.toml"),
    include_str!("../../../banks/domains/expertise.toml"),
    include_str!("../../../banks/domains/goals.toml"),
    include_str!("../../../banks/domains/learning.toml"),
    include_str!("../../../banks/domains/hobbies.toml"),
    include_str!("../../../banks/domains/health-sport.toml"),
    include_str!("../../../banks/domains/rhythm.toml"),
    include_str!("../../../banks/domains/devices-tools.toml"),
    include_str!("../../../banks/domains/self-hosting.toml"),
    include_str!("../../../banks/domains/knowledge.toml"),
    include_str!("../../../banks/domains/communication.toml"),
    include_str!("../../../banks/domains/autonomy.toml"),
    include_str!("../../../banks/domains/git-workflow.toml"),
    include_str!("../../../banks/domains/quality.toml"),
    include_str!("../../../banks/domains/boundaries.toml"),
    include_str!("../../../banks/domains/code-style.toml"),
    include_str!("../../../banks/domains/architecture.toml"),
    include_str!("../../../banks/domains/testing.toml"),
];

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Domain {
    pub id: String,
    pub title: String,
    pub group: String,
    /// Default sensitivity for answers in this domain.
    pub sensitivity: Sensitivity,
    /// After this many days without an answer the domain counts as stale.
    pub stale_after_days: i64,
    /// Optional domains are offered, never pressed for.
    #[serde(default)]
    pub optional: bool,
    pub purpose: String,
    /// The minimum facts: the domain is covered when each has an answer.
    pub facts: Vec<Fact>,
    pub deepen: Deepen,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fact {
    pub id: String,
    pub ask: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Deepen {
    pub guidance: String,
    pub saturated_when: String,
}

pub fn domains() -> Vec<Domain> {
    BANKS
        .iter()
        .map(|text| toml::from_str(text).expect("built-in banks are checked by tests"))
        .collect()
}

/// The coverage map of a domain as written, for the interviewer to read.
pub fn source(id: &str) -> Result<&'static str> {
    BANKS
        .iter()
        .copied()
        .find(|text| toml::from_str::<Domain>(text).is_ok_and(|domain| domain.id == id))
        .with_context(|| format!("unknown domain `{id}`; see `peerctx bank list`"))
}

pub fn domain(id: &str) -> Result<Domain> {
    domains()
        .into_iter()
        .find(|domain| domain.id == id)
        .with_context(|| format!("unknown domain `{id}`; see `peerctx bank list`"))
}

impl Domain {
    pub fn has_fact(&self, id: &str) -> bool {
        self.facts.iter().any(|fact| fact.id == id)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::fs;
    use std::path::Path;

    use super::*;

    fn parse_all() -> Vec<Domain> {
        BANKS
            .iter()
            .map(|text| toml::from_str(text).unwrap_or_else(|e| panic!("{e}")))
            .collect()
    }

    #[test]
    fn every_bank_parses_with_unique_ids() {
        let domains = parse_all();
        let ids: HashSet<&str> = domains.iter().map(|d| d.id.as_str()).collect();
        assert_eq!(ids.len(), domains.len());
        for domain in &domains {
            assert!(!domain.facts.is_empty(), "{} has no facts", domain.id);
            let facts: HashSet<&str> = domain.facts.iter().map(|f| f.id.as_str()).collect();
            assert_eq!(
                facts.len(),
                domain.facts.len(),
                "duplicate fact in {}",
                domain.id
            );
        }
    }

    #[test]
    fn every_file_in_banks_is_built_in_under_its_own_name() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../banks/domains");
        let mut files: Vec<String> = fs::read_dir(dir)
            .unwrap()
            .map(|e| {
                e.unwrap()
                    .path()
                    .file_stem()
                    .unwrap()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        files.sort();
        let mut ids: Vec<String> = parse_all().into_iter().map(|d| d.id).collect();
        ids.sort();
        assert_eq!(files, ids);
    }
}
