//! Receive from the configured upstream. Never publish or stash local work.
use std::path::Path;
use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail, ensure};

use crate::config::{Config, Paths};
#[cfg(any(target_os = "linux", target_os = "macos"))]
use crate::conflict::desktop as notifications;
#[cfg(windows)]
use crate::conflict::windows as notifications;
use crate::history::History;

#[derive(Debug)]
struct Diverged;

impl std::fmt::Display for Diverged {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("local and upstream commits diverged")
    }
}

impl std::error::Error for Diverged {}

fn git(repo: &Path, args: &[&str]) -> Result<String> {
    ensure!(
        crate::git::is_checkout(repo),
        "content directory is not a Git checkout"
    );
    let output = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(args)
        .env("LC_ALL", "C")
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GCM_INTERACTIVE", "never")
        .stdin(Stdio::null())
        .output()
        .context("cannot start git")?;
    if !output.status.success() {
        // Git errors may contain private remote URLs and credentials. Store a diagnosis.
        let error = String::from_utf8_lossy(&output.stderr).to_lowercase();
        let reason = if args.first() == Some(&"pull")
            && error
                .lines()
                .any(|line| line.starts_with("fatal: not possible to fast-forward"))
        {
            return Err(anyhow::Error::new(Diverged));
        } else if error.contains("authentication")
            || error.contains("permission denied")
            || error.contains("username")
        {
            "Git authentication failed; restore noninteractive read access to the remote"
        } else if error.contains("not appear to be a git repository")
            || error.contains("could not read from remote")
            || error.contains("not found")
        {
            "Git could not open the repository or upstream; check the remote location and read access"
        } else if error.contains("could not resolve")
            || error.contains("unable to access")
            || error.contains("timed out")
        {
            "remote is unreachable; check connectivity and the remote location"
        } else {
            "Git command failed"
        };
        bail!("git {}: {reason}", args.join(" "));
    }
    Ok(String::from_utf8_lossy(&output.stdout)
        .trim_end()
        .to_owned())
}

fn changes(repo: &Path) -> Result<String> {
    git(
        repo,
        &[
            "status",
            "--porcelain",
            "--untracked-files=all",
            "--ignore-submodules=none",
        ],
    )
}

pub fn revision(repo: &Path) -> String {
    let Ok(commit) = git(
        repo,
        &["log", "-1", "--no-show-signature", "--format=%H %s"],
    ) else {
        return "revision unknown".into();
    };
    match changes(repo) {
        Ok(s) if s.is_empty() => commit,
        Ok(_) => format!("{commit} (plus local changes)"),
        Err(_) => format!("{commit} (local changes unknown)"),
    }
}

pub fn print_checkout(repo: &Path) {
    match changes(repo) {
        Ok(s) if s.is_empty() => println!("Local changes: clean"),
        Ok(s) => println!("Local changes:\n{s}"),
        Err(e) => println!("Local changes: unknown ({e})"),
    }
    match git(
        repo,
        &["rev-list", "--left-right", "--count", "HEAD...@{upstream}"],
    ) {
        Ok(ref counts) if let Some((ahead, behind)) = counts.split_once('\t') => {
            println!(
                "Unpushed commits: {ahead}, behind: {behind} (last known upstream; remote not queried)"
            );
        }
        _ => println!(
            "Unpushed commits: unknown (no usable upstream comparison; remote not queried)"
        ),
    }
}

const RETRY: &str = "In the content checkout, run `git status -sb`, resolve local work or upstream access, then retry `peerctx autosync run`.";

pub fn run(paths: &Paths, config: &Config, history: &mut History) -> Result<()> {
    history.begin(paths, "pull", RETRY)?;
    let repo = &config.content;
    let pull = || -> Result<()> {
        ensure!(
            changes(repo)?.is_empty(),
            "local changes in the content checkout; review and commit or move them before receiving"
        );
        git(repo, &["rev-parse", "--verify", "@{upstream}"])
            .context("no usable upstream; inspect `git branch -vv` and configure the branch's tracking remote")?;
        git(
            repo,
            &["pull", "--no-rebase", "--ff-only", "--no-autostash"],
        )?;
        Ok(())
    };
    if let Err(e) = pull() {
        let recovery = if e.is::<Diverged>() {
            #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
            if let Err(error) = notifications::notify(paths, config) {
                let reason = anyhow::anyhow!("{e:#}. Desktop notification unavailable: {error:#}");
                history.fail(paths, &reason, crate::conflict::RECOVERY)?;
                return Err(reason.context(crate::conflict::RECOVERY));
            }
            crate::conflict::RECOVERY
        } else {
            RETRY
        };
        history.fail(paths, &e, recovery)?;
        return Err(e.context(recovery));
    }
    #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
    notifications::clear(paths);
    let upstream = git(
        repo,
        &[
            "log",
            "-1",
            "--no-show-signature",
            "--format=%H %s",
            "@{upstream}",
        ],
    )
    .unwrap_or_else(|_| "upstream revision unknown".into());
    history.pulled(paths, upstream)?;
    crate::full_apply(paths, config, history, false, None)
}
