use std::{fs, os::windows::process::CommandExt, path::PathBuf, process::Command};

use anyhow::{Context, Result, ensure};

use serde::Serialize;

use super::Review;
use crate::{
    config::{Config, Paths},
    history, publication,
};

fn powershell(script: &str) -> Result<Command> {
    let root = std::env::var_os("SystemRoot").context("Missing Windows system directory")?;
    let mut command =
        Command::new(PathBuf::from(root).join(r"System32\WindowsPowerShell\v1.0\powershell.exe"));
    command
        .creation_flags(0x08000000) // CREATE_NO_WINDOW
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-STA",
            "-Command",
            "& ([ScriptBlock]::Create($env:PEERCTX_WINDOW_SCRIPT))",
        ])
        .env("PEERCTX_WINDOW_SCRIPT", script);
    Ok(command)
}

pub(super) fn edit(review: &Review) -> Result<Option<Vec<String>>> {
    let dir = tempfile::tempdir()?;
    let input = dir.path().join("preview.json");
    let output = dir.path().join("approved.json");
    history::save_json(&input, review)?;
    let process = powershell(include_str!("editor.ps1"))?
        .env("PEERCTX_REVIEW", &input)
        .env("PEERCTX_APPROVED", &output)
        .output()?;
    ensure!(
        process.status.success(),
        "Could not open the Windows conflict window: {}",
        String::from_utf8_lossy(&process.stderr)
    );
    if !output.try_exists()? {
        return Ok(None);
    }
    Ok(Some(serde_json::from_slice(&fs::read(output)?)?))
}

// Distinguish Notification Center submissions from both older marker formats.
#[derive(Serialize)]
struct Notification {
    channel: &'static str,
    content: PathBuf,
    machine: String,
    branch: String,
}

pub fn notify(paths: &Paths, config: &Config) -> Result<()> {
    let Some(exe) = std::env::var_os("PEERCTX_AUTOSYNC_EXE") else {
        return Ok(());
    };
    let marker = paths
        .state_file
        .with_file_name("conflict-notification.json");
    let branch = publication::git(&config.content, &["symbolic-ref", "HEAD"])?;
    let episode = Notification {
        channel: "windows-toast",
        content: config.content.clone(),
        machine: config.machine.clone(),
        branch,
    };
    let notification = serde_json::to_value(&episode)?;
    if fs::read(&marker)
        .ok()
        .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
        == Some(notification)
    {
        return Ok(());
    }
    // The launcher sets this variable to the executable it actually started.
    let exe = PathBuf::from(exe);
    ensure!(
        exe.canonicalize()? == std::env::current_exe()?.canonicalize()?,
        "Scheduled executable changed"
    );
    let submitted = powershell(include_str!("notify.ps1"))?
        .env("PEERCTX_RESOLVER_EXE", &exe)
        .env("PEERCTX_TOAST_MODE", "show")
        .output()
        .context("Could not submit the Windows notification")?;
    ensure!(
        submitted.status.success(),
        "Could not submit the conflict notification: {}",
        String::from_utf8_lossy(&submitted.stderr).trim()
    );
    history::save_json(&marker, &episode)
}

pub fn clear(paths: &Paths) {
    let marker = paths
        .state_file
        .with_file_name("conflict-notification.json");
    if marker.is_file() {
        let removed = powershell(include_str!("notify.ps1")).and_then(|mut cmd| {
            Ok(cmd
                .env("PEERCTX_TOAST_MODE", "clear")
                .output()?
                .status
                .success())
        });
        if matches!(removed, Ok(true)) {
            let _ = fs::remove_file(marker);
        }
    }
}

pub fn unregister() -> Result<()> {
    let paths = Paths::from_env()?;
    clear(&paths);
    let status = powershell(include_str!("notify.ps1"))?
        .env("PEERCTX_TOAST_MODE", "unregister")
        .output()?;
    ensure!(
        status.status.success(),
        "Could not remove notification registration: {}",
        String::from_utf8_lossy(&status.stderr).trim()
    );
    Ok(())
}
