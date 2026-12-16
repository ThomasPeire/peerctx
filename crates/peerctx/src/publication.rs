//! Commit reviewed paths and optionally publish them to the selected upstream.
use std::io::Write;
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

pub(super) fn git(dir: &Path, args: &[&str]) -> Result<String> {
    let output = Command::new("git")
        .arg("--literal-pathspecs")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()?;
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

pub fn paths_clean(dir: &Path, files: &[&str]) -> Result<bool> {
    let mut args = vec![
        "status",
        "--porcelain",
        "--untracked-files=all",
        "--ignored",
        "--",
    ];
    args.extend_from_slice(files);
    if !git(dir, &args)?.is_empty() {
        return Ok(false);
    }
    // Git status can omit local edits for assume-unchanged or skip-worktree entries.
    let mut entries = vec!["ls-files", "-v", "--"];
    entries.extend_from_slice(files);
    Ok(git(dir, &entries)?
        .lines()
        .all(|line| line.starts_with("H ")))
}

pub fn commit(dir: &Path, message: &str, files: &[&str]) -> Result<String> {
    let labels = files.join(", ");
    ensure!(
        crate::git::is_checkout(dir),
        "Saved {labels}. Open the content checkout to commit the change."
    );
    let mut add = vec!["add", "--"];
    add.extend_from_slice(files);
    let mut commit = vec!["commit", "--only", "-m", message, "--"];
    commit.extend_from_slice(files);
    git(dir, &add)
        .and_then(|_| git(dir, &commit))
        .with_context(|| format!("Saved {labels}. Review git status and resolve the Git error before committing the saved files."))?;
    let revision = git(dir, &["rev-parse", "HEAD"])?;
    println!("Committed {labels}: {revision}");
    Ok(revision)
}

/// Compare the committed change to the preview, including its starting contents.
/// Clean filters and line endings are interpreted by Git for the destination path.
pub fn verify_rule(
    dir: &Path,
    revision: &str,
    changes: &[(&str, Option<&str>, String)],
) -> Result<()> {
    let parent = format!("{revision}^");
    let changed = git(
        dir,
        &[
            "diff",
            "--no-renames",
            "--name-only",
            "-z",
            &parent,
            revision,
        ],
    )?;
    ensure!(
        changed.split_terminator('\0').count() == changes.len()
            && changed
                .split_terminator('\0')
                .all(|path| changes.iter().any(|(name, _, _)| *name == path)),
        "Committed paths differ from the rule preview"
    );
    for (name, before, after) in changes {
        for (tree, contents) in [(parent.as_str(), *before), (revision, Some(after.as_str()))] {
            let blob = git(
                dir,
                &["ls-tree", "--format=%(objectname)", tree, "--", name],
            )?;
            if let Some(text) = contents {
                let mut file = tempfile::NamedTempFile::new()?;
                file.write_all(text.as_bytes())?;
                let expected = git(
                    dir,
                    &[
                        "hash-object",
                        &format!("--path={name}"),
                        "--",
                        file.path().to_str().context("invalid temporary path")?,
                    ],
                )?;
                ensure!(blob == expected, "{name} changed outside the rule preview");
            } else {
                ensure!(
                    blob.is_empty(),
                    "{name} already existed in the parent commit"
                );
            }
        }
    }
    Ok(())
}

pub fn publish(dir: &Path, dest: &Upstream, revision: &str) -> Result<()> {
    push_reviewed(dir, dest, revision).with_context(|| format!(
        "Commit {revision} is local. Check git status -sb and upstream access, then retry with git push after reviewing outgoing commits. For diverged branches on Windows, run `peerctx resolve`."
    ))
}

fn push_reviewed(dir: &Path, dest: &Upstream, revision: &str) -> Result<()> {
    ensure!(
        upstream(dir).as_ref() == Some(dest),
        "The upstream changed during review."
    );
    let base = git(dir, &["rev-parse", "--verify", &dest.tracking])?;
    git(dir, &["merge-base", "--is-ancestor", &base, revision])
        .context("The branch has diverged from its upstream.")?;
    let others = git(dir, &["log", "--oneline", &format!("{base}..{revision}^")])?;
    if !others.is_empty() {
        println!("These earlier local commits would also be published:\n{others}");
        if !confirm("Publish these commits together with the reviewed change?")? {
            println!("Commit kept locally.");
            return Ok(());
        }
    }

    push_pinned(dir, dest, revision, &base)
}

pub(super) fn push_pinned(dir: &Path, dest: &Upstream, revision: &str, base: &str) -> Result<()> {
    ensure!(
        upstream(dir).as_ref() == Some(dest),
        "The upstream changed during review."
    );
    git(dir, &["merge-base", "--is-ancestor", base, revision])?;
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
