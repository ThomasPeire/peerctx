//! Manage engagement sources in the linked checkout. Applying and sharing are separate.
mod files;
mod impact;

use std::fs;
use std::io::Write;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use clap::Subcommand;
use files::{Change, read};

use crate::config::{Config, Paths};
use crate::content::{Content, Engagement};
use crate::history;
use crate::prompt::{confirm, prompt};
use crate::sensitivity::Sensitivity;
use crate::skill::{self, Target};
pub use impact::Impact;

#[derive(Subcommand)]
pub enum EngagementCommand {
    /// Show disclosure levels, computers, scopes and targeted skills.
    List,
    /// Create an engagement. Omit the arguments for guided setup.
    Add {
        name: Option<String>,
        #[arg(long, value_enum)]
        disclosure: Option<Sensitivity>,
    },
    /// Change the disclosure level or replace the instructions for matching projects.
    Edit {
        name: String,
        #[arg(long, value_enum, conflicts_with = "context")]
        disclosure: Option<Sensitivity>,
        /// Complete replacement text for context.md.
        #[arg(long)]
        context: Option<String>,
    },
    /// Add to a computer, or use --detach to unlink. Defaults to this computer.
    Assign {
        name: String,
        #[arg(long)]
        machine: Option<String>,
        #[arg(long)]
        detach: bool,
    },
    /// Delete an unused engagement and its optional instructions.
    Remove { name: String },
}

fn level(default: Option<&str>) -> Result<Sensitivity> {
    println!(
        "Global context and profile: public only, professional (includes public), or private (all)."
    );
    println!("The strictest engagement on a computer wins. The full Git checkout stays on disk.");
    loop {
        let value = prompt("Disclosure (public, professional, private)", default)?;
        if let Ok(level) = value.parse() {
            return Ok(level);
        }
        println!("Choose public, professional or private.");
    }
}

pub struct New {
    pub name: String,
    disclosure: Sensitivity,
}

impl New {
    pub fn ask(
        content: &Content,
        name: Option<String>,
        disclosure: Option<Sensitivity>,
    ) -> Result<Self> {
        let name = match name {
            Some(n) => n,
            None => prompt("New engagement name", None)?,
        };
        ensure!(
            !name.is_empty()
                && name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_')),
            "invalid engagement name: use letters, digits, '-' and '_'"
        );
        skill::check_path(&name).context("choose a portable engagement name")?;
        ensure!(
            !content
                .engagements
                .keys()
                .any(|e| e.eq_ignore_ascii_case(&name)),
            "engagement `{name}` already exists"
        );
        let disclosure = match disclosure {
            Some(d) => d,
            None => level(None)?,
        };
        Ok(Self { name, disclosure })
    }

    pub fn path(&self) -> String {
        format!("engagements/{}/engagement.toml", self.name)
    }

    pub fn preview(&self) {
        println!(
            "Create {} with disclosure {}.",
            self.path(),
            self.disclosure
        );
    }

    pub fn insert(&self, content: &mut Content) {
        content.engagements.insert(
            self.name.clone(),
            Engagement {
                disclosure: self.disclosure,
                context: None,
            },
        );
    }

    pub fn save(&self, root: &Path) -> Result<()> {
        let parent = root.join("engagements");
        if !parent.try_exists()? {
            fs::create_dir(&parent)?;
        }
        skill::check_dir(&parent)?;
        let dir = parent.join(&self.name);
        fs::create_dir(&dir).with_context(|| format!("cannot create {}", dir.display()))?;
        let result = (|| -> Result<()> {
            let mut file = tempfile::NamedTempFile::new_in(&dir)?;
            writeln!(file, "disclosure = \"{}\"", self.disclosure)?;
            file.persist_noclobber(dir.join("engagement.toml"))?;
            Ok(())
        })();
        if result.is_err() {
            let _ = fs::remove_dir(dir);
        }
        result
    }

    pub fn rollback(&self, root: &Path) -> Result<()> {
        let path = root.join(self.path());
        ensure!(
            fs::read_to_string(&path)? == format!("disclosure = \"{}\"\n", self.disclosure),
            "new engagement changed; kept {}",
            path.display()
        );
        fs::remove_file(&path)?;
        fs::remove_dir(path.parent().unwrap())?;
        Ok(())
    }
}

fn references(content: &Content, name: &str) -> Vec<String> {
    let mut refs = vec![];
    for (machine, m) in &content.machines {
        if m.engagements.iter().any(|e| e == name) {
            refs.push(format!("machine {machine}"));
        }
    }
    for (scope, s) in &content.scopes {
        if content.scope_engagement(s) == name {
            refs.push(format!("scope {scope}"));
        }
    }
    for skill in &content.skills {
        if matches!(&skill.target, Target::Engagement(e) if e == name) {
            refs.push(format!("skill {}", skill.name));
        }
    }
    refs
}

#[derive(PartialEq)]
struct Plan {
    change: Change,
    description: String,
    impacts: Vec<(String, Impact, Impact)>,
}

impl EngagementCommand {
    pub fn run(mut self, paths: &Paths) -> Result<()> {
        let config = Config::load(paths)?;
        let content = Content::load(&config.content)?;
        match &mut self {
            Self::List => {
                if content.engagements.is_empty() {
                    println!("No engagements. Run `peerctx engagement add`.");
                }
                for (name, e) in &content.engagements {
                    let refs = references(&content, name);
                    println!(
                        "{name} ({}): {}",
                        e.disclosure,
                        if refs.is_empty() {
                            "unused".into()
                        } else {
                            refs.join(", ")
                        }
                    );
                }
                return Ok(());
            }
            Self::Add { name, disclosure } => {
                let new = New::ask(&content, name.take(), *disclosure)?;
                new.preview();
                println!("Unassigned. No instruction, profile or skill changes.");
                if confirm("Create this engagement locally?")? {
                    let _lock = history::lock(paths, "sync.lock")?;
                    new.save(&config.content)?;
                    println!(
                        "Saved locally. Run `peerctx engagement assign {}` to use it here.",
                        new.name
                    );
                }
                return Ok(());
            }
            Self::Edit {
                name,
                disclosure,
                context,
            } if disclosure.is_none() && context.is_none() => {
                let current = content
                    .engagements
                    .get(name)
                    .with_context(|| format!("unknown engagement `{name}`"))?;
                *disclosure = Some(level(Some(&current.disclosure.to_string()))?);
            }
            _ => (),
        }
        let plan = self.plan(content, &config, paths)?;
        println!("{}", plan.description);
        if plan.impacts.is_empty() {
            println!("No assigned computers. No instruction, profile or skill changes.");
        }
        for (machine, before, after) in &plan.impacts {
            after.show(machine, machine == &config.machine, Some(before));
        }
        println!(
            "Disclosure filters global context and profile files only. The checkout and its Git history may still contain private files."
        );
        if confirm("Save these changes in the local checkout?")? {
            let _lock = history::lock(paths, "sync.lock")?;
            ensure!(
                self.plan(Content::load(&config.content)?, &config, paths)? == plan,
                "the preview changed; run the command again"
            );
            plan.change.save()?;
            println!(
                "Saved locally. Review `peerctx sync --dry-run` and run `peerctx sync` to apply here. Commit and push to share."
            );
        }
        Ok(())
    }

    fn plan(&self, mut content: Content, config: &Config, paths: &Paths) -> Result<Plan> {
        let name = match self {
            Self::Edit { name, .. } | Self::Assign { name, .. } | Self::Remove { name } => name,
            _ => unreachable!(),
        };
        let current = content
            .engagements
            .get(name)
            .with_context(|| format!("unknown engagement `{name}`"))?;
        let parent = content.root.join("engagements");
        let dir = parent.join(name);
        skill::check_dir(&parent)?;
        skill::check_dir(&dir)?;
        let settings = dir.join("engagement.toml");
        skill::require_regular(&settings, &fs::symlink_metadata(&settings)?)?;
        let machines: Vec<_> = match self {
            Self::Assign { machine, .. } => {
                vec![machine.as_ref().unwrap_or(&config.machine).clone()]
            }
            _ => content
                .machines
                .iter()
                .filter(|(_, m)| m.engagements.contains(name))
                .map(|(n, _)| n.clone())
                .collect(),
        };
        let capture = |c: &Content, m: &str| Impact::capture(c, m, config, paths);
        let before = machines
            .iter()
            .map(|m| capture(&content, m))
            .collect::<Result<Vec<_>>>()?;
        let (change, description) = match self {
            Self::Assign { detach, .. } => {
                let machine = &machines[0];
                let path = content
                    .root
                    .join("machines")
                    .join(format!("{machine}.toml"));
                skill::check_dir(path.parent().unwrap())?;
                skill::require_regular(&path, &fs::symlink_metadata(&path)?)?;
                let list = &mut content
                    .machines
                    .get_mut(machine)
                    .context("unknown machine")?
                    .engagements;
                let old = list.join(", ");
                if *detach {
                    ensure!(list.contains(name), "{name} is not assigned to {machine}");
                    list.retain(|e| e != name);
                    ensure!(
                        !list.is_empty(),
                        "assign another engagement before removing the last one from {machine}"
                    );
                } else {
                    ensure!(
                        !list.contains(name),
                        "{name} is already assigned to {machine}"
                    );
                    list.push(name.clone());
                }
                let change = Change::toml(path, |doc| {
                    let array = doc["engagements"]
                        .as_array_mut()
                        .context("missing engagements array")?;
                    if *detach {
                        array.retain(|entry| entry.as_str() != Some(name));
                    } else {
                        array.push(name.as_str());
                    }
                    Ok(())
                })?;
                (
                    change,
                    format!("{machine} engagements: {old} -> {}", list.join(", ")),
                )
            }
            Self::Edit {
                disclosure: Some(level),
                ..
            } => {
                let old = current.disclosure;
                ensure!(old != *level, "disclosure is already {level}");
                content.engagements.get_mut(name).unwrap().disclosure = *level;
                (
                    Change::toml(settings, |doc| {
                        let old = doc["disclosure"]
                            .as_value_mut()
                            .context("missing disclosure")?;
                        let mut value = toml_edit::Value::from(level.to_string());
                        *value.decor_mut() = old.decor().clone();
                        *old = value;
                        Ok(())
                    })?,
                    format!("{name} disclosure: {old} -> {level}"),
                )
            }
            Self::Edit {
                context: Some(text),
                ..
            } => {
                let text = text.trim();
                ensure!(!text.is_empty(), "provide non-empty instructions");
                let path = dir.join("context.md");
                let original = read(&path)?;
                let description = format!(
                    "Replace engagements/{name}/context.md for matching projects:\n{}",
                    similar::TextDiff::from_lines(
                        original.as_deref().unwrap_or(""),
                        &format!("{text}\n")
                    )
                    .unified_diff()
                );
                content.engagements.get_mut(name).unwrap().context = Some(text.into());
                (
                    Change::Write {
                        path,
                        original,
                        text: format!("{text}\n"),
                    },
                    description,
                )
            }
            Self::Remove { .. } => {
                let refs = references(&content, name);
                ensure!(
                    refs.is_empty(),
                    "cannot remove {name}; still used by {}. Detach machines with `peerctx engagement assign {name} --machine NAME --detach` and move dependent scopes or skills first.",
                    refs.join(", ")
                );
                let files = Change::reviewed_files(&dir)?;
                let mut description = format!(
                    "Delete engagements/{name}/engagement.toml ({}).",
                    current.disclosure
                );
                for (file, text) in &files {
                    if file == Path::new("context.md") {
                        description
                            .push_str(&format!("\nDelete engagements/{name}/context.md:\n{text}"));
                    }
                }
                (Change::Delete { dir, files }, description)
            }
            _ => unreachable!(),
        };
        content.check_references()?;
        let mut impacts = Vec::new();
        for (machine, old) in machines.into_iter().zip(before) {
            let after = capture(&content, &machine)?;
            impacts.push((machine, old, after));
        }
        Ok(Plan {
            change,
            description,
            impacts,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assignment_preserves_notes_and_privacy_preview_detects_stale_input() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path();
        let paths = Paths {
            home: root.into(),
            config_file: root.join("config.toml"),
            state_file: root.join("state.json"),
        };
        let config = Config {
            content: root.into(),
            machine: "desk".into(),
        };
        fs::write(root.join("peerctx.toml"), "schema = 1\n")?;
        fs::create_dir(root.join("machines"))?;
        let machine = root.join("machines/desk.toml");
        fs::write(
            &machine,
            "engagements = [\n  # personal\n  \"self\",\n]\nagents = [\"codex\"]\n",
        )?;
        for (name, disclosure) in [
            ("self", Sensitivity::Private),
            ("company", Sensitivity::Professional),
        ] {
            New {
                name: name.into(),
                disclosure,
            }
            .save(root)?;
        }
        let assign = EngagementCommand::Assign {
            name: "company".into(),
            machine: None,
            detach: false,
        };
        let plan = || assign.plan(Content::load(root)?, &config, &paths);
        let before = plan()?;
        fs::create_dir(root.join("context"))?;
        fs::write(
            root.join("context/about.md"),
            "---\nsensitivity: private\n---\nChanged\n",
        )?;
        let after = plan()?;
        assert!(before != after);
        after.change.save()?;
        assert!(fs::read_to_string(&machine)?.contains("# personal"));
        assert_eq!(
            Content::load(root)?.machine("desk")?.engagements,
            ["self", "company"]
        );
        Ok(())
    }

    #[test]
    fn removal_only_deletes_reviewed_files() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path();
        New {
            name: "old".into(),
            disclosure: Sensitivity::Public,
        }
        .save(root)?;
        let dir = root.join("engagements/old");
        fs::write(dir.join("context.md"), "An old rule.")?;
        let change = Change::Delete {
            files: Change::reviewed_files(&dir)?,
            dir: dir.clone(),
        };
        change.save()?;
        assert!(!dir.exists());
        Ok(())
    }
}
