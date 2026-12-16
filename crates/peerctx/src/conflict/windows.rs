use std::{
    fs,
    os::windows::process::CommandExt,
    path::PathBuf,
    process::{Command, Stdio},
    time::{Duration, Instant},
};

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

// The previous release wrote an array before attempting to show a tray balloon.
// Only a marker for a rendered window suppresses a new notification.
#[derive(Serialize)]
struct ShownWindow {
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
    let episode = ShownWindow {
        content: config.content.clone(),
        machine: config.machine.clone(),
        branch,
    };
    let rendered_window = serde_json::to_value(&episode)?;
    if fs::read(&marker)
        .ok()
        .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
        == Some(rendered_window)
    {
        return Ok(());
    }
    // The launcher sets this variable to the executable it actually started.
    let exe = PathBuf::from(exe);
    ensure!(
        exe.canonicalize()? == std::env::current_exe()?.canonicalize()?,
        "Scheduled executable changed"
    );
    let starting = tempfile::tempdir()?;
    let rendered = starting.path().join("rendered");
    let mut child = powershell(include_str!("notify.ps1"))?
        .env("PEERCTX_RESOLVER_EXE", &exe)
        .env("PEERCTX_NOTICE", &marker)
        .env("PEERCTX_STARTING", starting.path())
        .env("PEERCTX_RENDERED", &rendered)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .context("Could not start the Windows notification")?;
    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        if rendered.try_exists()? {
            return history::save_json(&marker, &episode);
        }
        if let Some(status) = child.try_wait()? {
            anyhow::bail!("Windows conflict notice exited before displaying a window ({status})");
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            anyhow::bail!("Windows did not confirm the conflict window appeared");
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

pub fn clear(paths: &Paths) {
    let _ = fs::remove_file(
        paths
            .state_file
            .with_file_name("conflict-notification.json"),
    );
}
