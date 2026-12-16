use std::{
    fs,
    os::windows::process::CommandExt,
    path::PathBuf,
    process::{Command, Stdio},
};

use anyhow::{Context, Result, ensure};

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
        .args(["-NoProfile", "-NonInteractive", "-STA", "-Command", script]);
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

pub fn notify(paths: &Paths, config: &Config) -> Result<()> {
    let Some(exe) = std::env::var_os("PEERCTX_AUTOSYNC_EXE") else {
        return Ok(());
    };
    let marker = paths
        .state_file
        .with_file_name("conflict-notification.json");
    let branch = publication::git(&config.content, &["symbolic-ref", "HEAD"])?;
    let episode = (&config.content, &config.machine, branch);
    if fs::read(&marker)
        .ok()
        .and_then(|b| serde_json::from_slice::<(PathBuf, String, String)>(&b).ok())
        .is_some_and(|(path, machine, branch)| (&path, &machine, branch) == episode)
    {
        return Ok(());
    }
    // The launcher sets this variable to the executable it actually started.
    let exe = PathBuf::from(exe);
    ensure!(
        exe.canonicalize()? == std::env::current_exe()?.canonicalize()?,
        "Scheduled executable changed"
    );
    let mut notification = powershell(include_str!("notify.ps1"))?;
    history::save_json(&marker, &episode)?;
    let result = notification
        .env("PEERCTX_RESOLVER_EXE", &exe)
        .env("PEERCTX_NOTICE", &marker)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    if let Err(e) = result {
        fs::remove_file(marker)?;
        return Err(e).context("Could not start the Windows notification");
    }
    Ok(())
}

pub fn clear(paths: &Paths) {
    let _ = fs::remove_file(
        paths
            .state_file
            .with_file_name("conflict-notification.json"),
    );
}
