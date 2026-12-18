//! Enable or disable agent outputs on a registered computer.
use std::path::Path;

use anyhow::{Context, Result, ensure};
use clap::{Args, Subcommand, ValueEnum};

use crate::agent::Agent;
use crate::checkout::Change;
use crate::config::{Config, Paths};
use crate::content::Content;
use crate::history::{self, History};
use crate::layers::GlobalLayer;
use crate::prompt::{confirm, prompt};
use crate::{machine, report, scopes, sync};

#[derive(Subcommand)]
pub enum AgentCommand {
    /// List supported agents, their configuration and local detection.
    List {
        /// Defaults to this computer.
        #[arg(long)]
        machine: Option<String>,
    },
    /// Enable an agent. Install the application separately.
    Add(Edit),
    /// Stop managing an agent's files. Leave the application installed.
    Remove(Edit),
}

#[derive(Args)]
pub struct Edit {
    /// Omit to choose from the available agents.
    #[arg(value_enum)]
    agent: Option<Agent>,
    /// Defaults to this computer. Other computers receive the change through Git.
    #[arg(long)]
    machine: Option<String>,
    /// Preview without saving or syncing.
    #[arg(long)]
    dry_run: bool,
}

impl AgentCommand {
    pub fn run(self, paths: &Paths) -> Result<()> {
        let config = Config::load(paths)?;
        let content = Content::load(&config.content)?;
        let (edit, add) = match self {
            Self::List { machine } => {
                let name = machine.as_ref().unwrap_or(&config.machine);
                list(
                    name,
                    &content.machine(name)?.agents,
                    *name == config.machine,
                );
                return Ok(());
            }
            Self::Add(edit) => (edit, true),
            Self::Remove(edit) => (edit, false),
        };
        let name = edit.machine.as_ref().unwrap_or(&config.machine);
        let local = *name == config.machine;
        let agents = &content.machine(name)?.agents;
        let Some(agent) = choose(edit.agent, agents, add)? else {
            return Ok(());
        };
        let plan = preview(content, &config, paths, name, agent, add)?;
        let action = if add { "Enable" } else { "Disable" };
        println!("{action} {agent} in machines/{name}.toml");
        if add && local && !agent.is_installed() {
            println!(
                "No {} command detected on PATH. Install {agent} separately and run `peerctx doctor` to check detection.",
                agent.commands().join(" or ")
            );
        }
        if plan.agents.is_empty() {
            println!("This removes the last agent. The computer stays registered.");
        }
        if plan
            .agents
            .iter()
            .any(|other| *other != agent && other.workspace_skills() == agent.workspace_skills())
        {
            println!(
                "Workspace skills in {} are shared and stay available to the other agent.",
                agent.workspace_skills()
            );
        }
        let question = match &plan.outputs {
            Outputs::Local(changes) => {
                println!("Full local sync preview, including pending changes:");
                report::print_changes(changes, &paths.home);
                if changes.iter().any(|c| c.action == sync::Action::Conflict) {
                    println!(
                        "Conflict: existing files will be kept. Other changes will still apply."
                    );
                }
                if changes.iter().any(|c| c.action == sync::Action::Release) {
                    println!("Release: keep the file on disk and stop managing it.");
                }
                "Save the machine entry and run this full local sync?"
            }
            Outputs::Remote(summary) => {
                println!("{summary}");
                "Save the machine entry in the local checkout?"
            }
        };
        if edit.dry_run || !confirm(question)? {
            println!("No changes saved.");
            return Ok(());
        }
        let _lock = history::lock(paths, "sync.lock")?;
        let current = Config::load(paths)?;
        ensure!(
            current.content == config.content && current.machine == config.machine,
            "the linked computer changed; run the command again"
        );
        ensure!(
            preview(
                Content::load(&config.content)?,
                &config,
                paths,
                name,
                agent,
                add
            )? == plan,
            "the preview changed; run the command again"
        );
        plan.entry.save()?;
        println!(
            "Saved machines/{name}.toml locally. Commit and push this file to share the change."
        );
        if local {
            let mut history = History::load(paths, &config)?;
            if let Err(error) = crate::full_apply(paths, &config, &mut history, false, None) {
                if error.is::<sync::SkippedConflict>() {
                    anyhow::bail!(
                        "machine entry saved. Conflicting files were kept. Review `peerctx status`, back up your edits and resolve the conflicts before running `peerctx sync`."
                    );
                }
                return Err(error.context(
                    "machine entry saved; run `peerctx status` to review the incomplete sync",
                ));
            }
        } else {
            println!(
                "After publishing, run `peerctx autosync run` on {name} or wait for scheduled receiving."
            );
        }
        Ok(())
    }
}

fn list(machine: &str, configured: &[Agent], local: bool) {
    println!("Machine: {machine}");
    println!("{:<16} {:<12} Command on PATH", "Agent", "Configured");
    for agent in Agent::ALL {
        let enabled = if configured.contains(&agent) {
            "yes"
        } else {
            "no"
        };
        let detection = if !local {
            "unknown (other computer)"
        } else if agent.is_installed() {
            "detected"
        } else {
            "not detected"
        };
        println!("{:<16} {enabled:<12} {detection}", agent.to_string());
    }
}

fn choose(requested: Option<Agent>, configured: &[Agent], add: bool) -> Result<Option<Agent>> {
    let choices: Vec<_> = Agent::ALL
        .into_iter()
        .filter(|a| configured.contains(a) != add)
        .collect();
    if let Some(agent) = requested {
        if choices.contains(&agent) {
            return Ok(Some(agent));
        }
        let state = if add { "enabled" } else { "disabled" };
        println!("{agent} is already {state}. No changes needed.");
        return Ok(None);
    }
    if choices.is_empty() {
        println!("No agents available for this change.");
        return Ok(None);
    }
    let names = choices
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(", ");
    loop {
        let value = prompt(&format!("Agent ({names})"), None)?;
        if let Ok(agent) = Agent::from_str(&value, true)
            && choices.contains(&agent)
        {
            return Ok(Some(agent));
        }
        println!("Choose one of {names}.");
    }
}

#[derive(PartialEq)]
struct Preview {
    entry: Change,
    agents: Vec<Agent>,
    outputs: Outputs,
}

#[derive(PartialEq)]
enum Outputs {
    Local(Vec<sync::Change>),
    Remote(String),
}

fn preview(
    mut content: Content,
    config: &Config,
    paths: &Paths,
    name: &str,
    agent: Agent,
    add: bool,
) -> Result<Preview> {
    let machine = content
        .machines
        .get_mut(name)
        .with_context(|| format!("unknown machine `{name}`"))?;
    ensure!(
        machine.agents.contains(&agent) != add,
        "agent configuration changed; run the command again"
    );
    let entry = Change::machine_entry(&content.root, name, "agents", &agent.to_string(), add)?;
    if add {
        machine.agents.push(agent);
    } else {
        machine.agents.retain(|a| *a != agent);
    }
    let agents = machine.agents.clone();
    let outputs = if name == config.machine {
        let mut changes = machine::whole(&content, config, paths)?.changes;
        changes.retain(|c| c.action != sync::Action::UpToDate);
        Outputs::Local(changes)
    } else {
        let home = Path::new("~");
        let layer = GlobalLayer::resolve(&content, name, home)?;
        let skills = layer
            .skills
            .iter()
            .map(|s| s.name.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        let rule = match agent {
            Agent::Claude => scopes::CLAUDE_RULE,
            Agent::Codex => scopes::CODEX_OVERRIDE,
            Agent::Antigravity => scopes::ANTIGRAVITY_RULE,
        };
        let folder = match agent {
            Agent::Claude => "CLAUDE.md and AGENTS.md",
            Agent::Codex | Agent::Antigravity => "AGENTS.md",
        };
        Outputs::Remote(format!(
            "Possible destinations on {name} (installation, local files and conflicts unknown):\n  {}\n  {}: {skills}\n  Mapped folders: {folder}\n  Matching repos: {rule}\n  Workspace skills: {}\nNo files on {name} will be changed until it receives and applies this configuration.",
            agent.instructions_file(home).display(),
            agent.skills_dir(home).display(),
            agent.workspace_skills()
        ))
    };
    Ok(Preview {
        entry,
        agents,
        outputs,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn revalidation_detects_new_conflicts_and_concurrent_machine_edits() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path();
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
        fs::create_dir_all(root.join("engagements/self"))?;
        fs::write(
            root.join("engagements/self/engagement.toml"),
            "disclosure = \"private\"\n",
        )?;
        fs::create_dir(root.join("machines"))?;
        let machine = root.join("machines/desk.toml");
        let text = "engagements = [\"self\"]\nagents = [\"claude\"]\n";
        fs::write(&machine, text)?;
        let plan = || {
            preview(
                Content::load(root)?,
                &config,
                &paths,
                "desk",
                Agent::Codex,
                true,
            )
        };
        let original = plan()?;
        fs::create_dir(root.join(".codex"))?;
        fs::write(root.join(".codex/AGENTS.md"), "Handwritten")?;
        let conflict = plan()?;
        assert!(original != conflict);
        fs::write(&machine, format!("{text}# Edited by hand\n"))?;
        assert!(conflict != plan()?);
        Ok(())
    }
}
