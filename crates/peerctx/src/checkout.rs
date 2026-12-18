//! Changes to the checkout, including the original contents for preview revalidation.
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use toml_edit::DocumentMut;

use crate::skill;

#[derive(PartialEq)]
pub(super) enum Change {
    Write {
        path: PathBuf,
        original: Option<String>,
        text: String,
    },
    Delete {
        dir: PathBuf,
        files: Vec<(PathBuf, String)>,
    },
}

pub(super) fn read(path: &Path) -> Result<Option<String>> {
    match fs::symlink_metadata(path) {
        Ok(meta) => skill::require_regular(path, &meta)?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.into()),
    }
    Ok(Some(fs::read_to_string(path)?))
}

impl Change {
    /// Update one item in an existing machine array, preserving other settings and comments.
    pub fn machine_entry(
        root: &Path,
        machine: &str,
        key: &str,
        value: &str,
        add: bool,
    ) -> Result<Self> {
        let dir = root.join("machines");
        skill::check_dir(&dir)?;
        let path = dir.join(format!("{machine}.toml"));
        skill::require_regular(&path, &fs::symlink_metadata(&path)?)?;
        Self::toml(path, |doc| {
            let array = doc
                .get_mut(key)
                .and_then(|item| item.as_array_mut())
                .with_context(|| format!("missing {key} array"))?;
            if add {
                array.push(value);
            } else {
                array.retain(|entry| entry.as_str() != Some(value));
            }
            Ok(())
        })
    }

    pub(super) fn toml(
        path: PathBuf,
        edit: impl FnOnce(&mut DocumentMut) -> Result<()>,
    ) -> Result<Self> {
        let original = fs::read_to_string(&path)?;
        let mut doc = original.parse::<DocumentMut>()?;
        edit(&mut doc)?;
        Ok(Self::Write {
            path,
            original: Some(original),
            text: doc.to_string(),
        })
    }

    pub(super) fn reviewed_files(dir: &Path) -> Result<Vec<(PathBuf, String)>> {
        skill::check_dir(dir)?;
        let mut files = vec![];
        for entry in fs::read_dir(dir)? {
            let path = entry?.path();
            ensure!(
                matches!(
                    path.file_name().and_then(|n| n.to_str()),
                    Some("engagement.toml" | "context.md")
                ),
                "move unexpected file {} before removing the engagement",
                path.display()
            );
            files.push((
                PathBuf::from(path.file_name().unwrap()),
                read(&path)?.context("engagement file disappeared")?,
            ));
        }
        files.sort();
        Ok(files)
    }

    pub(super) fn save(self) -> Result<()> {
        match self {
            Self::Write {
                path,
                original,
                text,
            } => {
                let mut file = tempfile::NamedTempFile::new_in(path.parent().unwrap())?;
                file.write_all(text.as_bytes())?;
                if original.is_some() {
                    file.persist(path)?;
                } else {
                    file.persist_noclobber(path)?;
                }
            }
            Self::Delete { dir, files } => {
                // Move both files out of the active checkout layout in one operation.
                let root = dir.ancestors().nth(2).context("missing checkout root")?;
                let staging = tempfile::tempdir_in(root)?;
                let moved = staging.path().join("removed");
                fs::rename(&dir, &moved)?;
                let saved = staging.keep();
                ensure!(
                    Self::reviewed_files(&moved)? == files,
                    "engagement changed during removal; files retained in {}",
                    saved.display()
                );
                for (file, _) in files {
                    let path = moved.join(file);
                    fs::remove_file(&path)
                        .with_context(|| format!("check remaining files in {}", moved.display()))?;
                }
                fs::remove_dir(&moved)?;
                fs::remove_dir(saved)?;
            }
        }
        Ok(())
    }
}
