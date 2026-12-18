//! A publishing preference belongs to one Git worktree.
use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, ensure};
use clap::ValueEnum;
use serde::{Deserialize, Serialize};

use crate::{
    history,
    prompt::{confirm, prompt},
    publication::{self, Upstream},
};

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PublishingMode {
    Ask,
    Auto,
    Local,
}

impl PublishingMode {
    pub(crate) fn configure(dir: &Path, mode: Option<Self>, kind: &str) -> Result<()> {
        let mode = match mode {
            Some(mode) => {
                mode.store(dir, kind)?;
                mode
            }
            None => Self::load(dir, kind)?,
        };
        println!(
            "{kind} publishing: {}",
            mode.to_possible_value().unwrap().get_name()
        );
        Ok(())
    }

    fn path(dir: &Path, kind: &str) -> Result<PathBuf> {
        ensure!(
            crate::git::is_checkout(dir),
            "publishing requires a Git content checkout"
        );
        let git_dir = publication::git(dir, &["rev-parse", "--absolute-git-dir"])?;
        Ok(PathBuf::from(git_dir).join(format!("peerctx-{kind}-publishing.json")))
    }

    fn load(dir: &Path, kind: &str) -> Result<Self> {
        match fs::read(Self::path(dir, kind)?) {
            Ok(data) => serde_json::from_slice(&data).with_context(|| {
                format!("invalid preference; reset it with peerctx {kind} publishing ask")
            }),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(Self::Ask),
            Err(e) => Err(e.into()),
        }
    }

    fn store(self, dir: &Path, kind: &str) -> Result<()> {
        history::save_json(&Self::path(dir, kind)?, &self)
    }
}

pub(crate) enum Decision {
    Cancel,
    Local,
    Publish(Upstream),
}

fn approve(label: &str, decision: Decision) -> Result<Decision> {
    Ok(if confirm(label)? {
        decision
    } else {
        Decision::Cancel
    })
}

pub(crate) fn review(dir: &Path, kind: &str) -> Result<Decision> {
    let Some(dest) = publication::upstream(dir) else {
        return approve(
            "Save this change locally (no publishing upstream)?",
            Decision::Local,
        );
    };
    let mode = PublishingMode::load(dir, kind)?;
    if mode == PublishingMode::Local {
        return approve("Save this change locally?", Decision::Local);
    }
    println!(
        "Publication destination: {} on {}.",
        dest.branch, dest.remote
    );
    if mode == PublishingMode::Auto {
        return approve(
            "Save, commit and push this change?",
            Decision::Publish(dest),
        );
    }
    println!(
        "Choose auto to publish this and future approved changes, or local to keep approved changes in this checkout. Enter yes to save only this change locally."
    );
    loop {
        match prompt("Save this change (auto/local/yes/no)", Some("no"))?
            .to_ascii_lowercase()
            .as_str()
        {
            "auto" => {
                PublishingMode::Auto.store(dir, kind)?;
                return Ok(Decision::Publish(dest));
            }
            "local" => {
                PublishingMode::Local.store(dir, kind)?;
                return Ok(Decision::Local);
            }
            "y" | "yes" => return Ok(Decision::Local),
            "n" | "no" => return Ok(Decision::Cancel),
            _ => println!("Enter auto, local, yes or no."),
        }
    }
}
