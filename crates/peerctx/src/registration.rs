//! Commit a newly created machine entry and optionally publish it to its upstream.
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, ensure};

use crate::prompt::confirm;

#[derive(PartialEq)]
pub struct Upstream {
    pub remote: String,
    pub branch: String,
    tracking: String,
    local: String,
}

fn git(dir: &Path, args: &[&str]) -> Result<String> {
    let output = Command::new("git").arg("-C").arg(dir).args(args).output()?;
    ensure!(
        output.status.success(),
        "git {} failed: {}",
        args[0],
        String::from_utf8_lossy(&output.stderr).trim()
    );
    Ok(String::from_utf8(output.stdout)?.trim_end().to_owned())
}

pub fn upstream(dir: &Path) -> Option<Upstream> {
    if !crate::git::is_checkout(dir) {
        return None;
    }
    let local = git(dir, &["symbolic-ref", "--quiet", "HEAD"]).ok()?;
    let fields = git(
        dir,
        &[
            "for-each-ref",
            "--format=%(refname)%09%(upstream:remotename)%09%(upstream:remoteref)%09%(upstream)",
            &local,
        ],
    )
    .ok()?;
    let line = fields
        .lines()
        .find(|line| line.split('\t').next() == Some(&local))?;
    let mut parts = line.split('\t').skip(1);
    let remote = parts.next()?;
    let branch = parts.next()?.strip_prefix("refs/heads/")?;
    let tracking = parts.next()?;
    if remote.is_empty() || remote == "." || tracking.is_empty() {
        return None;
    }
    Some(Upstream {
        local,
        remote: remote.into(),
        branch: branch.into(),
        tracking: tracking.into(),
    })
}

pub fn commit(dir: &Path, machine: &str, file: &str, dest: Option<&Upstream>) -> Result<()> {
    ensure!(
        crate::git::is_checkout(dir),
        "Saved {file}. Open the content checkout to commit it."
    );
    let message = format!("Register {machine}");
    git(dir, &["add", "--", file])
        .and_then(|_| git(dir, &["commit", "--only", "-m", &message, "--", file]))
        .with_context(|| format!("Saved {file}. Fix the Git error, then run git commit --only -m \"{message}\" -- {file} in the content checkout."))?;
    let revision = git(dir, &["rev-parse", "HEAD"])?;
    println!("Committed {file}: {revision}");
    if let Some(dest) = dest {
        publish(dir, dest, &revision).with_context(|| format!(
            "Registration commit {revision} is local. Check git status -sb and upstream access, then retry with git push after reviewing outgoing commits."
        ))?;
    }
    Ok(())
}

fn publish(dir: &Path, dest: &Upstream, revision: &str) -> Result<()> {
    ensure!(
        upstream(dir).as_ref() == Some(dest),
        "Upstream changed during registration."
    );
    let base = git(dir, &["rev-parse", "--verify", &dest.tracking])?;
    git(dir, &["merge-base", "--is-ancestor", &base, revision])
        .context("The branch has diverged from its upstream.")?;
    let others = git(dir, &["log", "--oneline", &format!("{base}..{revision}^")])?;
    if !others.is_empty() {
        println!("These earlier local commits would also be published:\n{others}");
        if !confirm("Publish these commits together with the registration?")? {
            println!("Registration kept locally.");
            return Ok(());
        }
    }

    // Pin both ends of the reviewed fast-forward so a concurrent ref update
    // cannot add outgoing commits or overwrite changes at the remote.
    let branch = format!("refs/heads/{}", dest.branch);
    git(
        dir,
        &[
            "push",
            "--no-follow-tags",
            "--recurse-submodules=no",
            &format!("--force-with-lease={branch}:{base}"),
            "--",
            &dest.remote,
            &format!("{revision}:{branch}"),
        ],
    )?;
    println!(
        "Published {revision} to {} on {}.",
        dest.branch, dest.remote
    );
    Ok(())
}
