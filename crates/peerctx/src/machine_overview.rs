//! Shared confirmations are explicit snapshots. Reading the overview never contacts another machine.
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use crate::config::{Config, Paths};
use crate::content::Content;
use crate::history::{self, Event, History};

fn path(root: &Path, name: &str) -> PathBuf {
    root.join("machines").join(format!("{name}.sync.json"))
}

pub fn report(paths: &Paths) -> Result<()> {
    let _lock = history::lock(paths, "sync.lock")?;
    let config = Config::load(paths)?;
    Content::load(&config.content)?.machine(&config.machine)?;
    let history = History::load(paths, &config)?;
    let event = history
        .last_apply()
        .context("no successful full apply on record; run `peerctx sync` before reporting")?;
    history::save_json(&path(&config.content, &config.machine), event)?;
    println!(
        "Saved machines/{}.sync.json. Review, commit and push it to share this confirmation.",
        config.machine
    );
    Ok(())
}

pub fn list(paths: &Paths) -> Result<()> {
    let config = Config::load(paths)?;
    let content = Content::load(&config.content)?;
    let local = History::load(paths, &config)?;
    let mut rows = vec![
        [
            "Machine",
            "Agents",
            "Engagements",
            "Last full apply (UTC)",
            "Source",
            "Applied revision",
        ]
        .map(str::to_owned),
    ];
    for (name, machine) in &content.machines {
        let local_event = (name == &config.machine)
            .then(|| local.last_apply())
            .flatten();
        let shared = if local_event.is_none() {
            shared_event(&path(&config.content, name)).unwrap_or_else(|e| {
                eprintln!("Warning: {e:#}");
                None
            })
        } else {
            None
        };
        let (at, source, rev) = match local_event.or(shared.as_ref()) {
            Some(event) => (
                event.at.as_str(),
                if local_event.is_some() {
                    "local"
                } else {
                    "report"
                },
                event.revision.as_str(),
            ),
            None => ("unknown", "-", "unknown"),
        };
        rows.push([
            name.clone(),
            machine
                .agents
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(", "),
            machine.engagements.join(", "),
            at.into(),
            source.into(),
            rev.into(),
        ]);
    }
    let widths: [usize; 5] =
        std::array::from_fn(|i| rows.iter().map(|r| r[i].chars().count()).max().unwrap_or(0));
    for row in rows {
        for (i, width) in widths.iter().enumerate() {
            print!("{:<width$}  ", row[i]);
        }
        println!("{}", row[5]);
    }
    Ok(())
}

fn shared_event(path: &Path) -> Result<Option<Event>> {
    match fs::read(path) {
        Ok(data) => serde_json::from_slice(&data)
            .map(Some)
            .with_context(|| format!("invalid report {}", path.display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e).with_context(|| format!("cannot read {}", path.display())),
    }
}
