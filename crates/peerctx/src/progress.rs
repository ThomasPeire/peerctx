//! Where the interview stands per domain: `interview/state.toml` in the
//! content repo. The interviewer updates it; `coverage` reads it.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use clap::ValueEnum;
use serde::{Deserialize, Serialize};

pub const MAX_DEPTH: u8 = 3;

#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Progress {
    #[serde(default)]
    pub domains: BTreeMap<String, DomainProgress>,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DomainProgress {
    #[serde(default)]
    pub status: Status,
    /// 0 nothing, 1 the minimum facts, 2 deepened, 3 saturated.
    #[serde(default)]
    pub depth: u8,
    /// Threads worth coming back to, such as "diving: next certification".
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub open: Vec<String>,
    /// Why a domain was skipped, or anything the next session should know.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ValueEnum)]
#[serde(rename_all = "kebab-case")]
pub enum Status {
    #[default]
    NotStarted,
    InProgress,
    Saturated,
    Skipped,
}

impl Status {
    pub fn label(self) -> &'static str {
        match self {
            Self::NotStarted => "not started",
            Self::InProgress => "in progress",
            Self::Saturated => "saturated",
            Self::Skipped => "skipped",
        }
    }

    /// Finished domains are not offered again until they go stale.
    pub fn is_finished(self) -> bool {
        matches!(self, Self::Saturated | Self::Skipped)
    }
}

fn path(content_root: &Path) -> PathBuf {
    content_root.join("interview/state.toml")
}

impl Progress {
    pub fn load(content_root: &Path) -> Result<Self> {
        let path = path(content_root);
        match fs::read_to_string(&path) {
            Ok(text) => {
                toml::from_str(&text).with_context(|| format!("invalid {}", path.display()))
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(error).with_context(|| format!("cannot read {}", path.display())),
        }
    }

    pub fn save(&self, content_root: &Path) -> Result<()> {
        let path = path(content_root);
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::write(&path, toml::to_string(self)?)
            .with_context(|| format!("cannot write {}", path.display()))
    }

    pub fn domain(&self, id: &str) -> DomainProgress {
        self.domains.get(id).cloned().unwrap_or_default()
    }

    pub fn domain_mut(&mut self, id: &str) -> &mut DomainProgress {
        self.domains.entry(id.to_string()).or_default()
    }
}

/// A change to one domain's progress, from `peerctx interview set`.
#[derive(Default)]
pub struct Update {
    pub status: Option<Status>,
    pub depth: Option<u8>,
    pub open: Vec<String>,
    pub close: Vec<String>,
    pub note: Option<String>,
}

impl DomainProgress {
    pub fn apply(&mut self, update: Update) -> Result<()> {
        if let Some(depth) = update.depth {
            ensure!(depth <= MAX_DEPTH, "depth goes from 0 to {MAX_DEPTH}");
            self.depth = depth;
        }
        if let Some(status) = update.status {
            self.status = status;
        }
        for thread in update.close {
            let before = self.open.len();
            self.open.retain(|open| open != &thread);
            ensure!(self.open.len() < before, "no open thread `{thread}`");
        }
        for thread in update.open {
            if !self.open.contains(&thread) {
                self.open.push(thread);
            }
        }
        if let Some(note) = update.note {
            self.note = Some(note).filter(|n| !n.is_empty());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn updates_status_depth_and_threads() {
        let mut progress = DomainProgress::default();
        progress
            .apply(Update {
                status: Some(Status::InProgress),
                depth: Some(2),
                open: vec!["diving".into(), "chess".into()],
                ..Update::default()
            })
            .unwrap();
        progress
            .apply(Update {
                close: vec!["diving".into()],
                ..Update::default()
            })
            .unwrap();
        assert_eq!(progress.status, Status::InProgress);
        assert_eq!(progress.depth, 2);
        assert_eq!(progress.open, ["chess"]);
    }

    #[test]
    fn rejects_unknown_threads_and_deep_depths() {
        let mut progress = DomainProgress::default();
        assert!(
            progress
                .apply(Update {
                    close: vec!["x".into()],
                    ..Update::default()
                })
                .is_err()
        );
        assert!(
            progress
                .apply(Update {
                    depth: Some(4),
                    ..Update::default()
                })
                .is_err()
        );
    }

    #[test]
    fn saves_and_loads_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let mut progress = Progress::default();
        progress.domain_mut("hobbies").status = Status::Saturated;
        progress.save(dir.path()).unwrap();
        assert_eq!(
            Progress::load(dir.path()).unwrap().domain("hobbies").status,
            Status::Saturated
        );
        assert_eq!(
            Progress::load(dir.path()).unwrap().domain("goals").status,
            Status::NotStarted
        );
    }
}
