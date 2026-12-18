//! Local history of full-machine runs. The ownership state predates this file.
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::config::{Config, Paths};
use crate::{date, receive};

pub fn save_json(path: &Path, value: &impl Serialize) -> Result<()> {
    let dir = path.parent().context("missing state directory")?;
    fs::create_dir_all(dir)?;
    let mut file = tempfile::NamedTempFile::new_in(dir)?;
    serde_json::to_writer_pretty(&mut file, value)?;
    writeln!(file)?;
    file.persist(path)
        .with_context(|| format!("cannot replace {}", path.display()))?;
    Ok(())
}

pub fn lock(paths: &Paths, name: &str) -> Result<File> {
    let path = paths.state_file.with_file_name(name);
    fs::create_dir_all(path.parent().unwrap())?;
    let file = File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path)?;
    file.try_lock()
        .context("another peerctx operation is active or the lock is unavailable; retry shortly")?;
    Ok(file)
}

#[derive(Default, Serialize, Deserialize)]
pub struct History {
    content: PathBuf,
    machine: String,
    pull: Option<Event>,
    apply: Option<Event>,
    attempt: Option<Attempt>,
    pub snapshot: Option<crate::changes::Snapshot>,
    previous: Option<(String, crate::changes::Snapshot)>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub site_applies: std::collections::BTreeMap<String, crate::changes::SiteApply>,
}

#[derive(Serialize, Deserialize)]
pub struct Event {
    pub at: String,
    pub revision: String,
    output_digest: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct Attempt {
    at: String,
    phase: String,
    reason: String,
    recovery: String,
}

impl History {
    fn path(paths: &Paths) -> PathBuf {
        paths.state_file.with_file_name("sync-history.json")
    }

    pub fn load(paths: &Paths, config: &Config) -> Result<Self> {
        let path = Self::path(paths);
        match fs::read(&path) {
            Ok(data) => {
                let history: Self = serde_json::from_slice(&data)
                    .with_context(|| format!("invalid {}", path.display()))?;
                if history.content == config.content && history.machine == config.machine {
                    return Ok(history);
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            Err(e) => return Err(e.into()),
        }
        Ok(Self {
            content: config.content.clone(),
            machine: config.machine.clone(),
            ..Self::default()
        })
    }

    pub fn begin(&mut self, paths: &Paths, phase: &str, recovery: &str) -> Result<()> {
        self.attempt = Some(Attempt {
            at: date::now(),
            phase: phase.into(),
            reason: "started, completion unconfirmed (running or interrupted)".into(),
            recovery: recovery.into(),
        });
        self.save(paths)
    }

    pub fn fail(&mut self, paths: &Paths, reason: &anyhow::Error, recovery: &str) -> Result<()> {
        if let Some(attempt) = &mut self.attempt {
            attempt.reason = format!("{reason:#}");
            attempt.recovery = recovery.into();
        }
        self.save(paths)
    }

    pub fn pulled(&mut self, paths: &Paths, revision: String) -> Result<()> {
        self.pull = Some(Event {
            at: date::now(),
            revision,
            output_digest: None,
        });
        self.save(paths)
    }

    pub fn applied(
        &mut self,
        paths: &Paths,
        revision: String,
        digest: String,
        snapshot: crate::changes::Snapshot,
    ) -> Result<()> {
        self.site_applies.clear();
        self.previous = self
            .snapshot
            .replace(snapshot)
            .zip(self.apply.as_ref())
            .map(|(old, event)| (event.at.clone(), old));
        self.apply = Some(Event {
            at: date::now(),
            revision,
            output_digest: Some(digest),
        });
        self.attempt = None;
        self.save(paths)
    }

    pub fn record_sites(
        &mut self,
        paths: &Paths,
        snapshot: crate::changes::Snapshot,
    ) -> Result<()> {
        self.site_applies.extend(snapshot.into_site_applies());
        self.save(paths)
    }

    pub fn print_changes(&self) {
        if let (Some((at, before)), Some(after), Some(event)) =
            (&self.previous, &self.snapshot, &self.apply)
        {
            println!("Full applies: {at} -> {}", event.at);
            before.compare(after);
        } else {
            println!(
                "Insufficient history: two successful full applies with change tracking are needed."
            );
        }
    }

    pub fn last_apply(&self) -> Option<&Event> {
        self.apply.as_ref()
    }

    fn save(&self, paths: &Paths) -> Result<()> {
        save_json(&Self::path(paths), self)
    }

    pub fn print(&self) {
        for (label, event) in [
            ("Last successful pull", &self.pull),
            ("Last successful full apply", &self.apply),
        ] {
            if let Some(event) = event {
                println!("{label}: {}  {}", event.at, event.revision);
                if let Some(digest) = &event.output_digest {
                    println!("  Applied output SHA-256: {digest}");
                }
            } else {
                println!("{label}: unknown (no recorded success)");
            }
        }
        if let Some(a) = &self.attempt {
            println!(
                "Latest attempt: {}  {}: {}\n  Next: {}",
                a.at, a.phase, a.reason, a.recovery
            );
        }
        receive::print_checkout(&self.content);
    }
}
