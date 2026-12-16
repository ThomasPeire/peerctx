//! Preview a divergent merge using Git objects. Only explicit approval updates the checkout.
use std::fs;
use std::{
    path::{Path, PathBuf},
    process::Command,
};

use anyhow::{Context, Result, ensure};
use serde::Serialize;

use crate::{
    config::{Config, Paths},
    publication::{self, Upstream, git},
};

use crate::history;
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub mod desktop;
mod lines;
mod regions;
mod terminal;
#[cfg(windows)]
pub mod windows;

const MANUAL: &str =
    "Resolve this conflict with Git in the content checkout, then run `peerctx autosync run`.";
pub const RECOVERY: &str =
    "Run `peerctx resolve` to review both versions, or `peerctx resolve --terminal` over SSH.";

#[derive(Serialize)]
struct FileConflict {
    path: String,
    base: Option<String>,
    local: String,
    remote: String,
    combined: Option<String>,
    lines: Vec<lines::Line>,
    regions: Vec<regions::Region>,
    #[serde(skip)]
    mode: String,
}

#[derive(Serialize)]
struct Review {
    local: String,
    remote: String,
    target: String,
    outgoing: String,
    diff: String,
    files: Vec<FileConflict>,
    #[serde(skip)]
    dest: Upstream,
    #[serde(skip)]
    push_url: String,
    #[serde(skip)]
    tree: String,
}

fn regular_text(repo: &Path, rev: &str, path: &str) -> Result<Option<(String, String)>> {
    let entry = git(
        repo,
        &[
            "ls-tree",
            "--format=%(objectmode) %(objectname)",
            rev,
            "--",
            path,
        ],
    )?;
    if entry.is_empty() {
        return Ok(None);
    }
    let (mode, oid) = entry.split_once(' ').context(MANUAL)?;
    ensure!(matches!(mode, "100644" | "100755"), "{path}: {MANUAL}");
    let out = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(["cat-file", "blob", oid])
        .output()?;
    ensure!(
        out.status.success() && !out.stdout.contains(&0),
        "{path}: {MANUAL}"
    );
    Ok(Some((
        mode.into(),
        String::from_utf8(out.stdout).with_context(|| format!("{path}: {MANUAL}"))?,
    )))
}

// Only combine complete appended rule bullets under the original heading and sensitivity.
fn appended_rules(path: &str, base: Option<&str>, local: &str, remote: &str) -> Option<String> {
    let parts: Vec<_> = path.split('/').collect();
    let prefix = match parts.as_slice() {
        ["context", file] => {
            let level = file.strip_prefix("90-rules-")?.strip_suffix(".md")?;
            if !matches!(level, "public" | "professional" | "private") {
                return None;
            }
            format!("---\nsensitivity: {level}\n---\n# Rules\n\n")
        }
        ["machines", file] if file.ends_with(".md") => String::new(),
        ["scopes", _, "context.md"] => String::new(),
        _ => return None,
    };
    let base = base.unwrap_or(&prefix);
    if !base.is_empty() && !base.ends_with('\n') {
        return None;
    }
    let a = local.strip_prefix(base)?;
    let b = remote.strip_prefix(base)?;
    if [a, b].iter().any(|tail| {
        tail.is_empty()
            || !tail.ends_with('\n')
            || tail.lines().any(|line| {
                !line
                    .strip_prefix("- ")
                    .is_some_and(|s| !s.trim().is_empty())
            })
    }) {
        return None;
    }
    let mut result = local.to_owned();
    for line in b.split_inclusive('\n') {
        if !local.lines().any(|l| Some(l) == line.lines().next()) {
            result.push_str(line);
        }
    }
    Some(result)
}

fn ready(repo: &Path) -> Result<()> {
    ensure!(crate::git::is_checkout(repo), "No content checkout");
    ensure!(
        git(
            repo,
            &[
                "status",
                "--porcelain",
                "--untracked-files=all",
                "--ignore-submodules=none"
            ]
        )?
        .is_empty(),
        "Review or commit pending edits before opening the resolver."
    );
    let dir = PathBuf::from(git(repo, &["rev-parse", "--absolute-git-dir"])?);
    for marker in [
        "MERGE_HEAD",
        "CHERRY_PICK_HEAD",
        "REVERT_HEAD",
        "rebase-merge",
        "rebase-apply",
        "sequencer",
        "BISECT_LOG",
    ] {
        ensure!(
            !dir.join(marker).try_exists()?,
            "Finish the Git operation in progress first."
        );
    }
    ensure!(
        git(repo, &["ls-files", "-v", "-z"])?
            .split_terminator('\0')
            .all(|line| line.starts_with("H ")),
        "Review skip-worktree or assume-unchanged entries with Git first."
    );
    Ok(())
}

fn push_url(repo: &Path, dest: &Upstream) -> Result<String> {
    let urls = git(
        repo,
        &["remote", "get-url", "--push", "--all", "--", &dest.remote],
    )?;
    ensure!(
        urls.lines().count() == 1,
        "Review multiple push destinations with Git first."
    );
    Ok(urls)
}

fn preview(repo: &Path) -> Result<Review> {
    ready(repo)?;
    let dest = publication::upstream(repo).context("Configure a tracking branch first.")?;
    git(repo, &["fetch", "--no-tags", "--", &dest.remote])
        .context("Could not refresh the upstream; check remote access.")?;
    let local = git(repo, &["rev-parse", "HEAD"])?;
    let remote = git(repo, &["rev-parse", "@{upstream}"])?;
    let base = git(repo, &["merge-base", "--all", &local, &remote]).context(MANUAL)?;
    ensure!(base.lines().count() == 1, "{MANUAL}");
    ensure!(
        base != local && base != remote,
        "There are no diverged commits to resolve. Check `peerctx status`."
    );
    let merged = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args([
            "merge-tree",
            "--write-tree",
            "--name-only",
            "-z",
            &local,
            &remote,
        ])
        .env("LC_ALL", "C")
        .output()?;
    ensure!(
        matches!(merged.status.code(), Some(0 | 1)),
        "Cannot preview the merge; peerctx resolve requires Git 2.38 or newer. {MANUAL}"
    );
    let raw = String::from_utf8(merged.stdout).context(MANUAL)?;
    let mut fields = raw.split_terminator('\0');
    let tree = fields.next().context(MANUAL)?.to_owned();
    let names: Vec<_> = fields.by_ref().take_while(|s| !s.is_empty()).collect();
    while let Some(count) = fields.next() {
        let n: usize = count.parse().context(MANUAL)?;
        for _ in 0..n {
            fields.next().context(MANUAL)?;
        }
        let kind = fields.next().context(MANUAL)?;
        ensure!(
            matches!(kind, "Auto-merging" | "CONFLICT (contents)"),
            "{kind}. {MANUAL}"
        );
        fields.next().context(MANUAL)?;
    }
    ensure!(merged.status.success() || !names.is_empty(), "{MANUAL}");
    let mut files = Vec::new();
    for path in names {
        let before = regular_text(repo, &base, path)?;
        let (mode, ours) = regular_text(repo, &local, path)?.context(MANUAL)?;
        let (other_mode, theirs) = regular_text(repo, &remote, path)?.context(MANUAL)?;
        ensure!(
            mode == other_mode && before.as_ref().is_none_or(|(m, _)| m == &mode),
            "{path}: {MANUAL}"
        );
        let base = before.map(|(_, text)| text);
        let combined = appended_rules(path, base.as_deref(), &ours, &theirs);
        let lines = lines::compare(&ours, &theirs);
        files.push(FileConflict {
            regions: regions::compare(base.as_deref().unwrap_or_default(), &ours, &theirs),
            lines,
            path: path.into(),
            base,
            local: ours,
            remote: theirs,
            mode,
            combined,
        });
    }
    Ok(Review {
        target: format!("{}/{}", dest.remote, dest.branch),
        outgoing: git(repo, &["log", "--oneline", &format!("{remote}..{local}")])?,
        diff: git(
            repo,
            &[
                "diff",
                "--no-color",
                "--no-ext-diff",
                "--no-textconv",
                &remote,
                &tree,
            ],
        )?,
        push_url: push_url(repo, &dest)?,
        local,
        remote,
        tree,
        files,
        dest,
    })
}

fn save(repo: &Path, review: &Review, results: &[String]) -> Result<()> {
    ready(repo)?;
    ensure!(
        publication::upstream(repo).as_ref() == Some(&review.dest)
            && push_url(repo, &review.dest)? == review.push_url
            && git(repo, &["rev-parse", "HEAD"])? == review.local
            && git(repo, &["rev-parse", "@{upstream}"])? == review.remote,
        "The checkout or upstream changed. Reopen the resolver."
    );
    ensure!(
        results.len() == review.files.len(),
        "Review every conflicting file first."
    );
    let tmp = tempfile::tempdir()?;
    let index = tmp.path().join("index");
    let indexed = |args: &[&str]| -> Result<String> {
        let out = Command::new("git")
            .arg("-C")
            .arg(repo)
            .env("GIT_INDEX_FILE", &index)
            .args(args)
            .output()?;
        ensure!(
            out.status.success(),
            "Could not build the reviewed Git tree: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        Ok(String::from_utf8(out.stdout)?.trim_end().into())
    };
    indexed(&["read-tree", &review.tree])?;
    let file = tmp.path().join("result");
    for (conflict, result) in review.files.iter().zip(results) {
        fs::write(&file, result)?;
        let blob = git(
            repo,
            &[
                "hash-object",
                "-w",
                "--no-filters",
                "--",
                file.to_str().context("invalid temp path")?,
            ],
        )?;
        indexed(&[
            "update-index",
            "--cacheinfo",
            &conflict.mode,
            &blob,
            &conflict.path,
        ])?;
    }
    let tree = indexed(&["write-tree"])?;
    let commit = git(
        repo,
        &[
            "commit-tree",
            &tree,
            "-p",
            &review.local,
            "-p",
            &review.remote,
            "-m",
            "Merge reviewed peerctx context",
        ],
    )?;
    git(
        repo,
        &[
            "merge",
            "--ff-only",
            "--no-autostash",
            "--no-overwrite-ignore",
            &commit,
        ],
    )?;
    publication::push_pinned(repo, &review.dest, &commit, &review.remote)
        .with_context(|| format!("Resolution saved locally as {commit}. Review git status -sb and retry git push. If upstream changed, reopen peerctx resolve."))?;
    Ok(())
}

pub fn run(paths: &Paths, print_only: bool, terminal: bool, editor: Option<&Path>) -> Result<()> {
    let config = Config::load(paths)?;
    let review = preview(&config.content)?;
    if print_only {
        println!("{}", serde_json::to_string_pretty(&review)?);
        return Ok(());
    }
    let decision = if terminal {
        terminal::edit(&review, editor)?
    } else {
        edit(&review)?
    };
    if let Some(results) = decision {
        let _lock = history::lock(paths, "sync.lock")?;
        let current = Config::load(paths)?;
        ensure!(
            config.content == current.content && config.machine == current.machine,
            "Machine link changed. Reopen the resolver."
        );
        save(&config.content, &review, &results)?;
        let mut history = history::History::load(paths, &config)?;
        crate::receive::run(paths, &config, &mut history)
            .context("Published the resolution. Check `peerctx status` for the receiving step.")?;
        println!("Published and applied the reviewed resolution.");
    }
    Ok(())
}

#[cfg(windows)]
use windows::edit;

#[cfg(any(target_os = "linux", target_os = "macos"))]
use desktop::edit;
#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
fn edit(review: &Review) -> Result<Option<Vec<String>>> {
    terminal::edit(review, None)
}

#[cfg(test)]
mod tests;
