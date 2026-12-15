//! Register a machine in an existing content repo.

use std::{fs, io::Write, path::PathBuf};

use anyhow::{Context, Result, ensure};
use clap::Subcommand;
use serde::Serialize;

use crate::{agent::Agent, content::Content};

#[derive(Subcommand)]
pub enum MachineCommand {
    /// Add a machine entry. Run inside the content repo or pass --content.
    Add {
        name: String,
        #[arg(long, default_value = ".")]
        content: PathBuf,
        /// Engagement that may use this machine. Repeat for more than one.
        #[arg(long = "engagement", required = true)]
        engagements: Vec<String>,
        /// Agent to configure on the target machine. Repeat for more than one.
        #[arg(long = "agent", value_enum, required = true)]
        agents: Vec<Agent>,
    },
}

impl MachineCommand {
    pub fn run(self) -> Result<()> {
        let Self::Add {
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
        let path = dir.join(format!("{name}.toml"));
        let mut file = tempfile::NamedTempFile::new_in(&dir)?;
        file.write_all(settings(&engagements, &agents)?.as_bytes())?;
        file.persist_noclobber(&path)
            .with_context(|| format!("cannot create {}", path.display()))?;
        println!("Created machines/{name}.toml. Commit and push this file to share it.");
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
