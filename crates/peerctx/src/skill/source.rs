//! Read a single skill without running its code or checking out a Git tree.
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};

pub type Files = BTreeMap<String, Vec<u8>>;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Github {
    pub url: String,
    pub path: String,
    pub reference: String,
    pub revision: String,
}

fn portable_component(s: &str) -> bool {
    let stem = s.split('.').next().unwrap_or("").to_ascii_uppercase();
    !s.is_empty()
        && s != "."
        && s != ".."
        && !s.eq_ignore_ascii_case(".git")
        && !s.ends_with(['.', ' '])
        && !s
            .chars()
            .any(|c| c.is_control() || "<>:\"/\\|?*".contains(c))
        && !matches!(stem.as_str(), "CON" | "NUL" | "PRN" | "AUX")
        && !((stem.starts_with("COM") || stem.starts_with("LPT"))
            && stem.len() == 4
            && stem.as_bytes()[3].is_ascii_digit())
}

pub fn check_path(path: &str) -> Result<()> {
    ensure!(
        path.split('/').all(portable_component),
        "invalid or non-portable skill path {path:?}"
    );
    Ok(())
}

pub fn regular_metadata(path: &Path) -> Result<fs::Metadata> {
    let meta = fs::symlink_metadata(path)?;
    require_regular(path, &meta)?;
    Ok(meta)
}

pub fn require_regular(path: &Path, meta: &fs::Metadata) -> Result<()> {
    #[cfg(windows)]
    let linked = std::os::windows::fs::MetadataExt::file_attributes(meta) & 0x400 != 0;
    #[cfg(not(windows))]
    let linked = meta.is_symlink();
    ensure!(!linked, "refusing to follow a link at {}", path.display());
    ensure!(
        meta.is_file() || meta.is_dir(),
        "expected a regular file or directory at {}",
        path.display()
    );
    Ok(())
}

pub fn check_dir(path: &Path) -> Result<()> {
    let ty = regular_metadata(path)?.file_type();
    ensure!(
        ty.is_dir(),
        "expected a regular directory at {}",
        path.display()
    );
    Ok(())
}

pub fn local(dir: &Path, skip_git: bool) -> Result<Files> {
    check_dir(dir)?;
    let mut files = Files::new();
    let mut todo = vec![dir.to_owned()];
    let mut names = BTreeSet::new();
    while let Some(current) = todo.pop() {
        for entry in fs::read_dir(current)? {
            let entry = entry?;
            let path = entry.path();
            let name = entry
                .file_name()
                .into_string()
                .map_err(|_| anyhow::anyhow!("skill filename is not UTF-8"))?;
            if skip_git && name.eq_ignore_ascii_case(".git") {
                continue;
            }
            ensure!(
                portable_component(&name),
                "non-portable skill filename {name:?}"
            );
            let relative = path
                .strip_prefix(dir)?
                .iter()
                .map(|p| p.to_str().unwrap())
                .collect::<Vec<_>>()
                .join("/");
            ensure!(
                names.insert(relative.to_lowercase()),
                "case-insensitive name collision at {relative}"
            );
            let ty = regular_metadata(&path)?.file_type();
            if ty.is_dir() {
                todo.push(path);
            } else {
                ensure!(
                    ty.is_file(),
                    "expected a regular file at {}",
                    path.display()
                );
                files.insert(relative, fs::read(path)?);
            }
        }
    }
    Ok(files)
}

fn git(dir: &Path, args: &[&str]) -> Result<Vec<u8>> {
    let output = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .context("cannot run git")?;
    ensure!(
        output.status.success(),
        "git {} failed: {}",
        args[0],
        String::from_utf8_lossy(&output.stderr).trim()
    );
    Ok(output.stdout)
}

impl Github {
    pub fn validate(&self) -> Result<()> {
        let slug = self
            .url
            .strip_prefix("https://github.com/")
            .context("use https://github.com/OWNER/REPO")?;
        let parts: Vec<_> = slug.split('/').collect();
        ensure!(
            parts.len() == 2
                && parts.iter().all(|s| !s.is_empty()
                    && *s != "."
                    && *s != ".."
                    && s.bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))),
            "use https://github.com/OWNER/REPO and --path for its skill folder"
        );
        if !self.path.is_empty() {
            check_path(&self.path)?;
        }
        ensure!(
            !self.reference.is_empty()
                && !self.reference.starts_with('-')
                && self
                    .reference
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"._/-".contains(&b)),
            "use a branch, tag or commit for --ref"
        );
        Ok(())
    }

    pub fn fetch(&mut self) -> Result<Files> {
        self.validate()?;
        let tmp = tempfile::tempdir()?;
        // Cloning negotiates the remote's object format (SHA-1 or SHA-256).
        git(
            tmp.path(),
            &[
                "clone",
                "--bare",
                "--depth=1",
                "--no-tags",
                "--",
                &self.url,
                "source",
            ],
        )?;
        let repo = tmp.path().join("source");
        let rev = if self.reference == "HEAD" {
            "HEAD^{commit}"
        } else {
            git(
                &repo,
                &["fetch", "--depth=1", "--no-tags", "origin", &self.reference],
            )?;
            "FETCH_HEAD^{commit}"
        };
        self.revision = String::from_utf8(git(&repo, &["rev-parse", "--verify", rev])?)?
            .trim()
            .to_owned();
        let tree = if self.path.is_empty() {
            self.revision.clone()
        } else {
            format!("{}:{}", self.revision, self.path)
        };
        ensure!(
            git(&repo, &["ls-tree", &tree, "--", "SKILL.md"])?.starts_with(b"100"),
            "the selected GitHub directory needs SKILL.md; use --path to select its folder"
        );
        let listing = git(&repo, &["ls-tree", "-r", "-t", "-z", &tree])?;
        let mut files = Files::new();
        let mut names = BTreeSet::new();
        for entry in listing.split(|b| *b == 0).filter(|e| !e.is_empty()) {
            let (meta, path) = std::str::from_utf8(entry)?
                .split_once('\t')
                .context("invalid git tree")?;
            check_path(path)?;
            ensure!(
                names.insert(path.to_lowercase()),
                "case-insensitive name collision at {path}"
            );
            let fields: Vec<_> = meta.split(' ').collect();
            match fields.as_slice() {
                ["040000", "tree", _] => (),
                ["100644" | "100755", "blob", id] => {
                    files.insert(path.to_owned(), git(&repo, &["cat-file", "blob", id])?);
                }
                _ => bail!(
                    "expected a regular skill file at {path} (links and submodules are unsupported)"
                ),
            }
        }
        Ok(files)
    }
}
