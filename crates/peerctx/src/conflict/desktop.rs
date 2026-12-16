//! Optional graphical review and scheduled desktop alerts for Linux and macOS.
#[cfg(target_os = "macos")]
use std::process::Stdio;
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

use anyhow::{Context, Result};

use super::{Review, terminal};
use crate::{
    config::{Config, Paths},
    history, publication,
};

fn desktop_session() -> bool {
    if env::var_os("SSH_CONNECTION").is_some() || env::var_os("SSH_TTY").is_some() {
        return false;
    }
    #[cfg(target_os = "linux")]
    {
        env::var_os("DISPLAY").is_some() || env::var_os("WAYLAND_DISPLAY").is_some()
    }
    #[cfg(target_os = "macos")]
    {
        use std::os::unix::fs::MetadataExt;
        // The logged-in desktop user owns the console device.
        dirs::home_dir()
            .and_then(|home| fs::metadata(home).ok())
            .zip(fs::metadata("/dev/console").ok())
            .is_some_and(|(home, console)| home.uid() == console.uid())
    }
}

pub(super) fn edit(review: &Review) -> Result<Option<Vec<String>>> {
    if !desktop_session() {
        return terminal::edit(review, None);
    }
    let dir = tempfile::tempdir()?;
    let input = dir.path().join("review.json");
    let output = dir.path().join("approved.json");
    history::save_json(&input, review)?;
    let status = Command::new("python3")
        .args(["-I", "-c", include_str!("editor.py")])
        .arg(&input)
        .arg(&output)
        .status();
    match status {
        Ok(s) if s.success() => (),
        Ok(s) if s.code() == Some(78) => {
            eprintln!(
                "Python Tk or the graphical session is unavailable. Opening terminal review."
            );
            return terminal::edit(review, None);
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            eprintln!("Python 3 is unavailable. Opening terminal review.");
            return terminal::edit(review, None);
        }
        other => anyhow::bail!(
            "Could not finish the conflict window ({other:?}). Run `peerctx resolve --terminal`."
        ),
    }
    if !output.try_exists()? {
        return Ok(None);
    }
    Ok(Some(serde_json::from_slice(&fs::read(output)?)?))
}

fn marker(paths: &Paths) -> PathBuf {
    paths
        .state_file
        .with_file_name("desktop-conflict-notification.json")
}

pub fn clear(paths: &Paths) {
    let _ = fs::remove_file(marker(paths));
}

pub fn notify(paths: &Paths, config: &Config) -> Result<()> {
    if env::var("PEERCTX_DESKTOP_NOTICE").as_deref() != Ok("1") || !desktop_session() {
        return Ok(());
    }
    let marker = marker(paths);
    let branch = publication::git(&config.content, &["symbolic-ref", "HEAD"])?;
    let identity = (&config.content, &config.machine, branch);
    let episode = serde_json::to_string_pretty(&identity)?;
    if fs::read_to_string(&marker).is_ok_and(|s| s.trim_end() == episode) {
        return Ok(());
    }
    history::save_json(&marker, &identity)?;
    if let Err(e) = launch_notice(&marker, &episode) {
        fs::remove_file(&marker)?;
        return Err(e);
    }
    Ok(())
}

fn launch_notice(marker: &Path, episode: &str) -> Result<()> {
    #[cfg(target_os = "linux")]
    let mut cmd = {
        // A child in the oneshot service's cgroup would be killed as soon as autosync exits.
        let mut cmd = Command::new("systemd-run");
        // Pass literal paths and the script through Environment rather than ExecStart,
        // where systemd expands dollar signs in arguments.
        cmd.env("PEERCTX_NOTICE_SCRIPT", include_str!("notice.sh"))
            .args([
                "--user",
                "--quiet",
                "--collect",
                "--setenv=PEERCTX_NOTICE_SCRIPT",
                "--setenv=PEERCTX_NOTICE_EXE",
                "--setenv=PEERCTX_NOTICE_FILE",
                "--setenv=PEERCTX_NOTICE_EPISODE",
                "--",
                "/bin/sh",
                "-c",
                "printenv PEERCTX_NOTICE_SCRIPT | /bin/sh",
            ]);
        cmd
    };
    #[cfg(target_os = "macos")]
    let mut cmd = {
        let mut cmd = Command::new("/bin/sh");
        cmd.args(["-c", include_str!("notice.sh")]);
        cmd
    };
    cmd.env("PEERCTX_NOTICE_EXE", env::current_exe()?)
        .env("PEERCTX_NOTICE_FILE", marker)
        .env("PEERCTX_NOTICE_EPISODE", episode);
    #[cfg(target_os = "linux")]
    {
        let out = cmd
            .output()
            .context("Failed to start desktop notification")?;
        anyhow::ensure!(
            out.status.success(),
            "Failed to schedule desktop notification: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    #[cfg(target_os = "macos")]
    {
        cmd.stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .context("Failed to start desktop notification")?;
    }
    Ok(())
}
