//! The content repo: the private repo that fills in peerctx for one person.
//!
//! ```text
//! peerctx.toml                     schema = 1
//! context/<nn>-<topic>.md          always-loaded context, frontmatter `sensitivity`
//! profile/<domain>.md              full profile, read by agents on demand
//! engagements/<name>/engagement.toml
//! engagements/<name>/context.md    optional context for every scope of it
//! scopes/<name>/scope.toml         a folder or repo with its own context
//! scopes/<name>/context.md         optional context for that scope
//! stacks/<name>/stack.toml         a language or toolset, with files for folders
//! stacks/<name>/principles.md      optional principles, in every scope using it
//! stacks/<name>/choices.toml       picks from the style bank (`peerctx stack choose`)
//! machines/<name>.toml             engagements, agents and folders of a machine
//! machines/<name>.md               optional notes for that machine only
//! skills/<name>/SKILL.md           skills installed for every agent
//! ```

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};

use crate::agent::Agent;
use crate::answers::Answers;
use crate::frontmatter;
use crate::sensitivity::Sensitivity;

pub const SCHEMA: u32 = 1;

pub struct Content {
    pub root: PathBuf,
    pub context: Vec<ContextFile>,
    pub profile: Vec<ContextFile>,
    pub engagements: BTreeMap<String, Engagement>,
    pub scopes: BTreeMap<String, Scope>,
    pub stacks: BTreeMap<String, Stack>,
    pub machines: BTreeMap<String, Machine>,
    pub skills: Vec<Skill>,
    /// Language the interview is held in, such as `nl`; none means the
    /// language the person writes in.
    pub language: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    schema: u32,
    #[serde(default)]
    language: Option<String>,
}

/// A Markdown file of the context or the profile.
pub struct ContextFile {
    /// Path relative to the content root, with `/` separators.
    pub name: String,
    pub sensitivity: Sensitivity,
    pub description: Option<String>,
    /// The interview answers the text is distilled from.
    pub sources: Vec<Source>,
    pub body: String,
}

/// A reference to one interview answer, written `<domain>#<id>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    pub domain: String,
    pub id: u32,
}

impl std::str::FromStr for Source {
    type Err = anyhow::Error;

    fn from_str(value: &str) -> Result<Self> {
        let (domain, id) = value
            .split_once('#')
            .with_context(|| format!("source `{value}` is not `<domain>#<id>`"))?;
        Ok(Self {
            domain: domain.trim().to_string(),
            id: id
                .trim()
                .parse()
                .with_context(|| format!("source `{value}` has no numeric id"))?,
        })
    }
}

impl std::fmt::Display for Source {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}#{}", self.domain, self.id)
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Engagement {
    /// The most sensitive context this engagement may see.
    pub disclosure: Sensitivity,
    /// `context.md`: written into every scope of the engagement.
    #[serde(skip)]
    pub context: Option<String>,
}

/// A place with its own context: a folder with repos, or one repo.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scope {
    pub kind: ScopeKind,
    /// Required for a folder; a repo either names one or inherits it from
    /// its parent.
    #[serde(default)]
    pub engagement: Option<String>,
    /// The folder scope a repo belongs to.
    #[serde(default)]
    pub parent: Option<String>,
    /// Glob patterns on the git remote URL (repo scopes only).
    #[serde(default)]
    pub remotes: Vec<String>,
    /// Stacks that apply here; used from the code style phase on.
    #[serde(default)]
    pub stacks: Vec<String>,
    #[serde(skip)]
    pub context: Option<String>,
}

/// A language or toolset: principles for the agents, and enforceable files
/// such as `.editorconfig`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stack {
    #[serde(default)]
    pub title: Option<String>,
    /// Files in the stack folder written into every mapped folder whose
    /// scope uses the stack.
    #[serde(default)]
    pub files: Vec<String>,
    #[serde(skip)]
    pub principles: Option<String>,
    /// Choice id to option id, from `choices.toml`.
    #[serde(skip)]
    pub picks: BTreeMap<String, String>,
}

#[derive(Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Choices {
    #[serde(default)]
    pub picks: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ScopeKind {
    Folder,
    Repo,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Machine {
    pub engagements: Vec<String>,
    pub agents: Vec<Agent>,
    /// Folder scope name to its path on this machine; `~/` is the home directory.
    #[serde(default)]
    pub folders: BTreeMap<String, String>,
    /// Directories searched for repos that match a repo scope.
    #[serde(default)]
    pub repo_roots: Vec<String>,
    #[serde(skip)]
    pub notes: Option<String>,
}

#[derive(Clone)]
pub struct Skill {
    pub source: String,
    pub pin: Option<String>,
    pub target: crate::skill::Target,
    pub name: String,
    pub files: Vec<SkillFile>,
}

#[derive(Clone)]
pub struct SkillFile {
    /// Path inside the skill folder, such as `SKILL.md`.
    pub path: PathBuf,
    pub contents: Vec<u8>,
}

impl Skill {
    pub fn outputs(&self, dir: &Path) -> Vec<crate::sync::Output> {
        let target = dir.join(&self.name);
        self.files
            .iter()
            .map(|f| crate::sync::Output {
                path: target.join(&f.path),
                contents: f.contents.clone(),
            })
            .collect()
    }
}

impl Content {
    pub fn load(root: &Path) -> Result<Self> {
        let manifest_path = root.join("peerctx.toml");
        let manifest: Manifest = read_toml(&manifest_path)
            .with_context(|| format!("{} is not a peerctx content repo", root.display()))?;
        ensure!(
            manifest.schema == SCHEMA,
            "{} has schema {}, this peerctx reads schema {SCHEMA}",
            manifest_path.display(),
            manifest.schema
        );

        let mut content = Self {
            root: root.to_path_buf(),
            context: load_markdown(root, "context")?,
            profile: load_markdown(root, "profile")?,
            engagements: load_engagements(root)?,
            scopes: load_scopes(root)?,
            stacks: load_stacks(root)?,
            machines: load_machines(root)?,
            skills: load_skills(root)?,
            language: manifest.language,
        };
        crate::skill::load_packages(&mut content)?;
        content.check_references()?;
        content.check_sources()?;
        Ok(content)
    }

    pub fn machine(&self, name: &str) -> Result<&Machine> {
        self.machines.get(name).with_context(|| {
            format!("no machine `{name}`: run `peerctx machine add --help` to create its entry in the content repo")
        })
    }

    /// The engagement a scope belongs to, inherited from its parent.
    pub fn scope_engagement<'a>(&'a self, scope: &'a Scope) -> &'a str {
        match (&scope.engagement, &scope.parent) {
            (Some(engagement), _) => engagement,
            (None, Some(parent)) => self.scope_engagement(&self.scopes[parent]),
            (None, None) => unreachable!("checked when the content is loaded"),
        }
    }

    /// A distilled file may never be less sensitive than the answers it cites:
    /// that is what keeps private answers off machines that may not see them.
    fn check_sources(&self) -> Result<()> {
        let mut answers: BTreeMap<String, Answers> = BTreeMap::new();
        for file in self.context.iter().chain(&self.profile) {
            for source in &file.sources {
                if !answers.contains_key(&source.domain) {
                    let loaded = Answers::load(&self.root, &source.domain)?;
                    answers.insert(source.domain.clone(), loaded);
                }
                let answer = answers[&source.domain]
                    .items
                    .iter()
                    .find(|a| a.id == source.id)
                    .with_context(|| {
                        format!("{} cites {source}, which does not exist", file.name)
                    })?;
                ensure!(
                    answer.sensitivity <= file.sensitivity,
                    "{} is {} but cites {source}, which is {}",
                    file.name,
                    file.sensitivity,
                    answer.sensitivity
                );
            }
        }
        Ok(())
    }

    pub(crate) fn check_references(&self) -> Result<()> {
        for (name, stack) in &self.stacks {
            check_stack(name, stack)?;
        }
        for (name, scope) in &self.scopes {
            self.check_scope(name, scope)?;
        }
        for (name, machine) in &self.machines {
            ensure!(
                !machine.engagements.is_empty(),
                "machine `{name}` has no engagements"
            );
            for engagement in &machine.engagements {
                ensure!(
                    self.engagements.contains_key(engagement),
                    "machine `{name}` refers to unknown engagement `{engagement}`"
                );
            }
            for folder in machine.folders.keys() {
                let scope = self
                    .scopes
                    .get(folder)
                    .filter(|scope| scope.kind == ScopeKind::Folder)
                    .with_context(|| {
                        format!("machine `{name}` maps `{folder}`, which is not a folder scope")
                    })?;
                let engagement = self.scope_engagement(scope);
                ensure!(
                    machine.engagements.iter().any(|e| e == engagement),
                    "machine `{name}` maps `{folder}` of engagement `{engagement}`, which the machine does not have"
                );
            }
        }
        Ok(())
    }

    fn check_scope(&self, name: &str, scope: &Scope) -> Result<()> {
        let mut files = BTreeMap::new();
        for stack in &scope.stacks {
            let found = self
                .stacks
                .get(stack)
                .with_context(|| format!("scope `{name}` uses unknown stack `{stack}`"))?;
            for file in &found.files {
                if let Some(other) = files.insert(file, stack) {
                    bail!("scope `{name}`: stacks `{other}` and `{stack}` both write {file}");
                }
            }
        }
        if let Some(engagement) = &scope.engagement {
            ensure!(
                self.engagements.contains_key(engagement),
                "scope `{name}` refers to unknown engagement `{engagement}`"
            );
        }
        match scope.kind {
            ScopeKind::Folder => {
                ensure!(
                    scope.engagement.is_some(),
                    "folder scope `{name}` needs an `engagement`"
                );
                ensure!(
                    scope.parent.is_none() && scope.remotes.is_empty(),
                    "folder scope `{name}` cannot have a `parent` or `remotes`"
                );
            }
            ScopeKind::Repo => {
                ensure!(
                    !scope.remotes.is_empty(),
                    "repo scope `{name}` needs `remotes` to match"
                );
                ensure!(
                    scope.engagement.is_some() != scope.parent.is_some(),
                    "repo scope `{name}` needs either an `engagement` or a `parent`, not both"
                );
                if let Some(parent) = &scope.parent {
                    ensure!(
                        self.scopes
                            .get(parent)
                            .is_some_and(|p| p.kind == ScopeKind::Folder),
                        "repo scope `{name}` has parent `{parent}`, which is not a folder scope"
                    );
                }
            }
        }
        Ok(())
    }
}

fn load_markdown(root: &Path, dir: &str) -> Result<Vec<ContextFile>> {
    let mut files = Vec::new();
    for path in sorted_entries(&root.join(dir))? {
        if path.extension().is_some_and(|ext| ext == "md") {
            files.push(read_context_file(root, &path)?);
        }
    }
    Ok(files)
}

fn read_context_file(root: &Path, path: &Path) -> Result<ContextFile> {
    let name = relative_name(root, path);
    let text = fs::read_to_string(path).with_context(|| format!("cannot read {name}"))?;
    let doc = frontmatter::split(&text);
    let fm = doc
        .frontmatter
        .with_context(|| format!("{name} has no frontmatter with `sensitivity`"))?;

    let mut sensitivity = None;
    let mut description = None;
    let mut sources = Vec::new();
    for (key, value) in frontmatter::fields(fm) {
        match key {
            "sensitivity" => sensitivity = Some(value.parse().with_context(|| name.clone())?),
            "description" => description = Some(value.to_string()),
            "sources" => {
                for source in value.split(',').filter(|s| !s.trim().is_empty()) {
                    sources.push(source.parse().with_context(|| name.clone())?);
                }
            }
            other => bail!("{name}: unknown frontmatter key `{other}`"),
        }
    }
    Ok(ContextFile {
        sensitivity: sensitivity.with_context(|| format!("{name} has no `sensitivity`"))?,
        description,
        sources,
        body: doc.body.trim().to_string(),
        name,
    })
}

fn load_engagements(root: &Path) -> Result<BTreeMap<String, Engagement>> {
    let mut engagements = BTreeMap::new();
    for dir in sorted_entries(&root.join("engagements"))? {
        if dir.is_dir() {
            let mut engagement: Engagement = read_toml(&dir.join("engagement.toml"))?;
            engagement.context = read_optional(&dir.join("context.md"))?;
            engagements.insert(file_name(&dir), engagement);
        }
    }
    Ok(engagements)
}

fn load_scopes(root: &Path) -> Result<BTreeMap<String, Scope>> {
    let mut scopes = BTreeMap::new();
    for dir in sorted_entries(&root.join("scopes"))? {
        if dir.is_dir() {
            let mut scope: Scope = read_toml(&dir.join("scope.toml"))?;
            scope.context = read_optional(&dir.join("context.md"))?;
            scopes.insert(file_name(&dir), scope);
        }
    }
    Ok(scopes)
}

fn load_stacks(root: &Path) -> Result<BTreeMap<String, Stack>> {
    let mut stacks = BTreeMap::new();
    for dir in sorted_entries(&root.join("stacks"))? {
        if dir.is_dir() {
            let mut stack: Stack = read_toml(&dir.join("stack.toml"))?;
            stack.principles = read_optional(&dir.join("principles.md"))?;
            let choices = dir.join("choices.toml");
            if choices.exists() {
                stack.picks = read_toml::<Choices>(&choices)?.picks;
            }
            let name = file_name(&dir);
            for file in &stack.files {
                ensure!(
                    dir.join(file).is_file(),
                    "stacks/{name}/stack.toml lists {file}, which does not exist"
                );
            }
            stacks.insert(name, stack);
        }
    }
    Ok(stacks)
}

/// Picks must exist in the stack's style bank.
fn check_stack(name: &str, stack: &Stack) -> Result<()> {
    if stack.picks.is_empty() {
        return Ok(());
    }
    let bank = crate::stack_bank::bank(name).with_context(|| {
        format!("stacks/{name}/choices.toml: peerctx has no style bank `{name}`")
    })?;
    for (choice, option) in &stack.picks {
        bank.choice(choice)?
            .option(option)
            .with_context(|| format!("stacks/{name}/choices.toml"))?;
    }
    Ok(())
}

/// The trimmed text of a file that may be missing; none when it is missing
/// or empty.
fn read_optional(path: &Path) -> Result<Option<String>> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text.trim().to_string()).filter(|t| !t.is_empty())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error).with_context(|| format!("cannot read {}", path.display())),
    }
}

fn load_machines(root: &Path) -> Result<BTreeMap<String, Machine>> {
    let mut machines = BTreeMap::new();
    for path in sorted_entries(&root.join("machines"))? {
        if path.extension().is_some_and(|ext| ext == "toml") {
            let mut machine: Machine = read_toml(&path)?;
            machine.notes = read_optional(&path.with_extension("md"))?;
            let name = path
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            machines.insert(name, machine);
        }
    }
    Ok(machines)
}

fn load_skills(root: &Path) -> Result<Vec<Skill>> {
    let mut skills = Vec::new();
    for dir in sorted_entries(&root.join("skills"))? {
        if !dir.is_dir() {
            continue;
        }
        let name = file_name(&dir);
        let skill_file = dir.join("SKILL.md");
        let text = fs::read_to_string(&skill_file)
            .with_context(|| format!("skills/{name} has no SKILL.md"))?;
        let declared = frontmatter::split(&text)
            .frontmatter
            .and_then(|fm| frontmatter::field(fm, "name"))
            .map(str::to_string);
        ensure!(
            declared.as_deref() == Some(name.as_str()),
            "skills/{name}/SKILL.md must declare `name: {name}` in its frontmatter"
        );
        let files = files_below(&dir)?
            .into_iter()
            .map(|file| {
                let contents = fs::read(&file)?;
                let path = file
                    .strip_prefix(&dir)
                    .expect("file lies below the skill")
                    .to_path_buf();
                Ok(SkillFile { path, contents })
            })
            .collect::<Result<_>>()?;
        skills.push(Skill {
            source: format!("skills/{name}"),
            pin: None,
            name,
            files,
            target: crate::skill::Target::Global,
        });
    }
    Ok(skills)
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

/// Entries of a directory sorted by name; empty when it does not exist.
fn sorted_entries(dir: &Path) -> Result<Vec<PathBuf>> {
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let mut entries = fs::read_dir(dir)
        .with_context(|| format!("cannot read {}", dir.display()))?
        .map(|entry| entry.map(|e| e.path()))
        .collect::<Result<Vec<_>, _>>()?;
    entries.sort();
    Ok(entries)
}

fn read_toml<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T> {
    let text =
        fs::read_to_string(path).with_context(|| format!("cannot read {}", path.display()))?;
    toml::from_str(&text).with_context(|| format!("invalid {}", path.display()))
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

fn relative_name(root: &Path, path: &Path) -> String {
    let relative = path.strip_prefix(root).unwrap_or(path);
    relative.to_string_lossy().replace('\\', "/")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_displays_sources() {
        let source: Source = " hobbies#12 ".trim().parse().unwrap();
        assert_eq!(
            source,
            Source {
                domain: "hobbies".into(),
                id: 12
            }
        );
        assert_eq!(source.to_string(), "hobbies#12");
        assert!("hobbies".parse::<Source>().is_err());
        assert!("hobbies#x".parse::<Source>().is_err());
    }
}
