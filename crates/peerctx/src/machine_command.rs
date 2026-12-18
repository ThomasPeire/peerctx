//! Register a machine in an existing content repo.

use std::{fs, io::Write, path::PathBuf};

use anyhow::{Context, Result, ensure};
use clap::{Args, Subcommand};
use serde::Serialize;

use crate::{agent::Agent, config::Paths, content::Content, machine_overview};

#[derive(Subcommand)]
pub enum MachineCommand {
    /// Add a machine entry. Run inside the content repo or pass --content.
    Add(AddMachine),
    /// Show registered machines and their last confirmed full apply.
    List,
    /// Save this computer's last successful full apply in the content checkout for sharing.
    Report,
}

impl MachineCommand {
    pub fn run(self, paths: &Paths) -> Result<()> {
        match self {
            Self::Add(add) => {
                let name = add.name.clone();
                add.run()?;
                println!("Created machines/{name}.toml. Commit and push this file to share it.");
                Ok(())
            }
            Self::List => machine_overview::list(paths),
            Self::Report => machine_overview::report(paths),
        }
    }
}

#[derive(Args)]
pub struct AddMachine {
    pub name: String,
    #[arg(long, default_value = ".")]
    pub content: PathBuf,
    /// Engagement that may use this machine. Repeat for more than one.
    #[arg(long = "engagement", required = true)]
    pub engagements: Vec<String>,
    /// Agent to configure on the target machine. Repeat for more than one.
    #[arg(long = "agent", value_enum, required = true)]
    pub agents: Vec<Agent>,
}

impl AddMachine {
    pub fn run(self) -> Result<()> {
        let Self {
            name,
            content,
            engagements,
            agents,
        } = self;
        validate_name(&name)?;
        let repo = Content::load(&content)?;
        ensure!(
            !repo.machines.contains_key(&name),
            "machine `{name}` already exists"
        );
        for engagement in &engagements {
            ensure!(
                repo.engagements.contains_key(engagement),
                "unknown engagement `{engagement}`"
            );
        }

        let dir = content.join("machines");
        fs::create_dir_all(&dir)?;
        crate::skill::check_dir(&dir)?;
        let path = dir.join(format!("{name}.toml"));
        let mut file = tempfile::NamedTempFile::new_in(&dir)?;
        file.write_all(settings(&engagements, &agents)?.as_bytes())?;
        file.persist_noclobber(&path)
            .with_context(|| format!("cannot create {}", path.display()))?;
        Ok(())
    }
}

pub fn validate_name(name: &str) -> Result<()> {
    ensure!(
        !name.is_empty()
            && name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'),
        "`{name}` is not a valid machine name: use letters, digits, `-` and `_`"
    );
    Ok(())
}

pub fn settings(engagements: &[String], agents: &[Agent]) -> Result<String> {
    #[derive(Serialize)]
    struct Settings<'a> {
        engagements: &'a [String],
        agents: &'a [Agent],
    }
    Ok(toml::to_string(&Settings {
        engagements,
        agents,
    })?)
}
