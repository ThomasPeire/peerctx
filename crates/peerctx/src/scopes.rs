//! Resolves the scopes of one machine: which folders and repos get context,
//! and the files peerctx writes there.
//!
//! A folder scope is written into the folder itself (`AGENTS.md`, plus a
//! `CLAUDE.md` that imports it). A repo gets the layers through side doors
//! that each agent reads and that stay out of `git status`, because Codex and
//! Antigravity do not look above the repo root.

use std::path::{Path, PathBuf};

use anyhow::{Result, ensure};

use crate::agent::Agent;
use crate::content::{Content, Machine, Scope, ScopeKind};
use crate::git::{self, Repo};
use crate::sync::Output;

/// Side doors, relative to the repo root.
pub const CLAUDE_RULE: &str = ".claude/rules/peerctx.md";
pub const CODEX_OVERRIDE: &str = "AGENTS.override.md";
pub const ANTIGRAVITY_RULE: &str = ".agents/rules/peerctx.md";
const SIDE_DOORS: [&str; 3] = [CLAUDE_RULE, CODEX_OVERRIDE, ANTIGRAVITY_RULE];

/// How deep below a root peerctx looks for repos.
const SEARCH_DEPTH: usize = 3;

/// One part of the context at a site, such as a scope's `context.md`.
pub struct Layer<'a> {
    /// The file in the content repo, such as `scopes/shop/context.md`.
    pub source: String,
    pub body: &'a str,
}

pub enum Place {
    Folder,
    Repo(Repo),
}

/// A folder or repo with the scope layers that apply there.
pub struct Site<'a> {
    pub path: PathBuf,
    pub place: Place,
    /// The repo scope that matched a remote.
    pub scope: Option<&'a str>,
    /// The folder scope: the scope's parent, or the mapped folder the repo is in.
    pub folder: Option<&'a str>,
    /// Layers Claude Code already reads from the `CLAUDE.md` of the folder
    /// the repo lies in, by source.
    pub covered: Vec<String>,
    pub engagement: &'a str,
    /// Stacks of the repo scope and the folder scope.
    pub stacks: Vec<&'a str>,
    /// Stack files written into a folder (such as `.editorconfig`), with
    /// their source in the content repo.
    pub files: Vec<(&'a str, PathBuf)>,
    /// Most specific first.
    pub skills: Vec<&'a crate::content::Skill>,
    pub layers: Vec<Layer<'a>>,
}

pub struct Scopes<'a> {
    content: &'a Content,
    machine: &'a Machine,
    /// Mapped folders that exist on this machine, with their canonical path.
    folders: Vec<(&'a str, PathBuf)>,
    /// Mapped folders whose path does not exist.
    pub missing_folders: Vec<(&'a str, PathBuf)>,
    roots: Vec<PathBuf>,
}

impl<'a> Scopes<'a> {
    pub fn new(content: &'a Content, machine: &'a Machine, home: &Path) -> Result<Self> {
        let mut folders = Vec::new();
        let mut missing_folders = Vec::new();
        for (name, path) in &machine.folders {
            let path = expand(path, home)?;
            match path.canonicalize() {
                Ok(path) => folders.push((name.as_str(), path)),
                Err(_) => missing_folders.push((name.as_str(), path)),
            }
        }
        let roots = machine
            .repo_roots
            .iter()
            .map(|root| expand(root, home))
            .collect::<Result<_>>()?;
        Ok(Self {
            content,
            machine,
            folders,
            missing_folders,
            roots,
        })
    }

    /// Every site on this machine: the mapped folders, the repos below them
    /// and below the repo roots, and the repos peerctx wrote to before (such as
    /// worktrees elsewhere, set up through `sync --here`).
    pub fn all(&self, owned: &[PathBuf]) -> Result<Vec<Site<'a>>> {
        let mut sites: Vec<Site> = self
            .folders
            .iter()
            .map(|(name, path)| self.folder_site(name, path))
            .collect();

        let mut checkouts = Vec::new();
        for root in self.roots.iter().chain(self.folders.iter().map(|(_, p)| p)) {
            find_checkouts(root, SEARCH_DEPTH, &mut checkouts);
        }
        checkouts.extend(known_repos(owned));
        checkouts.sort();
        checkouts.dedup();

        let mut seen = Vec::new();
        for dir in checkouts {
            let Some(repo) = Repo::containing(&dir)? else {
                continue;
            };
            if seen.contains(&repo.root) {
                continue;
            }
            seen.push(repo.root.clone());
            sites.extend(self.repo_site(repo));
        }
        Ok(sites)
    }

    /// The site for a directory: its repo, or else the mapped folder it is in.
    pub fn here(&self, dir: &Path) -> Result<Option<Site<'a>>> {
        if let Some(repo) = Repo::containing(dir)? {
            return Ok(self.repo_site(repo));
        }
        let dir = dir.canonicalize()?;
        Ok(self
            .containing_folder(&dir)
            .map(|(name, path)| self.folder_site(name, path)))
    }

    fn folder_site(&self, name: &'a str, path: &Path) -> Site<'a> {
        let scope = &self.content.scopes[name];
        let stacks = stacks([Some(scope)]);
        let files = stacks
            .iter()
            .flat_map(|stack| {
                let dir = self.content.root.join("stacks").join(stack);
                self.content.stacks[*stack]
                    .files
                    .iter()
                    .map(move |file| (file.as_str(), dir.join(file)))
            })
            .collect();
        let mut site = Site {
            skills: Vec::new(),
            path: path.to_path_buf(),
            place: Place::Folder,
            scope: None,
            folder: Some(name),
            covered: Vec::new(),
            engagement: self.content.scope_engagement(scope),
            stacks,
            files,
            layers: self.folder_layers(name),
        };
        site.select_skills(self.content);
        site
    }

    /// The layers written into a folder: its scope, its stacks and its engagement.
    fn folder_layers(&self, name: &str) -> Vec<Layer<'a>> {
        let scope = &self.content.scopes[name];
        let mut layers = Vec::new();
        self.push_scope(&mut layers, name, scope);
        self.push_stacks(&mut layers, &stacks([Some(scope)]));
        self.push_engagement(&mut layers, self.content.scope_engagement(scope));
        layers
    }

    /// None when no scope on this machine applies to the repo.
    fn repo_site(&self, repo: Repo) -> Option<Site<'a>> {
        let scope = self.matching_scope(&repo.remotes);
        let containing = self.containing_folder(&repo.root).map(|(name, _)| name);
        let folder = scope
            .and_then(|(_, scope)| scope.parent.as_deref())
            .or(containing);
        let engagement = match (scope, folder) {
            (Some((_, scope)), _) => self.content.scope_engagement(scope),
            (None, Some(folder)) => self.content.scope_engagement(&self.content.scopes[folder]),
            (None, None) => return None,
        };

        let stacks = stacks([
            scope.map(|(_, scope)| scope),
            folder.map(|folder| &self.content.scopes[folder]),
        ]);
        let mut layers = Vec::new();
        if let Some((name, scope)) = scope {
            self.push_scope(&mut layers, name, scope);
        }
        if let Some(folder) = folder {
            self.push_scope(&mut layers, folder, &self.content.scopes[folder]);
        }
        self.push_stacks(&mut layers, &stacks);
        self.push_engagement(&mut layers, engagement);
        let covered = containing
            .map(|name| {
                self.folder_layers(name)
                    .into_iter()
                    .map(|layer| layer.source)
                    .collect()
            })
            .unwrap_or_default();
        let mut site = Site {
            skills: Vec::new(),
            path: repo.root.clone(),
            place: Place::Repo(repo),
            scope: scope.map(|(name, _)| name),
            covered,
            stacks,
            files: Vec::new(),
            folder,
            engagement,
            layers,
        };
        site.select_skills(self.content);
        Some(site)
    }

    /// The first repo scope of an engagement on this machine with a pattern
    /// that matches one of the remotes.
    pub fn matching_scope(&self, remotes: &[String]) -> Option<(&'a str, &'a Scope)> {
        self.content
            .scopes
            .iter()
            .filter(|(_, scope)| scope.kind == ScopeKind::Repo)
            .filter(|(_, scope)| self.is_active(scope))
            .find(|(_, scope)| {
                scope
                    .remotes
                    .iter()
                    .any(|pattern| remotes.iter().any(|remote| matches_glob(pattern, remote)))
            })
            .map(|(name, scope)| (name.as_str(), scope))
    }

    fn is_active(&self, scope: &Scope) -> bool {
        let engagement = self.content.scope_engagement(scope);
        self.machine.engagements.iter().any(|e| e == engagement)
    }

    /// The mapped folder scope that contains `path`, if any.
    pub fn folder_of(&self, path: &Path) -> Option<&'a str> {
        let path = path.canonicalize().ok()?;
        self.containing_folder(&path).map(|(name, _)| name)
    }

    /// The deepest mapped folder that contains `path`.
    fn containing_folder(&self, path: &Path) -> Option<(&'a str, &Path)> {
        self.folders
            .iter()
            .filter(|(_, folder)| path.starts_with(folder))
            .max_by_key(|(_, folder)| folder.components().count())
            .map(|(name, folder)| (*name, folder.as_path()))
    }

    fn push_scope(&self, layers: &mut Vec<Layer<'a>>, name: &str, scope: &'a Scope) {
        if let Some(body) = &scope.context {
            layers.push(Layer {
                source: format!("scopes/{name}/context.md"),
                body,
            });
        }
    }

    fn push_stacks(&self, layers: &mut Vec<Layer<'a>>, stacks: &[&str]) {
        for stack in stacks {
            if let Some(body) = &self.content.stacks[*stack].principles {
                layers.push(Layer {
                    source: format!("stacks/{stack}/principles.md"),
                    body,
                });
            }
        }
    }

    fn push_engagement(&self, layers: &mut Vec<Layer<'a>>, engagement: &str) {
        if let Some(body) = &self.content.engagements[engagement].context {
            layers.push(Layer {
                source: format!("engagements/{engagement}/context.md"),
                body,
            });
        }
    }
}

impl<'a> Site<'a> {
    fn select_skills(&mut self, content: &'a Content) {
        self.skills = content
            .skills
            .iter()
            .filter(|s| s.target.at(self))
            .collect();
    }

    pub fn skill_dirs(&self, agents: &[Agent]) -> Vec<PathBuf> {
        let mut dirs: Vec<_> = agents
            .iter()
            .map(|a| self.path.join(a.workspace_skills()))
            .collect();
        dirs.sort();
        dirs.dedup();
        dirs
    }

    pub fn kind(&self) -> &'static str {
        match self.place {
            Place::Folder => "folder",
            Place::Repo(_) => "repo",
        }
    }

    /// The files for the agents on this machine, plus a folder's stack files.
    /// No agent files when no layer has text.
    pub fn outputs(&self, agents: &[Agent], home: &Path) -> Result<Vec<Output>> {
        let mut outputs: Vec<Output> = self
            .files
            .iter()
            .filter_map(|(name, source)| {
                let contents = std::fs::read(source).ok()?;
                Some(Output {
                    path: self.path.join(name),
                    contents,
                })
            })
            .collect();
        if agents.is_empty() {
            return Ok(outputs);
        }
        if !self.skills.is_empty() {
            ensure!(
                self.path.canonicalize()? != home.canonicalize()?,
                "a scoped skill cannot be installed at the home directory"
            );
            for dir in self.skill_dirs(agents) {
                for skill in &self.skills {
                    let mut files = skill.outputs(&dir);
                    if let Place::Repo(repo) = &self.place {
                        let target = dir.join(&skill.name);
                        ensure!(
                            !repo.tracks(target.strip_prefix(&self.path)?)?,
                            "the project already tracks files in {}; use a different skill name",
                            target.display()
                        );
                        ignore_generated_files(&mut files, &target)?;
                    }
                    outputs.extend(files);
                }
            }
        }
        if self.layers.is_empty() {
            return Ok(outputs);
        }
        let all: Vec<&Layer> = self.layers.iter().collect();
        match &self.place {
            Place::Folder => {
                outputs.push(self.output("AGENTS.md", document(&all, None)));
                if agents.contains(&Agent::Claude) {
                    outputs.push(self.output("CLAUDE.md", format!("{GENERATED}\n\n@AGENTS.md\n")));
                }
            }
            Place::Repo(_) => {
                for &agent in agents {
                    match agent {
                        Agent::Claude => {
                            // Claude Code reads the folder's CLAUDE.md as well:
                            // leave out what it already gets from there.
                            let own: Vec<&Layer> = all
                                .iter()
                                .copied()
                                .filter(|layer| !self.covered.contains(&layer.source))
                                .collect();
                            if !own.is_empty() {
                                outputs.push(self.output(CLAUDE_RULE, document(&own, None)));
                            }
                        }
                        Agent::Codex => {
                            let team = std::fs::read_to_string(self.path.join("AGENTS.md")).ok();
                            outputs
                                .push(self.output(CODEX_OVERRIDE, document(&all, team.as_deref())));
                        }
                        Agent::Antigravity => {
                            let rule =
                                format!("---\ntrigger: always_on\n---\n\n{}", document(&all, None));
                            outputs.push(self.output(ANTIGRAVITY_RULE, rule));
                        }
                    }
                }
            }
        }
        Ok(outputs)
    }

    /// Every file peerctx may write here, for any agent: the files a sync of
    /// only this site may create, update or remove.
    pub fn candidates(&self) -> Vec<PathBuf> {
        let names: &[&str] = match self.place {
            Place::Folder => &["AGENTS.md", "CLAUDE.md"],
            Place::Repo(_) => &SIDE_DOORS,
        };
        names
            .iter()
            .copied()
            .chain(self.files.iter().map(|(name, _)| *name))
            .map(|name| self.path.join(name))
            .collect()
    }

    /// Keeps the side doors out of `git status`, and installs the hook that
    /// gives a new worktree its side doors.
    pub fn install(&self) -> Result<()> {
        match &self.place {
            Place::Folder => Ok(()),
            Place::Repo(repo) => {
                let patterns = SIDE_DOORS.map(|door| format!("/{door}"));
                repo.exclude(&patterns.each_ref().map(String::as_str))?;
                if hook(repo)? == Hook::Missing {
                    write_hook(repo)?;
                }
                Ok(())
            }
        }
    }

    fn output(&self, name: &str, text: String) -> Output {
        Output {
            path: self.path.join(name),
            contents: text.into_bytes(),
        }
    }
}

/// Keep personal skill files out of the team repo. Tracking this ignore file
/// alongside the skill also removes it when the scope no longer applies.
fn ignore_generated_files(files: &mut Vec<Output>, target: &Path) -> Result<()> {
    let mut patterns = String::from("\n# Files installed by peerctx\n/.gitignore\n");
    for file in files.iter() {
        let relative = file
            .path
            .strip_prefix(target)?
            .to_string_lossy()
            .replace('\\', "/");
        patterns.push('/');
        for c in relative.chars() {
            if "[]*? ".contains(c) {
                patterns.push('\\');
            }
            patterns.push(c);
        }
        patterns.push('\n');
    }
    let ignore = target.join(".gitignore");
    if let Some(existing) = files.iter_mut().find(|f| f.path == ignore) {
        existing.contents.extend_from_slice(patterns.as_bytes());
    } else {
        files.push(Output {
            path: ignore,
            contents: patterns.into_bytes(),
        });
    }
    Ok(())
}

/// The `post-checkout` hook of a repo, as far as peerctx is concerned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hook {
    /// Written by peerctx and current.
    Installed,
    /// No hook, or an older one from peerctx: `sync` writes it.
    Missing,
    /// The repo has its own hook; peerctx leaves it alone.
    Own,
    /// `core.hooksPath` points elsewhere (husky and the like); peerctx leaves it alone.
    Elsewhere,
}

const HOOK_MARKER: &str = "# Written by peerctx";

/// Runs `sync --here` after a branch checkout, which includes `git worktree
/// add`. Never fails the checkout.
const HOOK: &str = "#!/bin/sh
# Written by peerctx: gives a new checkout or worktree its context files.
# peerctx never overwrites a post-checkout hook it did not write.
[ \"$3\" = 1 ] || exit 0
command -v peerctx >/dev/null 2>&1 || exit 0
peerctx sync --here >/dev/null 2>&1 || true
";

fn hook_path(repo: &Repo) -> PathBuf {
    repo.common_dir.join("hooks/post-checkout")
}

pub fn hook(repo: &Repo) -> Result<Hook> {
    if repo.config("core.hooksPath")?.is_some() {
        return Ok(Hook::Elsewhere);
    }
    Ok(match std::fs::read_to_string(hook_path(repo)) {
        Ok(text) if text == HOOK => Hook::Installed,
        Ok(text) if text.contains(HOOK_MARKER) => Hook::Missing,
        Ok(_) => Hook::Own,
        Err(_) => Hook::Missing,
    })
}

fn write_hook(repo: &Repo) -> Result<()> {
    let path = hook_path(repo);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(&path, HOOK)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755))?;
    }
    Ok(())
}

const GENERATED: &str =
    "<!-- Generated by peerctx. Do not edit: change the content repo and run `peerctx sync`. -->";

fn document(layers: &[&Layer], team: Option<&str>) -> String {
    let mut text = format!(
        "{GENERATED}\n\nContext layers from peerctx, most specific first. When they disagree, the more specific one wins. The repo's own committed AGENTS.md or CLAUDE.md wins over all of them: in a shared repo the team decides.\n"
    );
    if let Some(team) = team.map(str::trim).filter(|t| !t.is_empty()) {
        text.push_str("\n<!-- AGENTS.md of this repo: the team's rules, they win -->\n\n");
        text.push_str(team);
        text.push('\n');
    }
    for layer in layers {
        text.push_str(&format!("\n<!-- {} -->\n\n{}\n", layer.source, layer.body));
    }
    text
}

fn stacks<const N: usize>(scopes: [Option<&Scope>; N]) -> Vec<&str> {
    let mut stacks: Vec<&str> = scopes
        .into_iter()
        .flatten()
        .flat_map(|scope| scope.stacks.iter().map(String::as_str))
        .collect();
    stacks.sort_unstable();
    stacks.dedup();
    stacks
}

pub fn workspace_skill_root(path: &Path) -> Option<&Path> {
    path.ancestors()
        .filter(|p| Agent::ALL.iter().any(|a| p.ends_with(a.workspace_skills())))
        .last()?
        .parent()?
        .parent()
}

/// Repos peerctx wrote a side door into, from the files it owns.
fn known_repos(owned: &[PathBuf]) -> Vec<PathBuf> {
    owned
        .iter()
        .filter_map(|path| {
            SIDE_DOORS
                .iter()
                .find_map(|door| {
                    let depth = Path::new(door).components().count();
                    path.ends_with(door)
                        .then(|| path.ancestors().nth(depth).map(Path::to_path_buf))
                        .flatten()
                })
                .or_else(|| workspace_skill_root(path).map(Path::to_path_buf))
        })
        .filter(|root| git::is_checkout(root))
        .collect()
}

/// Checkouts at or below `dir`, not descending into a checkout or a hidden
/// directory.
fn find_checkouts(dir: &Path, depth: usize, found: &mut Vec<PathBuf>) {
    if git::is_checkout(dir) {
        found.push(dir.to_path_buf());
        return;
    }
    if depth == 0 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut dirs: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|path| path.is_dir())
        .filter(|path| {
            !path
                .file_name()
                .is_some_and(|name| name.to_string_lossy().starts_with('.'))
        })
        .collect();
    dirs.sort();
    for child in dirs {
        find_checkouts(&child, depth - 1, found);
    }
}

/// `~/x` is relative to the home directory; other paths must be absolute.
pub fn expand(path: &str, home: &Path) -> Result<PathBuf> {
    let expanded = match path.strip_prefix("~") {
        Some("") => home.to_path_buf(),
        Some(rest) if rest.starts_with('/') => home.join(&rest[1..]),
        _ => PathBuf::from(path),
    };
    ensure!(
        expanded.is_absolute(),
        "path `{path}` must be absolute or start with `~/`"
    );
    Ok(expanded)
}

/// Glob match on a whole string: `*` is any run of characters (`/` included),
/// `?` is one character.
fn matches_glob(pattern: &str, text: &str) -> bool {
    let pattern: Vec<char> = pattern.chars().collect();
    let text: Vec<char> = text.chars().collect();
    let (mut p, mut t) = (0, 0);
    let mut star: Option<(usize, usize)> = None;
    while t < text.len() {
        if p < pattern.len() && (pattern[p] == '?' || pattern[p] == text[t]) {
            p += 1;
            t += 1;
        } else if p < pattern.len() && pattern[p] == '*' {
            star = Some((p, t));
            p += 1;
        } else if let Some((star_p, star_t)) = star {
            p = star_p + 1;
            t = star_t + 1;
            star = Some((star_p, star_t + 1));
        } else {
            return false;
        }
    }
    pattern[p..].iter().all(|&c| c == '*')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn globs_match_remote_urls() {
        let ssh = "git@github.com:me/peerhub.git";
        let https = "https://forgejo.local/me/shop-orders";
        assert!(matches_glob("*/peerhub.git", ssh));
        assert!(matches_glob("*/shop-orders*", https));
        assert!(matches_glob("git@github.com:me/*", ssh));
        assert!(matches_glob("*peer?ub*", ssh));
        assert!(!matches_glob("*/peerhub", ssh));
        assert!(!matches_glob("*/shop-orders*", ssh));
    }

    #[test]
    fn expands_the_home_directory() {
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path();
        assert_eq!(expand("~", home).unwrap(), home);
        assert_eq!(
            expand("~/repos/shop", home).unwrap(),
            home.join("repos/shop")
        );
        assert!(expand("repos/shop", home).is_err());
        assert!(expand("~other/shop", home).is_err());
    }

    #[test]
    fn finds_repos_from_their_side_doors() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("peerhub");
        std::fs::create_dir_all(repo.join(".git")).unwrap();
        let owned = [
            repo.join(CLAUDE_RULE),
            repo.join(CODEX_OVERRIDE),
            dir.path().join("gone").join(CODEX_OVERRIDE),
            dir.path().join(".claude/CLAUDE.md"),
        ];
        assert_eq!(known_repos(&owned), [repo.clone(), repo]);
    }

    #[test]
    fn the_document_puts_the_team_first_and_names_every_source() {
        let layer = Layer {
            source: "scopes/shop/context.md".into(),
            body: "# Shop",
        };
        let text = document(&[&layer], Some("# Team rules\n"));
        let team = text.find("# Team rules").unwrap();
        let shop = text.find("# Shop").unwrap();
        assert!(text.starts_with(GENERATED));
        assert!(team < shop);
        assert!(text.contains("<!-- scopes/shop/context.md -->"));
    }
}
