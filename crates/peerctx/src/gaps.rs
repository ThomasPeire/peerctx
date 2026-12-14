//! Gaps from use: things an agent had to guess about the person while working.
//! Agents record them with `peerctx gap add`; `coverage` shows them, and the
//! next interview session starts with the domains that have gaps. Stored in
//! `interview/gaps.toml` of the content repo.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use clap::Subcommand;
use serde::{Deserialize, Serialize};

use crate::bank;
use crate::date;

#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Gaps {
    /// The highest id ever given, so a closed gap's id is never reused.
    #[serde(default)]
    last_id: u32,
    #[serde(default, rename = "gap")]
    pub items: Vec<Gap>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Gap {
    /// Sequential, never reused.
    pub id: u32,
    pub domain: String,
    /// What the agent would have asked.
    pub question: String,
    /// What the agent was doing and what it guessed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    pub date: String,
}

#[derive(Subcommand)]
pub enum GapCommand {
    /// Record something you had to guess about the person; prints its id.
    Add {
        domain: String,
        #[arg(long)]
        question: String,
        /// What you were doing and what you guessed.
        #[arg(long)]
        why: Option<String>,
    },
    /// Show the open gaps.
    List {
        #[arg(long)]
        json: bool,
    },
    /// Remove gaps once the interview answered them.
    Close {
        #[arg(required = true)]
        ids: Vec<u32>,
    },
}

fn path(content_root: &Path) -> PathBuf {
    content_root.join("interview/gaps.toml")
}

impl Gaps {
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

    fn save(&self, content_root: &Path) -> Result<()> {
        let path = path(content_root);
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::write(&path, toml::to_string(self)?)
            .with_context(|| format!("cannot write {}", path.display()))
    }

    fn add(&mut self, domain: String, question: String, why: Option<String>) -> u32 {
        let id = self
            .items
            .iter()
            .map(|g| g.id)
            .max()
            .unwrap_or(0)
            .max(self.last_id)
            + 1;
        self.last_id = id;
        self.items.push(Gap {
            id,
            domain,
            question,
            why,
            date: date::today(),
        });
        id
    }

    pub fn in_domain<'a>(&'a self, domain: &'a str) -> impl Iterator<Item = &'a Gap> {
        self.items.iter().filter(move |gap| gap.domain == domain)
    }
}

pub fn run(content_root: &Path, command: GapCommand) -> Result<()> {
    let mut gaps = Gaps::load(content_root)?;
    match command {
        GapCommand::Add {
            domain,
            question,
            why,
        } => {
            bank::domain(&domain)?;
            let id = gaps.add(domain, question, why);
            gaps.save(content_root)?;
            println!("{id}");
        }
        GapCommand::List { json } => {
            if json {
                println!("{}", serde_json::to_string_pretty(&gaps.items)?);
            } else if gaps.items.is_empty() {
                println!("No open gaps.");
            } else {
                for gap in &gaps.items {
                    println!("#{} {} {}  {}", gap.id, gap.date, gap.domain, gap.question);
                    if let Some(why) = &gap.why {
                        println!("   {why}");
                    }
                }
            }
        }
        GapCommand::Close { ids } => {
            for id in &ids {
                ensure!(
                    gaps.items.iter().any(|gap| gap.id == *id),
                    "no open gap {id}"
                );
            }
            gaps.items.retain(|gap| !ids.contains(&gap.id));
            gaps.save(content_root)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn add(root: &Path, domain: &str) -> u32 {
        let mut gaps = Gaps::load(root).unwrap();
        let id = gaps.add(domain.into(), "Q?".into(), None);
        gaps.save(root).unwrap();
        id
    }

    #[test]
    fn ids_are_never_reused_after_closing() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(add(dir.path(), "testing"), 1);
        assert_eq!(add(dir.path(), "testing"), 2);
        run(dir.path(), GapCommand::Close { ids: vec![2] }).unwrap();
        assert_eq!(add(dir.path(), "testing"), 3);
        assert!(run(dir.path(), GapCommand::Close { ids: vec![2] }).is_err());
    }
}
