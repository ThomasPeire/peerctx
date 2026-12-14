use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

/// Where peerctx keeps its own files on this machine.
pub struct Paths {
    pub home: PathBuf,
    pub config_file: PathBuf,
    pub state_file: PathBuf,
}

impl Paths {
    pub fn from_env() -> Result<Self> {
        let home = dirs::home_dir().context("cannot find the home directory")?;
        let config_dir = dirs::config_dir().context("cannot find the config directory")?;
        let state_dir = dirs::state_dir()
            .or_else(dirs::data_local_dir)
            .context("cannot find a directory for state")?;
        Ok(Self {
            home,
            config_file: config_dir.join("peerctx/config.toml"),
            state_file: state_dir.join("peerctx/state.json"),
        })
    }
}

/// The machine's link to the content repo, written by `peerctx init`.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// Local checkout of the content repo.
    pub content: PathBuf,
    /// Name of this machine in the content repo (`machines/<name>.toml`).
    pub machine: String,
}

impl Config {
    pub fn load(paths: &Paths) -> Result<Self> {
        let text = fs::read_to_string(&paths.config_file).with_context(|| {
            format!(
                "no configuration at {}; run `peerctx init` first",
                paths.config_file.display()
            )
        })?;
        toml::from_str(&text).with_context(|| format!("invalid {}", paths.config_file.display()))
    }

    pub fn save(&self, paths: &Paths, overwrite: bool) -> Result<()> {
        if paths.config_file.exists() && !overwrite {
            bail!(
                "{} already exists; pass --force to replace it",
                paths.config_file.display()
            );
        }
        if let Some(dir) = paths.config_file.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::write(&paths.config_file, toml::to_string(self)?)?;
        Ok(())
    }
}
