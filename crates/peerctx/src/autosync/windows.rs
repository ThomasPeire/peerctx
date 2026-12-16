use std::path::{Path, PathBuf};
use std::process::Command;

use super::{Autosync, checked};
use anyhow::Result;

/// Prefer the WinGet alias when it points at this exact installation.
fn executable(exe: PathBuf, local: Option<PathBuf>) -> PathBuf {
    if let Some(local) = local {
        let alias = local.join(r"Microsoft\WinGet\Links\peerctx.exe");
        if let Ok(target) = alias.canonicalize()
            && exe.canonicalize().as_ref().ok() == Some(&target)
        {
            return alias;
        }
    }
    exe
}

fn scheduler(action: &str, exe: &Path) -> Result<String> {
    checked(
        Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                include_str!("task.ps1"),
            ])
            .env("PEERCTX_TASK_OPERATION", action)
            .env("PEERCTX_TASK_EXECUTABLE", exe)
            .env("PEERCTX_TASK_LAUNCHER", include_str!("windows-launch.js")),
    )
}

pub(super) fn manage(action: Autosync) -> Result<()> {
    let exe = executable(
        std::env::current_exe()?,
        std::env::var_os("LOCALAPPDATA").map(PathBuf::from),
    );
    let verb = match action {
        Autosync::Status => "status",
        Autosync::Enable => "enable",
        Autosync::Disable => "disable",
        Autosync::Run => unreachable!(),
    };
    print!("{}", scheduler(verb, &exe)?);
    if verb == "disable" {
        crate::conflict::windows::unregister()?;
    }
    Ok(())
}
