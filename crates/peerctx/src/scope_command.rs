//! `peerctx scope`: create, list and export scopes in the content repo.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail, ensure};
use clap::Subcommand;

use crate::config::{Config, Paths};
use crate::content::{Content, ScopeKind};
use crate::git::Repo;
use crate::report;
use crate::scopes::{self, Scopes};

#[derive(Subcommand)]
pub enum ScopeCommand {
    /// Create a scope for a folder of repos, or for the repo in the current directory.
    New {
        /// Lowercase letters, digits and dashes.
        name: String,
        /// The folder on this machine; also maps it in machines/<name>.toml.
        #[arg(long, conflicts_with = "repo")]
        folder: Option<PathBuf>,
        /// The repo in the current directory, matched on its remote.
        #[arg(long, required_unless_present = "folder")]
        repo: bool,
        /// Defaults to the only engagement of this machine.
        #[arg(long, conflicts_with = "parent")]
        engagement: Option<String>,
        /// The folder scope a repo belongs to; defaults to the mapped folder it lies in.
        #[arg(long, requires = "repo")]
        parent: Option<String>,
    },
    /// Show every scope and where it applies on this machine.
    List,
    /// Print a proposal for a committed AGENTS.md, from a scope's context.
    Export { name: String },
}

pub fn run(paths: &Paths, command: ScopeCommand) -> Result<()> {
    let config = Config::load(paths)?;
    let content = Content::load(&config.content)?;
    match command {
        ScopeCommand::New {
            name,
            folder,
            engagement,
            parent,
            ..
        } => {
            let scope = match folder {
                Some(folder) => new_folder(&content, &config, paths, &folder, engagement)?,
                None => NewScope {
                    toml: repo_definition(&content, &config, paths, engagement, parent)?,
                    folder: None,
                },
            };
            create(&content, &config, &name, scope)
        }
        ScopeCommand::List => {
            list(&content, &config, paths);
            Ok(())
        }
        ScopeCommand::Export { name } => {
            print!("{}", export(&content, &name)?);
            Ok(())
        }
    }
}

/// What `scope new` writes: the `scope.toml` and, for a folder, its path on
/// this machine.
struct NewScope {
    toml: String,
    folder: Option<String>,
}

fn new_folder(
    content: &Content,
    config: &Config,
    paths: &Paths,
    folder: &Path,
    engagement: Option<String>,
) -> Result<NewScope> {
    let folder = folder
        .canonicalize()
        .with_context(|| format!("cannot find {}", folder.display()))?;
    let engagement = engagement_of(content, config, engagement)?;
    Ok(NewScope {
        toml: format!("kind = \"folder\"\nengagement = \"{engagement}\"\n"),
        folder: Some(home_relative(&folder, &paths.home)),
    })
}

pub fn repo_definition(
    content: &Content,
    config: &Config,
    paths: &Paths,
    engagement: Option<String>,
    parent: Option<String>,
) -> Result<String> {
    let dir = std::env::current_dir()?;
    let repo = Repo::containing(&dir)?.context("the current directory is not in a git repo")?;
    let remote = repo
        .remotes
        .first()
        .context("the repo has no remote to match on")?;
    let scopes = Scopes::new(content, content.machine(&config.machine)?, &paths.home)?;
    if let Some((existing, _)) = scopes.matching_scope(&repo.remotes) {
        bail!("scope `{existing}` already matches this repo");
    }

    let pattern = remote_pattern(remote);
    // An explicit engagement wins over the folder the repo lies in.
    let parent = parent.or_else(|| scopes.folder_of(&repo.root).map(str::to_string));
    let owner = match (parent, engagement) {
        (Some(parent), None) => format!("parent = {}", toml_edit::value(parent)),
        (_, engagement) => format!(
            "engagement = {}",
            toml_edit::value(engagement_of(content, config, engagement)?)
        ),
    };
    Ok(format!(
        "kind = \"repo\"\n{owner}\nremotes = [{}]\n",
        toml_edit::value(pattern)
    ))
}

/// Writes the scope, then loads the content repo to check it; undoes the
/// change when the result is invalid.
fn create(content: &Content, config: &Config, name: &str, scope: NewScope) -> Result<()> {
    ensure!(
        valid_name(name),
        "`{name}` is not a valid scope name: use lowercase letters, digits and dashes"
    );
    let dir = content.root.join("scopes").join(name);
    ensure!(!dir.exists(), "scopes/{name} already exists");

    let machine_file = content
        .root
        .join("machines")
        .join(format!("{}.toml", config.machine));
    let machine_before = fs::read_to_string(&machine_file)
        .with_context(|| format!("cannot read {}", machine_file.display()))?;

    fs::create_dir_all(&dir)?;
    fs::write(dir.join("scope.toml"), &scope.toml)?;
    if let Some(folder) = &scope.folder {
        fs::write(&machine_file, map_folder(&machine_before, name, folder)?)?;
    }

    if let Err(error) = Content::load(&content.root) {
        fs::remove_dir_all(&dir)?;
        fs::write(&machine_file, &machine_before)?;
        return Err(error.context("the new scope is invalid; nothing was changed"));
    }

    println!("Created scopes/{name}/scope.toml:\n\n{}", scope.toml);
    if let Some(folder) = &scope.folder {
        println!(
            "Mapped `{name}` to {folder} in machines/{}.toml.\n",
            config.machine
        );
    }
    println!(
        "Next: write scopes/{name}/context.md, or ask your agent to run the `peerctx-scope` skill. Then `peerctx sync`, and commit the content repo."
    );
    Ok(())
}

/// Adds `name = "path"` to the `[folders]` table, keeping the rest of the
/// file as it is.
fn map_folder(machine_toml: &str, name: &str, folder: &str) -> Result<String> {
    let mut document: toml_edit::DocumentMut = machine_toml.parse()?;
    let folders = document
        .entry("folders")
        .or_insert_with(|| toml_edit::Item::Table(toml_edit::Table::new()))
        .as_table_mut()
        .context("`folders` in the machine file is not a table")?;
    folders.insert(name, toml_edit::value(folder));
    Ok(document.to_string())
}

fn engagement_of(content: &Content, config: &Config, engagement: Option<String>) -> Result<String> {
    let machine = content.machine(&config.machine)?;
    match engagement {
        Some(engagement) => Ok(engagement),
        None => match machine.engagements.as_slice() {
            [only] => Ok(only.clone()),
            all => bail!(
                "machine `{}` has several engagements ({}); pick one with --engagement",
                config.machine,
                all.join(", ")
            ),
        },
    }
}

/// `*/peerhub.git` for any URL ending in `/peerhub.git` (or `:peerhub.git`):
/// the same pattern matches over SSH and HTTPS, on every machine.
fn remote_pattern(remote: &str) -> String {
    let start = remote.rfind(['/', ':']).unwrap_or(0);
    format!("*{}", &remote[start..])
}

pub fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('-')
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

fn home_relative(path: &Path, home: &Path) -> String {
    let home = home.canonicalize().unwrap_or_else(|_| home.to_path_buf());
    match path.strip_prefix(&home) {
        Ok(relative) => format!("~/{}", relative.to_string_lossy().replace('\\', "/")),
        Err(_) => path.display().to_string(),
    }
}

fn list(content: &Content, config: &Config, paths: &Paths) {
    if content.scopes.is_empty() {
        println!("No scopes yet. Create one with `peerctx scope new`.");
        return;
    }
    let machine = &content.machines[&config.machine];
    for (name, scope) in &content.scopes {
        let engagement = content.scope_engagement(scope);
        let applies = if machine.engagements.iter().any(|e| e == engagement) {
            match scope.kind {
                ScopeKind::Folder => match machine.folders.get(name) {
                    Some(path) => scopes::expand(path, &paths.home)
                        .map(|path| report::tilde(&path, &paths.home))
                        .unwrap_or_else(|_| path.clone()),
                    None => "not mapped on this machine".to_string(),
                },
                ScopeKind::Repo => scope.remotes.join(", "),
            }
        } else {
            format!("not on this machine (engagement {engagement})")
        };
        let kind = match scope.kind {
            ScopeKind::Folder => "folder",
            ScopeKind::Repo => "repo",
        };
        let context = if scope.context.is_some() {
            ""
        } else {
            "  (no context.md)"
        };
        println!("{name:<20} {kind:<7} {engagement:<12} {applies}{context}");
    }
}

/// The scope's own context, and for a repo its folder's, as a starting point
/// for the team's AGENTS.md. Engagement context stays out: that is personal.
fn export(content: &Content, name: &str) -> Result<String> {
    let scope = content
        .scopes
        .get(name)
        .with_context(|| format!("no scope `{name}`"))?;
    let mut sections = vec![(name, scope)];
    if let Some(parent) = &scope.parent {
        sections.push((parent, &content.scopes[parent]));
    }
    let mut text = format!(
        "<!-- Proposal by peerctx from scopes/{name}. Keep only what the whole team follows, then commit it as AGENTS.md yourself. -->\n"
    );
    let mut empty = true;
    for (name, scope) in sections {
        if let Some(body) = &scope.context {
            text.push_str(&format!("\n<!-- scopes/{name}/context.md -->\n\n{body}\n"));
            empty = false;
        }
    }
    ensure!(!empty, "scope `{name}` has no context.md to export");
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patterns_match_over_ssh_and_https() {
        assert_eq!(
            remote_pattern("git@github.com:me/peerhub.git"),
            "*/peerhub.git"
        );
        assert_eq!(
            remote_pattern("https://forgejo.local/me/peerhub.git"),
            "*/peerhub.git"
        );
        assert_eq!(remote_pattern("git@host:peerhub.git"), "*:peerhub.git");
    }

    #[test]
    fn names_are_lowercase_with_dashes() {
        assert!(valid_name("shop-orders2"));
        assert!(!valid_name("Shop"));
        assert!(!valid_name("-shop"));
        assert!(!valid_name("shop/orders"));
        assert!(!valid_name(""));
    }

    #[test]
    fn mapping_a_folder_keeps_the_rest_of_the_file() {
        let before = "# my laptop\nengagements = [\"self\"]\nagents = [\"claude\"]\n";
        let after = map_folder(before, "shop", "~/repos/shop").unwrap();
        assert!(after.starts_with("# my laptop\n"));
        assert!(after.contains("[folders]\nshop = \"~/repos/shop\""));

        let again = map_folder(&after, "web", "~/repos/web").unwrap();
        assert!(again.contains("shop = \"~/repos/shop\"\nweb = \"~/repos/web\""));
    }
}
