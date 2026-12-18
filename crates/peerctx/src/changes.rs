//! Two local snapshots describe what successful full applies delivered.
//! Only rule text and skill identities are retained; skill payloads are hashed.
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use anyhow::Result;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use similar::{ChangeTag, TextDiff};

use crate::config::{Config, Paths};
use crate::content::{Content, Skill};
use crate::history::History;
use crate::machine::{self, Plan};
use crate::sync::{self, Action};

#[derive(Default, Serialize, Deserialize)]
pub struct Snapshot(BTreeMap<String, Group>);

#[derive(Default, Serialize, Deserialize)]
struct Group {
    agents: BTreeSet<String>,
    rules: BTreeMap<String, String>,
    skills: BTreeMap<String, Identity>,
}

#[derive(PartialEq, Serialize, Deserialize)]
struct Identity {
    source: String,
    target: String,
    pin: Option<String>,
    digest: String,
}

impl Identity {
    fn of(skill: &Skill) -> Self {
        let mut digest = Sha256::new();
        for file in &skill.files {
            let path = file
                .path
                .to_string_lossy()
                .replace(std::path::MAIN_SEPARATOR, "/");
            for bytes in [path.as_bytes(), &file.contents] {
                digest.update((bytes.len() as u64).to_le_bytes());
                digest.update(bytes);
            }
        }
        Self {
            source: skill.source.clone(),
            target: skill.target.to_string(),
            pin: skill.pin.clone(),
            digest: digest
                .finalize()
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect(),
        }
    }

    fn revision(&self) -> String {
        match &self.pin {
            Some(pin) => format!("{pin} (content {:.12})", self.digest),
            None => format!("content SHA-256 {}", self.digest),
        }
    }
}

#[derive(Serialize, Deserialize)]
pub struct SiteApply {
    at: String,
    skills: BTreeMap<String, Identity>,
}

fn names<'a, V>(a: &'a BTreeMap<String, V>, b: &'a BTreeMap<String, V>) -> BTreeSet<&'a String> {
    a.keys().chain(b.keys()).collect()
}

impl Snapshot {
    pub fn capture(plan: &Plan) -> Self {
        let mut snapshot = Self::default();
        if plan.layer.agents.is_empty() {
            return snapshot;
        }
        let global = snapshot.0.entry("global".into()).or_default();
        let agents: BTreeSet<_> = plan.layer.agents.iter().map(ToString::to_string).collect();
        global.agents.clone_from(&agents);
        for file in &plan.layer.included {
            global.rules.insert(file.name.clone(), file.body.clone());
        }
        if let Some(notes) = plan.layer.machine_notes {
            global
                .rules
                .insert(format!("machines/{}.md", plan.layer.machine), notes.into());
        }
        for skill in &plan.layer.skills {
            global
                .skills
                .insert(skill.name.clone(), Identity::of(skill));
        }
        for site in &plan.sites {
            let group = snapshot
                .0
                .entry(site.path.display().to_string())
                .or_default();
            group.agents.clone_from(&agents);
            for rule in &site.layers {
                group.rules.insert(rule.source.clone(), rule.body.into());
            }
            for skill in &site.skills {
                group.skills.insert(skill.name.clone(), Identity::of(skill));
            }
        }
        snapshot
    }

    pub fn into_site_applies(self) -> impl Iterator<Item = (String, SiteApply)> {
        self.0
            .into_iter()
            .filter(|(scope, _)| scope != "global")
            .map(|(scope, group)| {
                (
                    scope,
                    SiteApply {
                        at: crate::date::now(),
                        skills: group.skills,
                    },
                )
            })
    }

    pub fn compare(&self, after: &Self) {
        let empty = Group::default();
        let mut any = false;
        for scope in names(&self.0, &after.0) {
            let old = self.0.get(scope).unwrap_or(&empty);
            let new = after.0.get(scope).unwrap_or(&empty);
            let agent_change = old.agents != new.agents
                && !(old.rules.is_empty()
                    && old.skills.is_empty()
                    && new.rules.is_empty()
                    && new.skills.is_empty());
            if !agent_change && old.rules == new.rules && old.skills == new.skills {
                continue;
            }
            any = true;
            println!("{scope}");
            if agent_change {
                println!(
                    "  Agents: {} -> {}",
                    describe_agents(&old.agents),
                    describe_agents(&new.agents)
                );
            }
            for name in names(&old.rules, &new.rules) {
                let (a, b) = (old.rules.get(name), new.rules.get(name));
                if a == b {
                    continue;
                }
                println!("  {} rule source {name}", action(a, b));
                let diff = TextDiff::from_lines(
                    a.map_or("", String::as_str),
                    b.map_or("", String::as_str),
                );
                for change in diff
                    .iter_all_changes()
                    .filter(|c| c.tag() != ChangeTag::Equal)
                {
                    println!(
                        "    {}{}",
                        change.tag(),
                        change.value().trim_end_matches(['\r', '\n'])
                    );
                }
            }
            for name in names(&old.skills, &new.skills) {
                let (a, b) = (old.skills.get(name), new.skills.get(name));
                if a != b {
                    println!(
                        "  {} skill {name}: {}",
                        action(a, b),
                        [a, b]
                            .into_iter()
                            .flatten()
                            .map(Identity::revision)
                            .collect::<Vec<_>>()
                            .join(" -> ")
                    );
                }
            }
        }
        if !any {
            println!("No rule or skill changes between these full applies.");
        }
    }
}

fn describe_agents(agents: &BTreeSet<String>) -> String {
    if agents.is_empty() {
        "none".into()
    } else {
        agents.iter().cloned().collect::<Vec<_>>().join(", ")
    }
}

fn action<T>(a: Option<&T>, b: Option<&T>) -> &'static str {
    match (a, b) {
        (None, _) => "added",
        (_, None) => "removed",
        _ => "updated",
    }
}

pub fn list(paths: &Paths, config: &Config, content: &Content, here: bool) -> Result<()> {
    let plan = if here {
        machine::here(content, config, paths, &std::env::current_dir()?)?
    } else {
        machine::whole(content, config, paths)?
    };
    let history = History::load(paths, config)?;
    let snapshot = Snapshot::capture(&plan);
    let global = if here {
        let dirs: Vec<_> = plan
            .layer
            .agents
            .iter()
            .map(|a| a.skills_dir(&paths.home))
            .collect();
        let owned: Vec<_> = sync::owned_files(&paths.state_file)?
            .into_iter()
            .filter(|p| dirs.iter().any(|d| p.starts_with(d)))
            .collect();
        let outputs = dirs
            .iter()
            .flat_map(|d| plan.layer.skills.iter().flat_map(move |s| s.outputs(d)))
            .collect();
        sync::plan(outputs, &paths.state_file, Some(&owned))?
    } else {
        Vec::new()
    };
    if snapshot.0.is_empty() {
        println!("No agents configured on this machine.");
    }
    for (scope, group) in &snapshot.0 {
        let previous = history.snapshot.as_ref().and_then(|s| s.0.get(scope));
        println!("{scope}");
        let mut dirs: BTreeSet<_> = BTreeSet::new();
        for agent in plan.layer.agents {
            dirs.insert(if scope == "global" {
                agent.skills_dir(&paths.home)
            } else {
                Path::new(scope).join(agent.workspace_skills())
            });
        }
        let changes = if here && scope == "global" {
            &global
        } else {
            &plan.changes
        };
        for (name, id) in &group.skills {
            println!(
                "  {name} | {} | {} | selected {}",
                id.target,
                id.source,
                id.revision()
            );
            for dir in &dirs {
                let path = dir.join(name);
                let mut files = changes
                    .iter()
                    .filter(|c| c.path.starts_with(&path))
                    .peekable();
                let matched = files.peek().is_some() && files.all(|c| c.action == Action::UpToDate);
                println!(
                    "    {}: {}",
                    path.display(),
                    if matched {
                        "matches selected files"
                    } else {
                        "missing or different; check peerctx status"
                    }
                );
            }
            if let Some(partial) = history.site_applies.get(scope) {
                println!(
                    "    Last site apply ({}): {}",
                    partial.at,
                    partial
                        .skills
                        .get(name)
                        .map_or_else(|| "not selected".into(), Identity::revision)
                );
            }
            let last = previous.and_then(|g| g.skills.get(name));
            println!(
                "    Last successful full apply: {}",
                last.map_or_else(|| "unconfirmed".into(), Identity::revision)
            );
        }
        if let Some(previous) = previous {
            for (name, id) in &previous.skills {
                if !group.skills.contains_key(name) {
                    println!(
                        "  {name} | no longer selected | last full apply {}",
                        id.revision()
                    );
                }
            }
        }
    }
    Ok(())
}
