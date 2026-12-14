//! Raw interview answers, one file per domain: `answers/<domain>.toml` in the
//! content repo. They are the source for the profile and the context; agents
//! never load them directly.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};

use crate::sensitivity::Sensitivity;

#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Answers {
    #[serde(default, rename = "answer")]
    pub items: Vec<Answer>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Answer {
    /// Sequential within the domain, never reused.
    pub id: u32,
    /// The minimum fact of the coverage map this answer covers, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fact: Option<String>,
    /// The thread it belongs to when going deeper, such as one hobby.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thread: Option<String>,
    pub question: String,
    pub answer: String,
    pub sensitivity: Sensitivity,
    /// The day the answer was given or last amended (`YYYY-MM-DD`).
    pub date: String,
}

pub fn path(content_root: &Path, domain: &str) -> PathBuf {
    content_root.join("answers").join(format!("{domain}.toml"))
}

impl Answers {
    pub fn load(content_root: &Path, domain: &str) -> Result<Self> {
        let path = path(content_root, domain);
        match fs::read_to_string(&path) {
            Ok(text) => {
                toml::from_str(&text).with_context(|| format!("invalid {}", path.display()))
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(error).with_context(|| format!("cannot read {}", path.display())),
        }
    }

    pub fn save(&self, content_root: &Path, domain: &str) -> Result<()> {
        let path = path(content_root, domain);
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::write(&path, toml::to_string(self)?)
            .with_context(|| format!("cannot write {}", path.display()))
    }

    pub fn next_id(&self) -> u32 {
        self.items.iter().map(|a| a.id).max().unwrap_or(0) + 1
    }

    pub fn get_mut(&mut self, id: u32) -> Result<&mut Answer> {
        self.items
            .iter_mut()
            .find(|a| a.id == id)
            .with_context(|| format!("no answer {id}"))
    }

    pub fn last_date(&self) -> Option<&str> {
        self.items.iter().map(|a| a.date.as_str()).max()
    }

    pub fn covers(&self, fact: &str) -> bool {
        self.items.iter().any(|a| a.fact.as_deref() == Some(fact))
    }
}

impl Answer {
    pub fn validate(&self) -> Result<()> {
        ensure!(!self.question.trim().is_empty(), "the question is empty");
        ensure!(!self.answer.trim().is_empty(), "the answer is empty");
        crate::date::validate(&self.date)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answer(id: u32, fact: Option<&str>, date: &str) -> Answer {
        Answer {
            id,
            fact: fact.map(str::to_string),
            thread: None,
            question: "Q?".into(),
            answer: "A".into(),
            sensitivity: Sensitivity::Private,
            date: date.into(),
        }
    }

    #[test]
    fn saves_and_loads_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let answers = Answers {
            items: vec![answer(1, Some("activities"), "2026-12-14")],
        };
        answers.save(dir.path(), "hobbies").unwrap();
        let loaded = Answers::load(dir.path(), "hobbies").unwrap();
        assert_eq!(loaded.items.len(), 1);
        assert!(loaded.covers("activities"));
        assert_eq!(loaded.next_id(), 2);
    }

    #[test]
    fn a_missing_file_is_empty() {
        let dir = tempfile::tempdir().unwrap();
        let answers = Answers::load(dir.path(), "hobbies").unwrap();
        assert!(answers.items.is_empty());
        assert_eq!(answers.next_id(), 1);
        assert!(answers.last_date().is_none());
    }

    #[test]
    fn last_date_is_the_most_recent() {
        let answers = Answers {
            items: vec![answer(1, None, "2026-01-02"), answer(2, None, "2025-12-31")],
        };
        assert_eq!(answers.last_date(), Some("2026-01-02"));
    }
}
