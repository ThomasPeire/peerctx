//! Worktree-local interview questions. The numeric IDs used by the CLI stay
//! local. A separate immutable key identifies a question across checkouts.
mod branch;

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use clap::Subcommand;
use serde::{Deserialize, Serialize};

use crate::{bank, checkout, date, git, history, publication, skill, sync};

const LEGACY: &str = "interview/gaps.toml";

#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Legacy {
    #[serde(default)]
    last_id: u32,
    #[serde(default, rename = "gap")]
    items: Vec<Gap>,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Gaps {
    last_id: u32,
    open: BTreeMap<String, Gap>,
    // Retain only the keys so an offline machine cannot reopen a closed gap.
    closed: BTreeSet<String>,
    sharing: Option<branch::Sharing>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Gap {
    pub id: u32,
    #[serde(flatten)]
    pub details: Question,
}

#[derive(Debug, Clone, Serialize, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Question {
    pub domain: String,
    pub question: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    pub date: String,
}

#[derive(Subcommand)]
pub enum GapCommand {
    /// Record something you had to guess about the person; prints its local id.
    Add {
        domain: String,
        #[arg(long)]
        question: String,
        /// What you were doing and what you guessed.
        #[arg(long)]
        why: Option<String>,
    },
    /// Show the open gaps.
    List {
        #[arg(long)]
        json: bool,
    },
    /// Remove gaps once the interview answered them.
    Close {
        #[arg(required = true)]
        ids: Vec<u32>,
    },
    /// Share questions and closures through the separate peerctx-gaps branch.
    #[command(subcommand)]
    Sync(GapSync),
}

#[derive(Subcommand)]
pub enum GapSync {
    /// Allow autosync to send all existing and future gaps to the upstream remote.
    Enable,
    /// Keep gaps local and stop exchanging them with other checkouts.
    Disable,
    /// Show the last exchange and pending local changes, without connecting.
    Status,
    /// Exchange gaps now, including any saved while offline.
    Run,
}

impl Gaps {
    pub fn load(root: &Path) -> Result<Self> {
        Ok(Store::open(root, false)?.data)
    }

    fn next_id(&mut self) -> Result<u32> {
        self.last_id = self.last_id.checked_add(1).context("gap IDs exhausted")?;
        Ok(self.last_id)
    }

    fn add(&mut self, details: Question) -> Result<u32> {
        let mut bytes = [0; 32];
        getrandom::fill(&mut bytes)?;
        let key = sync::sha256(&bytes);
        let id = self.next_id()?;
        self.open.insert(key, Gap { id, details });
        self.changed();
        Ok(id)
    }

    fn close(&mut self, ids: &[u32]) -> Result<()> {
        for id in ids {
            ensure!(self.open.values().any(|g| g.id == *id), "no open gap {id}");
        }
        self.open.retain(|key, gap| {
            if ids.contains(&gap.id) {
                self.closed.insert(key.clone());
                return false;
            }
            true
        });
        self.changed();
        Ok(())
    }

    fn changed(&mut self) {
        if let Some(sharing) = &mut self.sharing {
            sharing.pending = true;
        }
    }

    fn import(&mut self, legacy: Legacy) -> Result<()> {
        let already_assigned = self.last_id;
        self.last_id = self.last_id.max(legacy.last_id);
        for mut gap in legacy.items {
            // Identical historical files in two clones must import only once.
            let key = sync::sha256(&serde_json::to_vec(&gap)?);
            if self.closed.contains(&key) || self.open.contains_key(&key) {
                continue;
            }
            if gap.id <= already_assigned || self.open.values().any(|g| g.id == gap.id) {
                gap.id = self.next_id()?;
            }
            self.last_id = self.last_id.max(gap.id);
            self.open.insert(key, gap);
            self.changed();
        }
        Ok(())
    }

    fn sorted(&self) -> Vec<&Gap> {
        let mut items: Vec<_> = self.open.values().collect();
        items.sort_by_key(|g| g.id);
        items
    }

    pub fn in_domain<'a>(&'a self, domain: &'a str) -> impl Iterator<Item = &'a Gap> {
        let mut items: Vec<_> = self
            .open
            .values()
            .filter(|g| g.details.domain == domain)
            .collect();
        items.sort_by_key(|g| g.id);
        items.into_iter()
    }
}

/// Keep questions and opt-in outside the working tree, including for linked
/// worktrees. A plain content folder continues to use the original TOML file.
struct Store<'a> {
    root: &'a Path,
    path: Option<PathBuf>,
    data: Gaps,
    _lock: Option<File>,
}

impl<'a> Store<'a> {
    fn open(root: &'a Path, write: bool) -> Result<Self> {
        let mut store = Store {
            root,
            path: None,
            data: Gaps::default(),
            _lock: None,
        };
        if git::is_checkout(root) {
            let dir = PathBuf::from(publication::git(
                root,
                &["rev-parse", "--absolute-git-dir"],
            )?);
            if write {
                let lock = File::options()
                    .create(true)
                    .truncate(false)
                    .write(true)
                    .open(dir.join("peerctx-gaps.lock"))?;
                lock.lock()?;
                store._lock = Some(lock);
            }
            let path = dir.join("peerctx-gaps.json");
            if let Some(text) = checkout::read(&path)? {
                store.data = serde_json::from_str(&text)
                    .with_context(|| format!("invalid {}", path.display()))?;
            }
            store.path = Some(path);
        }
        store.import_legacy(write)?;
        Ok(store)
    }

    fn import_legacy(&mut self, write: bool) -> Result<()> {
        let root = self.root;
        let dir = root.join("interview");
        match fs::symlink_metadata(&dir) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(e.into()),
            Ok(meta) => skill::require_regular(&dir, &meta)?,
        }
        let legacy = root.join(LEGACY);
        let Some(text) = checkout::read(&legacy)? else {
            return Ok(());
        };
        self.data.import(
            toml::from_str(&text).with_context(|| format!("invalid {}", legacy.display()))?,
        )?;
        if write && let Some(path) = &self.path {
            self.save()?;
            // Only archive an untracked file. Leave tracked and staged work
            // exactly as it is. Importing it again is idempotent.
            let status = publication::git(
                root,
                &[
                    "status",
                    "--porcelain",
                    "--untracked-files=all",
                    "--ignored",
                    "--",
                    LEGACY,
                ],
            )?;
            if status == format!("?? {LEGACY}") || status == format!("!! {LEGACY}") {
                let backup = tempfile::Builder::new()
                    .prefix("peerctx-gaps-legacy-")
                    .suffix(".toml")
                    .tempfile_in(path.parent().unwrap())?;
                let (_, backup) = backup.keep()?;
                fs::rename(&legacy, &backup)?;
                ensure!(
                    checkout::read(&backup)?.as_ref() == Some(&text),
                    "gap file changed during migration; review {}",
                    backup.display()
                );
                eprintln!(
                    "Migrated local gaps. Original saved at {}",
                    backup.display()
                );
            }
        }
        Ok(())
    }

    fn save(&self) -> Result<()> {
        if let Some(path) = &self.path {
            return history::save_json(path, &self.data);
        }
        let legacy = Legacy {
            last_id: self.data.last_id,
            items: self.data.sorted().into_iter().cloned().collect(),
        };
        let dir = self.root.join("interview");
        fs::create_dir_all(&dir)?;
        skill::check_dir(&dir)?;
        fs::write(self.root.join(LEGACY), toml::to_string(&legacy)?)?;
        Ok(())
    }
}

pub fn status(root: &Path) -> Result<()> {
    let gaps = Gaps::load(root)?;
    branch::status(&gaps);
    Ok(())
}

pub fn autosync(root: &Path) -> Result<()> {
    if !git::is_checkout(root) {
        return Ok(());
    }
    let mut store = Store::open(root, true)?;
    if store.data.sharing.is_some() {
        branch::exchange(&mut store)?;
    }
    Ok(())
}

pub fn run(root: &Path, command: GapCommand) -> Result<()> {
    match command {
        GapCommand::Add {
            domain,
            question,
            why,
        } => {
            bank::domain(&domain)?;
            let mut store = Store::open(root, true)?;
            let id = store.data.add(Question {
                domain,
                question,
                why,
                date: date::today(),
            })?;
            store.save()?;
            println!("{id}");
        }
        GapCommand::List { json } => {
            let gaps = Gaps::load(root)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&gaps.sorted())?);
            } else if gaps.open.is_empty() {
                println!("No open gaps.");
            } else {
                for gap in gaps.sorted() {
                    let q = &gap.details;
                    println!("#{} {} {}  {}", gap.id, q.date, q.domain, q.question);
                    if let Some(why) = &q.why {
                        println!("   {why}");
                    }
                }
            }
        }
        GapCommand::Close { ids } => {
            let mut store = Store::open(root, true)?;
            store.data.close(&ids)?;
            store.save()?;
        }
        GapCommand::Sync(action) => {
            if matches!(action, GapSync::Status) {
                return status(root);
            }
            ensure!(
                git::is_checkout(root),
                "gap sync requires a Git content checkout"
            );
            let mut store = Store::open(root, true)?;
            match action {
                GapSync::Enable => branch::enable(&mut store)?,
                GapSync::Disable => {
                    store.data.sharing = None;
                    store.save()?;
                    branch::status(&store.data);
                }
                GapSync::Run => branch::exchange(&mut store)?,
                GapSync::Status => unreachable!(),
            }
        }
    }
    Ok(())
}
