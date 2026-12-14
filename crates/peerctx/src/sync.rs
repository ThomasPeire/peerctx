//! Writes the generated files and keeps track of which ones peerctx owns.
//!
//! Every file peerctx writes is recorded with its SHA-256 in the state file.
//! A file is only replaced or removed while it still has that hash, so hand
//! edits and files peerctx did not write are never overwritten silently.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::layers::GlobalLayer;

/// A file peerctx wants on disk.
struct Output {
    path: PathBuf,
    contents: Vec<u8>,
}

/// What a sync of the global layer would do, given what is on disk now.
pub fn plan_global(layer: &GlobalLayer, home: &Path, state_file: &Path) -> Result<Vec<Change>> {
    plan(global_outputs(layer, home)?, &State::load(state_file)?)
}

/// Every file of the global layer: the instructions and the skills, per agent.
fn global_outputs(layer: &GlobalLayer, home: &Path) -> Result<Vec<Output>> {
    let document = layer.document().into_bytes();
    let mut outputs = Vec::new();
    for &agent in layer.agents {
        outputs.push(Output {
            path: agent.instructions_file(home),
            contents: document.clone(),
        });
        for skill in layer.skills {
            let target = agent.skills_dir(home).join(&skill.name);
            for file in files_below(&skill.dir)? {
                let relative = file
                    .strip_prefix(&skill.dir)
                    .expect("file lies below the skill");
                outputs.push(Output {
                    path: target.join(relative),
                    contents: fs::read(&file)?,
                });
            }
        }
    }
    Ok(outputs)
}

#[derive(Default, Serialize, Deserialize)]
struct State {
    /// Absolute path of each owned file and the SHA-256 peerctx wrote.
    files: BTreeMap<PathBuf, String>,
}

impl State {
    fn load(path: &Path) -> Result<Self> {
        match fs::read_to_string(path) {
            Ok(text) => {
                serde_json::from_str(&text).with_context(|| format!("invalid {}", path.display()))
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(error).with_context(|| format!("cannot read {}", path.display())),
        }
    }

    fn save(&self, path: &Path) -> Result<()> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::write(path, serde_json::to_string_pretty(self)? + "\n")?;
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Already as generated.
    UpToDate,
    Create,
    Update,
    /// Generated before, no longer part of the output, unchanged: removed.
    Remove,
    /// Exists but peerctx did not write it, or it was edited since.
    Conflict,
    /// Generated before, no longer part of the output, edited since: left in
    /// place and no longer tracked.
    Release,
}

pub struct Change {
    pub path: PathBuf,
    pub action: Action,
    contents: Option<Vec<u8>>,
}

fn plan(outputs: Vec<Output>, state: &State) -> Result<Vec<Change>> {
    let mut changes = Vec::new();
    let mut wanted = BTreeSet::new();

    for output in outputs {
        wanted.insert(output.path.clone());
        let action = match current_hash(&output.path)? {
            None => Action::Create,
            Some(hash) if hash == sha256(&output.contents) => Action::UpToDate,
            Some(hash) if state.files.get(&output.path) == Some(&hash) => Action::Update,
            Some(_) => Action::Conflict,
        };
        changes.push(Change {
            path: output.path,
            action,
            contents: Some(output.contents),
        });
    }

    for (path, recorded) in &state.files {
        if wanted.contains(path) {
            continue;
        }
        let action = match current_hash(path)? {
            None => continue,
            Some(hash) if &hash == recorded => Action::Remove,
            Some(_) => Action::Release,
        };
        changes.push(Change {
            path: path.clone(),
            action,
            contents: None,
        });
    }
    Ok(changes)
}

/// Carries out the plan. Conflicts are skipped unless `force` is set.
pub fn apply(changes: &[Change], state_path: &Path, home: &Path, force: bool) -> Result<()> {
    let mut state = State::load(state_path)?;
    for change in changes {
        match (change.action, &change.contents) {
            (Action::Create | Action::Update, Some(contents)) => {
                write(&change.path, contents, &mut state)?
            }
            (Action::Conflict, Some(contents)) if force => {
                write(&change.path, contents, &mut state)?
            }
            (Action::UpToDate, Some(contents)) => {
                state.files.insert(change.path.clone(), sha256(contents));
            }
            (Action::Remove, _) => {
                fs::remove_file(&change.path)?;
                remove_empty_parents(&change.path, home);
                state.files.remove(&change.path);
            }
            (Action::Release, _) => {
                state.files.remove(&change.path);
            }
            _ => {}
        }
    }
    state.save(state_path)
}

fn write(path: &Path, contents: &[u8], state: &mut State) -> Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    fs::write(path, contents).with_context(|| format!("cannot write {}", path.display()))?;
    state.files.insert(path.to_path_buf(), sha256(contents));
    Ok(())
}

/// Removes directories left empty by a removed file, such as the folder of a
/// skill. Stops at the first directory with entries, and never removes a
/// direct child of the home directory (`~/.claude`, `~/.codex`, ...).
fn remove_empty_parents(path: &Path, home: &Path) {
    let mut dir = path.parent();
    while let Some(current) = dir {
        if current.parent() == Some(home)
            || !current.starts_with(home)
            || fs::remove_dir(current).is_err()
        {
            break;
        }
        dir = current.parent();
    }
}

fn current_hash(path: &Path) -> Result<Option<String>> {
    match fs::read(path) {
        Ok(contents) => Ok(Some(sha256(&contents))),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error).with_context(|| format!("cannot read {}", path.display())),
    }
}

fn sha256(contents: &[u8]) -> String {
    Sha256::digest(contents)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn files_below(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(current) = pending.pop() {
        for entry in fs::read_dir(&current)? {
            let path = entry?.path();
            if path.is_dir() {
                pending.push(path);
            } else {
                files.push(path);
            }
        }
    }
    files.sort();
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn output(path: &Path, text: &str) -> Output {
        Output {
            path: path.to_path_buf(),
            contents: text.as_bytes().to_vec(),
        }
    }

    fn actions(changes: &[Change]) -> Vec<Action> {
        changes.iter().map(|c| c.action).collect()
    }

    struct Fixture {
        home: tempfile::TempDir,
        file: PathBuf,
        state: PathBuf,
    }

    fn fixture() -> Fixture {
        let home = tempfile::tempdir().unwrap();
        Fixture {
            file: home.path().join(".agent/skills/a/SKILL.md"),
            state: home.path().join("state.json"),
            home,
        }
    }

    fn sync(f: &Fixture, outputs: Vec<Output>, force: bool) -> Vec<Action> {
        let changes = plan(outputs, &State::load(&f.state).unwrap()).unwrap();
        apply(&changes, &f.state, f.home.path(), force).unwrap();
        actions(&changes)
    }

    #[test]
    fn creates_then_reports_up_to_date() {
        let f = fixture();
        assert_eq!(
            sync(&f, vec![output(&f.file, "v1")], false),
            [Action::Create]
        );
        assert_eq!(
            sync(&f, vec![output(&f.file, "v1")], false),
            [Action::UpToDate]
        );
        assert_eq!(fs::read_to_string(&f.file).unwrap(), "v1");
    }

    #[test]
    fn updates_an_owned_file() {
        let f = fixture();
        sync(&f, vec![output(&f.file, "v1")], false);
        assert_eq!(
            sync(&f, vec![output(&f.file, "v2")], false),
            [Action::Update]
        );
        assert_eq!(fs::read_to_string(&f.file).unwrap(), "v2");
    }

    #[test]
    fn never_overwrites_a_file_it_did_not_write() {
        let f = fixture();
        fs::create_dir_all(f.file.parent().unwrap()).unwrap();
        fs::write(&f.file, "mine").unwrap();
        assert_eq!(
            sync(&f, vec![output(&f.file, "v1")], false),
            [Action::Conflict]
        );
        assert_eq!(fs::read_to_string(&f.file).unwrap(), "mine");
    }

    #[test]
    fn hand_edits_are_a_conflict_until_forced() {
        let f = fixture();
        sync(&f, vec![output(&f.file, "v1")], false);
        fs::write(&f.file, "edited").unwrap();
        assert_eq!(
            sync(&f, vec![output(&f.file, "v2")], false),
            [Action::Conflict]
        );
        assert_eq!(fs::read_to_string(&f.file).unwrap(), "edited");
        assert_eq!(
            sync(&f, vec![output(&f.file, "v2")], true),
            [Action::Conflict]
        );
        assert_eq!(fs::read_to_string(&f.file).unwrap(), "v2");
        assert_eq!(
            sync(&f, vec![output(&f.file, "v2")], false),
            [Action::UpToDate]
        );
    }

    #[test]
    fn removes_files_that_are_no_longer_generated() {
        let f = fixture();
        sync(&f, vec![output(&f.file, "v1")], false);
        assert_eq!(sync(&f, vec![], false), [Action::Remove]);
        assert!(!f.file.exists());
        assert!(!f.home.path().join(".agent/skills").exists());
        assert!(f.home.path().join(".agent").exists());
    }

    #[test]
    fn releases_edited_files_that_are_no_longer_generated() {
        let f = fixture();
        sync(&f, vec![output(&f.file, "v1")], false);
        fs::write(&f.file, "edited").unwrap();
        assert_eq!(sync(&f, vec![], false), [Action::Release]);
        assert!(f.file.exists());
        assert!(sync(&f, vec![], false).is_empty());
    }
}
