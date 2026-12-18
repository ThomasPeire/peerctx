//! Reviewed, vendored skills. Older clients ignore skill-packages entirely.
mod source;
pub use source::{check_dir, check_path, require_regular};

use std::collections::BTreeSet;
use std::fs;
use std::io::Write;
use std::path::Path;

use anyhow::{Context, Result, bail, ensure};
use clap::Subcommand;
use serde::{Deserialize, Serialize};
use similar::TextDiff;

use crate::config::{Config, Paths};
use crate::content::{Content, Skill, SkillFile};
use crate::prompt::prompt;
use crate::scopes::{Scopes, Site};
use crate::{frontmatter, history, scope_command, sync};
use source::{Files, Github};

const PACKAGES: &str = "skill-packages";
const MANIFEST: &str = "package.toml";

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Target {
    Global,
    Machine(String),
    Engagement(String),
    Stack(String),
    Scope(String),
}

impl std::fmt::Display for Target {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Global => write!(f, "global"),
            Self::Machine(n) => write!(f, "machine:{n}"),
            Self::Engagement(n) => write!(f, "engagement:{n}"),
            Self::Stack(n) => write!(f, "stack:{n}"),
            Self::Scope(n) => write!(f, "scope:{n}"),
        }
    }
}

impl Target {
    pub fn on_machine(&self, machine: &str) -> bool {
        matches!(self, Self::Global) || matches!(self, Self::Machine(name) if name == machine)
    }

    pub fn at(&self, site: &Site) -> bool {
        self.matches(site.engagement, site.scope, site.folder, &site.stacks)
    }

    pub fn matches(
        &self,
        engagement: &str,
        scope: Option<&str>,
        folder: Option<&str>,
        stacks: &[&str],
    ) -> bool {
        match self {
            Self::Global | Self::Machine(_) => false,
            Self::Engagement(name) => name == engagement,
            Self::Stack(name) => stacks.contains(&name.as_str()),
            Self::Scope(name) => scope == Some(name) || folder == Some(name),
        }
    }

    fn validate(&self, content: &Content) -> Result<()> {
        let known = match self {
            Self::Global => true,
            Self::Machine(n) => content.machines.contains_key(n),
            Self::Engagement(n) => content.engagements.contains_key(n),
            Self::Stack(n) => content.stacks.contains_key(n),
            Self::Scope(n) => content.scopes.contains_key(n),
        };
        ensure!(
            known,
            "unknown skill target {self:?}; select an existing name"
        );
        Ok(())
    }

    fn choose(
        input: Option<String>,
        content: &Content,
        config: &Config,
        paths: &Paths,
    ) -> Result<Self> {
        let value = match input {
            Some(input) => input,
            None => {
                let mut options = vec!["global".to_owned(), "machine".into(), "project".into()];
                for (kind, names) in [
                    ("machine", content.machines.keys().collect::<Vec<_>>()),
                    ("engagement", content.engagements.keys().collect()),
                    ("stack", content.stacks.keys().collect()),
                    ("scope", content.scopes.keys().collect()),
                ] {
                    options.extend(names.into_iter().map(|n| format!("{kind}:{n}")));
                }
                println!("Available targets: {}", options.join(", "));
                prompt("Skill target", None)?
            }
        };
        let target = match value.as_str() {
            "global" => Self::Global,
            "machine" => Self::Machine(config.machine.clone()),
            "project" => {
                let repo = crate::git::Repo::containing(&std::env::current_dir()?)?
                    .context("run inside the project checkout or pass --target scope:NAME")?;
                let scopes = Scopes::new(content, content.machine(&config.machine)?, &paths.home)?;
                let (name, _) = scopes.matching_scope(&repo.remotes).context("no registered repo scope matches here; register it with peerctx scope new --help")?;
                Self::Scope(name.to_owned())
            }
            _ => match value.split_once(':') {
                Some(("machine", n)) => Self::Machine(n.into()),
                Some(("engagement", n)) => Self::Engagement(n.into()),
                Some(("stack", n)) => Self::Stack(n.into()),
                Some(("scope", n)) => Self::Scope(n.into()),
                _ => bail!(
                    "expected global, machine, project, machine:NAME, engagement:NAME, stack:NAME or scope:NAME"
                ),
            },
        };
        target.validate(content)?;
        Ok(target)
    }
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Package {
    target: Target,
    github: Option<Github>,
}

impl Package {
    fn read(dir: &Path) -> Result<Self> {
        source::check_dir(dir)?;
        let manifest = dir.join(MANIFEST);
        ensure!(
            source::regular_metadata(&manifest)?.is_file(),
            "expected a regular package manifest"
        );
        let p: Self = toml::from_str(&fs::read_to_string(&manifest)?)
            .with_context(|| format!("invalid {}", manifest.display()))?;
        if let Some(g) = &p.github {
            g.validate()?;
            ensure!(
                [40, 64].contains(&g.revision.len())
                    && g.revision.bytes().all(|b| b.is_ascii_hexdigit()),
                "invalid pinned revision"
            );
        }
        Ok(p)
    }

    fn snapshot(&self) -> &str {
        self.github
            .as_ref()
            .map_or("files", |g| g.revision.as_str())
    }
}

fn skill_name(files: &Files) -> Result<&str> {
    let text = std::str::from_utf8(
        files
            .get("SKILL.md")
            .context("the selected directory needs SKILL.md at its root")?,
    )?;
    let name = frontmatter::split(text)
        .frontmatter
        .and_then(|fm| frontmatter::field(fm, "name"))
        .context("SKILL.md needs a frontmatter name")?;
    ensure!(
        scope_command::valid_name(name),
        "use lowercase letters, digits and dashes for the skill name"
    );
    source::check_path(name)?;
    Ok(name)
}

pub fn load_packages(content: &mut Content) -> Result<()> {
    let root = content.root.join(PACKAGES);
    if !root.try_exists()? {
        return Ok(());
    }
    source::check_dir(&root)?;
    let mut dirs = fs::read_dir(root)?
        .map(|e| e.map(|e| e.path()))
        .collect::<std::io::Result<Vec<_>>>()?;
    dirs.sort();
    for dir in dirs {
        let package = Package::read(&dir)?;
        package.target.validate(content)?;
        let files = source::local(&dir.join(package.snapshot()), false)?;
        let name = skill_name(&files)?.to_owned();
        ensure!(
            dir.file_name().and_then(|n| n.to_str()) == Some(&name),
            "skill name does not match {}",
            dir.display()
        );
        check_available(content, &name)?;
        content.skills.push(Skill {
            source: package.github.as_ref().map_or_else(
                || format!("{PACKAGES}/{name}/files"),
                |g| format!("{} {}", g.url, g.path).trim_end().to_owned(),
            ),
            pin: package.github.as_ref().map(|g| g.revision.clone()),
            target: package.target,
            name,
            files: files
                .into_iter()
                .map(|(path, contents)| SkillFile {
                    path: path.into(),
                    contents,
                })
                .collect(),
        });
    }
    Ok(())
}

fn check_available(content: &Content, name: &str) -> Result<()> {
    ensure!(
        !content
            .skills
            .iter()
            .chain(crate::builtin::skills().iter())
            .any(|s| s.name.eq_ignore_ascii_case(name)),
        "skill {name} already exists; choose a different name or use skill update for a GitHub import"
    );
    Ok(())
}

#[derive(Subcommand)]
pub enum SkillCommand {
    /// Review and import a local skill folder or an HTTPS GitHub repository.
    Add {
        source: Option<String>,
        /// global, machine, project, machine:NAME, engagement:NAME, stack:NAME or scope:NAME.
        #[arg(long)]
        target: Option<String>,
        /// Skill directory inside the GitHub repository.
        #[arg(long)]
        path: Option<String>,
        /// Git branch, tag or commit (defaults to the upstream HEAD).
        #[arg(long = "ref")]
        reference: Option<String>,
    },
    /// Show managed skills and their installed state for this directory or machine.
    List {
        #[arg(long)]
        here: bool,
    },
    /// Set how approved skill changes are published from this checkout.
    Publishing {
        #[arg(value_enum)]
        mode: Option<crate::publishing::PublishingMode>,
    },
    /// Compare a GitHub import with upstream and review its changes.
    Update {
        name: String,
        /// Review a different branch, tag or commit.
        #[arg(long = "ref")]
        reference: Option<String>,
    },
}

impl SkillCommand {
    pub fn run(self, paths: &Paths) -> Result<()> {
        let config = Config::load(paths)?;
        let content = Content::load(&config.content)?;
        let root = config.content.join(PACKAGES);
        let (package, files, previous) = match self {
            Self::List { here } => return crate::changes::list(paths, &config, &content, here),
            Self::Publishing { mode } => {
                return crate::publishing::PublishingMode::configure(
                    &config.content,
                    mode,
                    "skill",
                );
            }
            Self::Add {
                source,
                target,
                path,
                reference,
            } => {
                let input = match source {
                    Some(s) => s,
                    None => prompt("Local skill folder or GitHub repository URL", None)?,
                };
                let input = input.trim_matches('"');
                let target = Target::choose(target, &content, &config, paths)?;
                if input.starts_with("https://") {
                    let mut github = Github {
                        url: input.trim_end_matches('/').into(),
                        path: path.unwrap_or_default(),
                        reference: reference.unwrap_or_else(|| "HEAD".into()),
                        revision: String::new(),
                    };
                    let files = github.fetch()?;
                    (
                        Package {
                            target,
                            github: Some(github),
                        },
                        files,
                        None,
                    )
                } else {
                    ensure!(
                        path.is_none() && reference.is_none(),
                        "--path and --ref apply to GitHub sources"
                    );
                    (
                        Package {
                            target,
                            github: None,
                        },
                        source::local(Path::new(input), true)?,
                        None,
                    )
                }
            }
            Self::Update { name, reference } => {
                ensure!(scope_command::valid_name(&name), "invalid skill name");
                let dir = root.join(&name);
                let before = Package::read(&dir)
                    .with_context(|| format!("cannot open imported skill {name}"))?;
                let mut github = before
                    .github
                    .clone()
                    .context("local skills can be edited directly in the content checkout")?;
                if let Some(r) = reference {
                    github.reference = r;
                }
                let previous = source::local(&dir.join(before.snapshot()), false)?;
                let files = github.fetch()?;
                ensure!(
                    skill_name(&files)? == name,
                    "upstream changed the skill name; import it separately"
                );
                let package = Package {
                    target: before.target.clone(),
                    github: Some(github),
                };
                ensure!(
                    package.snapshot() != before.snapshot() || files == previous,
                    "the saved snapshot differs from its pinned Git revision; preserve your local edits and restore the snapshot before updating"
                );
                if package == before && files == previous {
                    println!("{name} is already at {}.", package.snapshot());
                    return Ok(());
                }
                (package, files, Some((before, previous)))
            }
        };
        let name = skill_name(&files)?;
        if previous.is_none() {
            check_available(&content, name)?;
        }
        let dir = root.join(name);
        println!(
            "Content checkout: {}\nTarget: {}",
            dir.display(),
            package.target
        );
        if let Some(g) = &package.github {
            println!(
                "Source: {} {} ({})\nPinned commit: {}",
                g.url, g.path, g.reference, g.revision
            );
        }
        if let Some((old, _)) = &previous {
            println!("Previous commit: {}", old.snapshot());
        }
        let extra_site = preview_destinations(&package.target, name, &content, &config, paths)?;
        let empty = Files::new();
        preview_files(previous.as_ref().map_or(&empty, |(_, files)| files), &files);
        println!("Approval runs a full local sync after saving.");
        let upstream = match crate::publishing::review(&config.content, "skill")? {
            crate::publishing::Decision::Cancel => return Ok(()),
            crate::publishing::Decision::Local => None,
            crate::publishing::Decision::Publish(dest) => Some(dest),
        };
        let _lock = history::lock(paths, "sync.lock")?;
        let current = Config::load(paths)?;
        ensure!(
            current.content == config.content && current.machine == config.machine,
            "the machine link changed; review again"
        );
        let relative = format!("{PACKAGES}/{name}");
        let paths_to_commit = [relative.as_str()];
        let parent = if upstream.is_some() {
            ensure!(
                crate::publication::paths_clean(&config.content, &paths_to_commit)?,
                "the package has local changes; review them or select local publishing first"
            );
            Some(crate::publication::git(
                &config.content,
                &["rev-parse", "HEAD"],
            )?)
        } else {
            None
        };
        if let Some((before, old_files)) = previous {
            ensure!(
                Package::read(&dir)? == before
                    && source::local(&dir.join(before.snapshot()), false)? == old_files,
                "the skill changed during review; retry"
            );
            update_snapshot(&dir, &package, &files, &before)?;
        } else {
            let current = Content::load(&config.content)?;
            package.target.validate(&current)?;
            check_available(&current, name)?;
            fs::create_dir_all(&root)?;
            source::check_dir(&root)?;
            let stage = tempfile::tempdir_in(&config.content)?;
            write_files(&stage.path().join(package.snapshot()), &files)?;
            fs::write(stage.path().join(MANIFEST), toml::to_string(&package)?)?;
            ensure!(!dir.try_exists()?, "package already exists");
            fs::rename(stage.path(), &dir)?;
        }
        let revision = if let Some(parent) = parent {
            let revision = crate::publication::commit(
                &config.content,
                &format!("Werk skill {name} bij"),
                &paths_to_commit,
            )?;
            ensure!(
                crate::publication::git(&config.content, &["rev-parse", &format!("{revision}^")])?
                    == parent,
                "the branch moved during commit; inspect local commit {revision} before pushing"
            );
            verify_package(&config.content, &relative, &revision, &package, &files).with_context(
                || format!("Commit {revision} kept locally. Inspect its diff before publishing."),
            )?;
            Some(revision)
        } else {
            None
        };
        let mut history = history::History::load(paths, &config)?;
        crate::full_apply(paths, &config, &mut history, false, extra_site.as_deref()).context(
            "Skill saved locally. Resolve the sync error and retry peerctx sync before publishing.",
        )?;
        if let (Some(dest), Some(revision)) = (upstream, revision) {
            crate::publication::publish(&config.content, &dest, &revision)?;
        } else {
            println!("Saved locally. Commit and push {relative} in the content repo to share it.");
        }
        Ok(())
    }
}

fn verify_package(
    dir: &Path,
    relative: &str,
    revision: &str,
    package: &Package,
    files: &Files,
) -> Result<()> {
    use crate::publication::{blob_id, git};
    let prefix = format!("{relative}/");
    let changed = git(
        dir,
        &[
            "diff",
            "--no-renames",
            "--name-only",
            "-z",
            &format!("{revision}^"),
            revision,
        ],
    )?;
    ensure!(
        changed
            .split_terminator('\0')
            .all(|path| path.starts_with(&prefix)),
        "commit includes changes outside the skill"
    );
    let mut expected = std::collections::BTreeMap::new();
    for (name, bytes) in files {
        let path = format!("{relative}/{}/{name}", package.snapshot());
        expected.insert(path.clone(), blob_id(dir, &path, bytes)?);
    }
    let path = format!("{relative}/{MANIFEST}");
    expected.insert(
        path.clone(),
        blob_id(dir, &path, toml::to_string(package)?.as_bytes())?,
    );
    let entries = git(dir, &["ls-tree", "-r", "-z", revision, "--", relative])?;
    for entry in entries.split_terminator('\0') {
        let (meta, path) = entry.split_once('\t').context("invalid git tree")?;
        let hash = meta
            .strip_prefix("100644 blob ")
            .context("unexpected file mode in committed skill")?;
        ensure!(
            expected.remove(path).as_deref() == Some(hash),
            "committed skill differs from review at {path}"
        );
    }
    ensure!(expected.is_empty(), "commit omitted reviewed skill files");
    Ok(())
}

fn preview_destinations(
    target: &Target,
    name: &str,
    content: &Content,
    config: &Config,
    paths: &Paths,
) -> Result<Option<std::path::PathBuf>> {
    let mut extra_site = None;
    let machine = content.machine(&config.machine)?;
    let mut dirs = BTreeSet::new();
    if target.on_machine(&config.machine) {
        dirs.extend(machine.agents.iter().map(|a| a.skills_dir(&paths.home)));
    } else {
        let scopes = Scopes::new(content, machine, &paths.home)?;
        if let Some(site) = scopes.here(&std::env::current_dir()?)?
            && target.at(&site)
        {
            dirs.extend(site.skill_dirs(&machine.agents));
            extra_site = Some(site.path);
        }
        for site in scopes.all(&sync::owned_files(&paths.state_file)?)? {
            if target.at(&site) {
                dirs.extend(site.skill_dirs(&machine.agents));
            }
        }
    }
    println!("Destinations on {}:", config.machine);
    if dirs.is_empty() {
        println!("  No matching destination discovered on this machine.");
    }
    for dir in dirs {
        println!("  {}", dir.join(name).display());
    }
    Ok(extra_site)
}

fn write_files(dir: &Path, files: &Files) -> Result<()> {
    for (name, bytes) in files {
        let path = dir.join(name);
        fs::create_dir_all(path.parent().unwrap())?;
        fs::write(path, bytes)?;
    }
    Ok(())
}

fn update_snapshot(dir: &Path, package: &Package, files: &Files, before: &Package) -> Result<()> {
    // Publish the manifest only after the complete new revision is on disk.
    let next = dir.join(package.snapshot());
    if next.try_exists()? {
        ensure!(
            source::local(&next, false)? == *files,
            "snapshot {} has local edits; preserve them before retrying",
            next.display()
        );
    } else {
        let stage = tempfile::tempdir_in(dir)?;
        write_files(stage.path(), files)?;
        fs::rename(stage.path(), &next)?;
    }
    let mut manifest = tempfile::NamedTempFile::new_in(dir)?;
    manifest.write_all(toml::to_string(package)?.as_bytes())?;
    manifest.persist(dir.join(MANIFEST))?;
    if before.snapshot() != package.snapshot() {
        fs::remove_dir_all(dir.join(before.snapshot()))?;
    }
    Ok(())
}

fn preview_files(before: &Files, after: &Files) {
    for name in before.keys().chain(after.keys()).collect::<BTreeSet<_>>() {
        let old = before.get(name);
        let new = after.get(name);
        if old == new {
            continue;
        }
        let action = match (old, new) {
            (None, _) => "add",
            (_, None) => "remove",
            _ => "change",
        };
        println!("  {action} {name:?}");
        let (a, b) = (
            old.map(Vec::as_slice).unwrap_or_default(),
            new.map(Vec::as_slice).unwrap_or_default(),
        );
        if let (Ok(a), Ok(b)) = (std::str::from_utf8(a), std::str::from_utf8(b))
            && !a.contains('\0')
            && !b.contains('\0')
        {
            let diff = TextDiff::from_lines(a, b).unified_diff().to_string();
            for c in diff.chars() {
                if c.is_control() && c != '\n' && c != '\t' {
                    print!("{}", c.escape_default());
                } else {
                    print!("{c}");
                }
            }
        } else {
            println!("    binary: {} to {} bytes", a.len(), b.len());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stored_snapshots_switch_as_a_unit_and_accept_binary_assets() {
        let temp = tempfile::tempdir().unwrap();
        let package = |byte: char| Package {
            target: Target::Scope("orders".into()),
            github: Some(Github {
                url: "https://github.com/example/repo".into(),
                path: "skills/orders".into(),
                reference: "main".into(),
                revision: byte.to_string().repeat(40),
            }),
        };
        let before = package('a');
        let after = package('b');
        let files = Files::from([
            (
                "SKILL.md".into(),
                b"---\r\nname: orders\r\n---\r\n".to_vec(),
            ),
            ("assets/icon.png".into(), vec![0, 255]),
        ]);
        let dir = temp.path();
        write_files(&dir.join(before.snapshot()), &files).unwrap();
        fs::write(dir.join(MANIFEST), toml::to_string(&before).unwrap()).unwrap();
        update_snapshot(dir, &after, &files, &before).unwrap();
        assert_eq!(Package::read(dir).unwrap(), after);
        let installed = source::local(&dir.join(after.snapshot()), false).unwrap();
        assert_eq!(skill_name(&installed).unwrap(), "orders");
        assert_eq!(installed, files);
        assert!(!dir.join(before.snapshot()).exists());
    }

    #[test]
    fn import_paths_are_portable_on_every_receiver() {
        for name in [
            "..",
            "assets/../other",
            "x:y",
            "NUL.txt",
            ".GIT/config",
            "C:\\work",
            "dir/",
            "/outside",
        ] {
            assert!(source::check_path(name).is_err(), "{name}");
        }
        assert!(source::check_path("assets/input data.txt").is_ok());
    }
}
