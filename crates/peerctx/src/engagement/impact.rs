//! Compare configured sources without printing private rule bodies.
use std::collections::{BTreeMap, BTreeSet};

use anyhow::Result;

use crate::config::{Config, Paths};
use crate::content::{Content, ScopeKind};
use crate::layers::GlobalLayer;
use crate::scopes::Scopes;
use crate::sensitivity::Sensitivity;
use crate::sync;

#[derive(Debug, PartialEq)]
pub struct Impact {
    level: Sensitivity,
    sources: BTreeMap<String, String>,
}

impl Impact {
    pub fn capture(
        content: &Content,
        machine: &str,
        config: &Config,
        paths: &Paths,
    ) -> Result<Self> {
        let layer = GlobalLayer::resolve(content, machine, &paths.home)?;
        let mut sources = BTreeMap::new();
        for file in layer.included.iter().chain(&layer.profile_included) {
            sources.insert(
                format!("{} ({})", file.name, file.sensitivity),
                file.body.clone(),
            );
        }
        for skill in layer.skills {
            sources.insert(format!("skill {}", skill.name), skill.source);
        }
        let entry = content.machine(machine)?;
        if machine == config.machine {
            let scopes = Scopes::new(content, entry, &paths.home)?;
            for site in scopes.all(&sync::owned_files(&paths.state_file)?)? {
                for rule in site.layers {
                    sources.insert(
                        format!("{}: {}", site.path.display(), rule.source),
                        rule.body.into(),
                    );
                }
                for skill in site.skills {
                    sources.insert(
                        format!("{}: skill {}", site.path.display(), skill.name),
                        skill.source.clone(),
                    );
                }
            }
        } else {
            // Another computer's directories and remotes cannot be inspected here.
            for (name, scope) in &content.scopes {
                let owner = content.scope_engagement(scope);
                if !entry.engagements.iter().any(|e| e == owner)
                    || (scope.kind == ScopeKind::Folder && !entry.folders.contains_key(name))
                {
                    continue;
                }
                let parent = scope.parent.as_deref();
                let mut stacks = Vec::new();
                for n in std::iter::once(name.as_str()).chain(parent) {
                    let s = &content.scopes[n];
                    if let Some(text) = &s.context {
                        sources.insert(format!("{name}: scopes/{n}/context.md"), text.clone());
                    }
                    for stack in &s.stacks {
                        stacks.push(stack.as_str());
                        if let Some(text) = &content.stacks[stack].principles {
                            sources.insert(
                                format!("{name}: stacks/{stack}/principles.md"),
                                text.clone(),
                            );
                        }
                    }
                }
                if let Some(text) = &content.engagements[owner].context {
                    sources.insert(
                        format!("{name}: engagements/{owner}/context.md"),
                        text.clone(),
                    );
                }
                for skill in &content.skills {
                    if skill.target.matches(owner, Some(name), parent, &stacks) {
                        sources.insert(
                            format!("{name}: skill {}", skill.name),
                            skill.source.clone(),
                        );
                    }
                }
            }
        }
        Ok(Self {
            level: layer.level,
            sources,
        })
    }

    pub fn show(&self, machine: &str, local: bool, before: Option<&Self>) {
        let scope = if local {
            "local matches"
        } else {
            "possible scope matches, checkouts unverified"
        };
        let old = before
            .map(|b| format!("{} -> ", b.level))
            .unwrap_or_default();
        println!("{machine} ({scope}): global disclosure {old}{}", self.level);
        if before.is_some_and(|b| self.level > b.level) {
            println!("  Warning: more sensitive global context and profile files are now allowed.");
        }
        let empty = BTreeMap::new();
        let previous = before.map(|b| &b.sources).unwrap_or(&empty);
        if previous == &self.sources {
            println!("  No instruction, profile or skill changes.");
        }
        for key in previous
            .keys()
            .chain(self.sources.keys())
            .collect::<BTreeSet<_>>()
        {
            let action = match (previous.get(key), self.sources.get(key)) {
                (None, Some(_)) => "+",
                (Some(_), None) => "-",
                (a, b) if a != b => "~",
                _ => continue,
            };
            println!("  {action} {key}");
        }
    }
}
