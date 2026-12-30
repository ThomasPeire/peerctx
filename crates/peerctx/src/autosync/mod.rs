//! Scheduler registration is per user; jobs call the same receive command as the CLI.
use std::process::Command;

use anyhow::{Context, Result, ensure};
use clap::Subcommand;

use crate::config::{Config, Paths};
use crate::{gaps, history, receive};

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;

#[derive(Clone, Copy, PartialEq, Eq, Subcommand)]
pub enum Autosync {
    /// Register a per-user job that receives changes every 15 minutes.
    Enable,
    /// Inspect scheduler registration, including known external jobs.
    Status,
    /// Remove the job installed by peerctx.
    Disable,
    /// Exchange gaps if enabled, then receive and apply content updates.
    Run,
}

pub fn run(paths: &Paths, action: Autosync) -> Result<()> {
    if action == Autosync::Run {
        let _lock = history::lock(paths, "sync.lock")?;
        let config = Config::load(paths)?;
        let mut history = history::History::load(paths, &config)?;
        // Migrate old untracked gaps before checking for local content edits.
        // Each sync must still run if the other one fails.
        let exchange = gaps::autosync(&config.content);
        let receive = receive::run(paths, &config, &mut history);
        if let (Err(e), Err(_)) = (&exchange, &receive) {
            eprintln!("Gap sync: {e:#}");
        }
        receive?;
        return exchange.context("content applied, but gaps could not be synchronized");
    }
    let _lock = if action == Autosync::Status {
        None
    } else {
        Some(history::lock(paths, "scheduler.lock")?)
    };
    if action == Autosync::Enable {
        Config::load(paths)?;
    }
    #[cfg(target_os = "linux")]
    {
        linux::manage(paths, action)
    }
    #[cfg(target_os = "macos")]
    {
        macos::manage(action)
    }
    #[cfg(windows)]
    {
        windows::manage(action)
    }
    #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
    anyhow::bail!("no scheduler integration for this OS; schedule `peerctx autosync run` yourself")
}

fn checked(command: &mut Command) -> Result<String> {
    let result = command
        .output()
        .with_context(|| format!("cannot start {:?}", command.get_program()))?;
    ensure!(
        result.status.success(),
        "{:?} failed: {}",
        command.get_program(),
        String::from_utf8_lossy(&result.stderr).trim()
    );
    Ok(String::from_utf8_lossy(&result.stdout).into_owned())
}

#[cfg(unix)]
fn crontab() -> Result<Option<String>> {
    use std::{io::ErrorKind, process::Command};
    match Command::new("crontab")
        .arg("-l")
        .env("LC_ALL", "C")
        .output()
    {
        Ok(o) if o.status.success() => Ok(Some(String::from_utf8(o.stdout)?)),
        Ok(o) if String::from_utf8_lossy(&o.stderr).contains("no crontab for") => {
            Ok(Some(String::new()))
        }
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Ok(o) => anyhow::bail!(
            "cannot inspect user crontab: {}",
            String::from_utf8_lossy(&o.stderr)
        ),
        Err(e) => Err(e.into()),
    }
}

#[cfg(unix)]
fn peerctx_cron(line: &str) -> bool {
    !line.trim_start().starts_with('#') && line.to_lowercase().contains("peerctx")
}
