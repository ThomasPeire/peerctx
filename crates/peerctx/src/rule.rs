//! Append a reviewed rule to its source. Optionally publish approved changes to the content checkout's upstream.
use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use crate::publishing;
use anyhow::{Context, Result, ensure};
use clap::{Subcommand, ValueEnum};
use publishing::{Decision, PublishingMode};

use crate::config::{Config, Paths};
use crate::content::Content;
use crate::git::Repo;
use crate::prompt::prompt;
use crate::scopes::Scopes;
use crate::sensitivity::Sensitivity;
use crate::{history, publication, scope_command};

#[derive(Subcommand)]
pub enum RuleCommand {
    /// Show or change how approved rules are published from this content checkout.
    Publishing {
        #[arg(value_enum)]
        mode: Option<PublishingMode>,
    },
    /// Preview and save one rule for every eligible machine, this machine, or this project.
    Add {
        text: String,
        #[arg(long, value_enum)]
        target: Option<Target>,
        /// Disclosure level for a global rule.
        #[arg(long, value_enum)]
        sensitivity: Option<Sensitivity>,
    },
}

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Target {
    Global,
    Machine,
    Project,
}

struct Destination {
    relative: PathBuf,
    heading: String,
    new_scope: Option<String>,
}

impl Destination {
    fn choose(
        target: Target,
        level: Option<Sensitivity>,
        paths: &Paths,
        content: &Content,
        config: &Config,
    ) -> Result<Self> {
        let machine = content.machine(&config.machine)?;
        match target {
            Target::Global => {
                let level = match level {
                    Some(level) => level,
                    None => prompt(
                        "Global rule sensitivity (public, professional or private)",
                        None,
                    )?
                    .parse()?,
                };
                let relative = format!("context/90-rules-{level}.md");
                if let Some(file) = content.context.iter().find(|f| f.name == relative) {
                    ensure!(
                        file.sensitivity == level,
                        "the existing rule file has a different sensitivity"
                    );
                }
                Ok(Self {
                    relative: relative.into(),
                    heading: format!("---\nsensitivity: {level}\n---\n# Rules\n\n"),
                    new_scope: None,
                })
            }
            Target::Machine => Ok(Self {
                relative: format!("machines/{}.md", config.machine).into(),
                heading: String::new(),
                new_scope: None,
            }),
            Target::Project => {
                let repo = Repo::containing(&std::env::current_dir()?)?
                    .context("run this command inside the project checkout")?;
                let scopes = Scopes::new(content, machine, &paths.home)?;
                let (name, new_scope) = if let Some((name, _)) =
                    scopes.matching_scope(&repo.remotes)
                {
                    (name.to_owned(), None)
                } else {
                    ensure!(
                        !repo.remotes.is_empty(),
                        "the project needs a Git remote to match on other machines"
                    );
                    let suggested = repo
                        .root
                        .file_name()
                        .and_then(|s| s.to_str())
                        .filter(|s| scope_command::valid_name(s));
                    let name = prompt("Name for the new project scope", suggested)?;
                    ensure!(
                        scope_command::valid_name(&name),
                        "use lowercase letters, digits and dashes for the scope name"
                    );
                    ensure!(
                        !content.root.join("scopes").join(&name).try_exists()?,
                        "scope {name} already exists"
                    );
                    let engagement = if machine.engagements.len() > 1
                        && scopes.folder_of(&repo.root).is_none()
                    {
                        println!("Available engagements: {}", machine.engagements.join(", "));
                        let choice = prompt("Project engagement", None)?;
                        ensure!(
                            machine.engagements.contains(&choice),
                            "choose an engagement on this machine"
                        );
                        Some(choice)
                    } else {
                        None
                    };
                    let definition =
                        scope_command::repo_definition(content, config, paths, engagement, None)?;
                    (name, Some(definition))
                };
                Ok(Self {
                    relative: PathBuf::from("scopes").join(name).join("context.md"),
                    heading: String::new(),
                    new_scope,
                })
            }
        }
    }
}

impl RuleCommand {
    pub fn run(self, paths: &Paths) -> Result<()> {
        let config = Config::load(paths)?;
        let (text, target, sensitivity) = match self {
            Self::Add {
                text,
                target,
                sensitivity,
            } => (text, target, sensitivity),
            Self::Publishing { mode } => {
                PublishingMode::configure(&config.content, mode, "rule")?;
                return Ok(());
            }
        };
        let text = text.trim();
        ensure!(
            !text.is_empty() && !text.chars().any(char::is_control),
            "provide one nonempty line of rule text"
        );
        let content = Content::load(&config.content)?;
        let target = match target {
            Some(target) => target,
            None => Target::from_str(&prompt("Apply to global, machine or project", None)?, true)
                .map_err(anyhow::Error::msg)?,
        };
        ensure!(
            target == Target::Global || sensitivity.is_none(),
            "--sensitivity applies to global rules"
        );
        let dest = Destination::choose(target, sensitivity, paths, &content, &config)?;
        let path = config.content.join(&dest.relative);
        let before = read_source(&path, &config.content)?;
        let original = before.as_deref().unwrap_or("");
        let bullet = format!("- {text}");
        if original.lines().any(|line| line == bullet) {
            println!("Rule already present in {}.", dest.relative.display());
            return Ok(());
        }
        let eol = if original.contains("\r\n") {
            "\r\n"
        } else {
            "\n"
        };
        let mut addition = if before.is_none() {
            dest.heading
        } else {
            String::new()
        };
        if !original.is_empty() && !original.ends_with('\n') {
            addition.push_str(eol);
        }
        addition.push_str(&bullet);
        addition.push_str(eol);

        println!("Destination: {}", path.display());
        if let Some(definition) = &dest.new_scope {
            preview(&dest.relative.with_file_name("scope.toml"), definition);
        }
        preview(&dest.relative, &addition);
        let mut upstream = match publishing::review(&config.content, "rule")? {
            Decision::Cancel => return Ok(()),
            Decision::Publish(dest) => Some(dest),
            Decision::Local => None,
        };
        let mut source_paths = vec![dest.relative.clone()];
        if dest.new_scope.is_some() {
            source_paths.push(dest.relative.with_file_name("scope.toml"));
        }
        let names: Vec<_> = source_paths
            .iter()
            .map(|p| p.to_string_lossy().replace(std::path::MAIN_SEPARATOR, "/"))
            .collect();
        let files: Vec<_> = names.iter().map(String::as_str).collect();

        let _lock = history::lock(paths, "sync.lock")?;
        let current = Config::load(paths)?;
        ensure!(
            current.content == config.content && current.machine == config.machine,
            "the machine link changed; review the rule again"
        );
        ensure!(
            read_source(&path, &config.content)? == before,
            "the source changed; review the rule again"
        );
        if upstream.is_some() && !publication::paths_clean(&config.content, &files)? {
            println!(
                "Destination already has local changes. Saving locally; review its full diff before publishing."
            );
            upstream = None;
        }
        if let Some(definition) = &dest.new_scope {
            let dir = path.parent().unwrap();
            ensure!(
                !dir.try_exists()?,
                "project scope was created during review; retry"
            );
            fs::create_dir_all(dir.parent().unwrap())?;
            // Both the scope and the first rule become visible together.
            let stage = tempfile::tempdir_in(&config.content)?;
            fs::write(stage.path().join("scope.toml"), definition)?;
            fs::write(stage.path().join("context.md"), &addition)?;
            fs::rename(stage.path(), dir)?;
        } else {
            save(&path, before.as_deref(), &addition)?;
        }
        if let Some(upstream) = upstream {
            let message = format!("Add rule to {}", files[0]);
            let revision = publication::commit(&config.content, &message, &files)?;
            let mut changes = vec![(files[0], before.as_deref(), format!("{original}{addition}"))];
            if let Some(definition) = dest.new_scope {
                changes.push((files[1], None, definition));
            }
            publication::verify_rule(&config.content, &revision, &changes).with_context(|| {
                format!("Commit {revision} kept locally. Inspect its diff before publishing.")
            })?;
            publication::publish(&config.content, &upstream, &revision)?;
        }
        println!(
            "Saved {}. Run `peerctx sync{}` to apply.",
            dest.relative.display(),
            if target == Target::Project {
                " --here"
            } else {
                ""
            }
        );
        Ok(())
    }
}

fn preview(relative: &Path, addition: &str) {
    println!("+++ {}", relative.display());
    for line in addition.lines() {
        println!("+{line}");
    }
}

fn save(path: &Path, before: Option<&str>, addition: &str) -> Result<()> {
    let dir = path.parent().unwrap();
    fs::create_dir_all(dir)?;
    let mut file = tempfile::NamedTempFile::new_in(dir)?;
    if let Some(text) = before {
        file.write_all(text.as_bytes())?;
    }
    file.write_all(addition.as_bytes())?;
    if before.is_some() {
        file.as_file()
            .set_permissions(fs::metadata(path)?.permissions())?;
        file.persist(path)?;
    } else {
        file.persist_noclobber(path)?;
    }
    Ok(())
}

fn read_source(path: &Path, root: &Path) -> Result<Option<String>> {
    let parent = path.parent().context("missing source directory")?;
    let existing = parent
        .ancestors()
        .find(|p| p.exists())
        .context("cannot locate source directory")?;
    ensure!(
        existing.canonicalize()?.starts_with(root),
        "source directory is outside the content checkout"
    );
    match fs::symlink_metadata(path) {
        Ok(meta) => {
            ensure!(meta.is_file(), "{} is not a regular file", path.display());
            Ok(Some(fs::read_to_string(path)?))
        }
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}
