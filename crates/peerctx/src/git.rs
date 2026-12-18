//! The little peerctx needs from git, through the `git` command: it reads
//! every repo format (SHA-256 included) and handles worktrees.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};

/// A checkout: a repo or one of its worktrees.
#[derive(Debug, Clone)]
pub struct Repo {
    /// The top of the working tree.
    pub root: PathBuf,
    /// The `.git` directory shared by all worktrees; `info/exclude` lives here.
    pub common_dir: PathBuf,
    pub remotes: Vec<String>,
}

impl Repo {
    /// The checkout that contains `dir`, or none when `dir` is not in one.
    pub fn containing(dir: &Path) -> Result<Option<Self>> {
        let output = git(dir)
            .args([
                "rev-parse",
                "--path-format=absolute",
                "--show-toplevel",
                "--git-common-dir",
            ])
            .output()
            .context("cannot run `git`; is it installed?")?;
        if !output.status.success() {
            return Ok(None);
        }
        let text =
            String::from_utf8(output.stdout).context("git printed a path that is not UTF-8")?;
        let mut lines = text.lines();
        let (Some(root), Some(common_dir)) = (lines.next(), lines.next()) else {
            bail!("unexpected output of `git rev-parse` in {}", dir.display());
        };
        let root = PathBuf::from(root);
        Ok(Some(Self {
            remotes: remotes(&root)?,
            root,
            common_dir: PathBuf::from(common_dir),
        }))
    }

    /// A setting of this repo, such as `core.hooksPath`; none when unset.
    pub fn config(&self, key: &str) -> Result<Option<String>> {
        let output = git(&self.root)
            .args(["config", "--get", key])
            .output()
            .context("cannot run `git`")?;
        Ok(output
            .status
            .success()
            .then(|| String::from_utf8_lossy(&output.stdout).trim().to_string()))
    }

    /// Whether a project already owns any part of this workspace skill.
    pub fn tracks(&self, relative: &Path) -> Result<bool> {
        let out = git(&self.root)
            .args(["--literal-pathspecs", "ls-files", "-z", "--"])
            .arg(relative)
            .output()?;
        anyhow::ensure!(
            out.status.success(),
            "cannot check tracked files in {}",
            self.root.display()
        );
        Ok(!out.stdout.is_empty())
    }

    /// Adds `patterns` to `info/exclude`, so the files stay out of `git status`
    /// in every worktree without touching the repo's own `.gitignore`.
    pub fn exclude(&self, patterns: &[&str]) -> Result<()> {
        let path = self.common_dir.join("info/exclude");
        let current = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(error) => {
                return Err(error).with_context(|| format!("cannot read {}", path.display()));
            }
        };
        let missing: Vec<&str> = patterns
            .iter()
            .copied()
            .filter(|pattern| !current.lines().any(|line| line.trim() == *pattern))
            .collect();
        if missing.is_empty() {
            return Ok(());
        }
        let mut text = current;
        if !text.is_empty() && !text.ends_with('\n') {
            text.push('\n');
        }
        text.push_str("# Written by peerctx: its context files stay out of git status.\n");
        for pattern in missing {
            text.push_str(pattern);
            text.push('\n');
        }
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::write(&path, text).with_context(|| format!("cannot write {}", path.display()))
    }
}

fn remotes(root: &Path) -> Result<Vec<String>> {
    let output = git(root)
        .args(["config", "--get-regexp", r"^remote\..*\.url$"])
        .output()
        .context("cannot run `git`")?;
    // Exit code 1 means no remotes.
    let text = String::from_utf8_lossy(&output.stdout);
    Ok(text
        .lines()
        .filter_map(|line| line.split_once(' ').map(|(_, url)| url.to_string()))
        .collect())
}

fn git(dir: &Path) -> Command {
    let mut command = Command::new("git");
    command.arg("-C").arg(dir);
    command
}

/// Whether `dir` is the top of a checkout (`.git` is a directory, or a file
/// for a worktree).
pub fn is_checkout(dir: &Path) -> bool {
    dir.join(".git").exists()
}
