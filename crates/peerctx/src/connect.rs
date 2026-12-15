//! Guided setup on a receiving computer. Registration stays in the local checkout.
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::Command;

use anyhow::{Context, Result, ensure};
use clap::{Args, ValueEnum};

use crate::agent::Agent;
use crate::config::{Config, Paths};
use crate::content::Content;
use crate::history::{self, History};
use crate::machine_command::{MachineCommand, validate_name};
use crate::{machine, report, sync};

#[derive(Args)]
pub struct Connect {
    /// Existing content checkout, or destination directory with --clone.
    #[arg(long)]
    content: Option<PathBuf>,
    /// Clone this Git remote before reviewing the machine settings.
    #[arg(long, value_name = "URL")]
    clone: Option<String>,
    /// Existing machine name or a new one to register.
    #[arg(long)]
    machine: Option<String>,
}

impl Connect {
    pub fn run(self, paths: &Paths) -> Result<()> {
        let linked = paths
            .config_file
            .try_exists()?
            .then(|| Config::load(paths))
            .transpose()?;
        let root = checkout(self.content, self.clone, paths, linked.as_ref())?;
        let mut content = Content::load(&root)?;
        println!(
            "Machines in {}: {}",
            root.display(),
            names(content.machines.keys())
        );
        let name = match self.machine {
            Some(name) => name,
            None => prompt(
                "Machine name (existing or new)",
                linked.as_ref().map(|c| c.machine.as_str()),
            )?,
        };
        let config = Config {
            content: root,
            machine: name,
        };
        check_link(linked.as_ref(), &config)?;

        let detected: Vec<_> = Agent::ALL
            .into_iter()
            .filter(|agent| agent.is_installed())
            .collect();
        println!("Agents detected on PATH: {}", names(&detected));
        if !content.machines.contains_key(&config.machine) {
            validate_name(&config.machine)?;
            if !register(&content, &config, &detected)? {
                return Ok(());
            }
            content = Content::load(&config.content)?;
        }

        let plan = machine::whole(&content, &config, paths)?;
        println!("First sync preview for {}", config.machine);
        println!("Configured agents: {}", names(plan.layer.agents));
        println!(
            "Engagements: {} (global disclosure: {})",
            names(plan.layer.engagements),
            plan.layer.level
        );
        report::print_changes(&plan.changes, &paths.home);
        println!("Conflicting files will be kept. Other listed changes will be applied.");
        if !confirm("Link this computer and apply these changes?")? {
            println!("Stopped before linking or syncing.");
            return Ok(());
        }
        let _lock = history::lock(paths, "sync.lock")?;
        let current_content = Content::load(&config.content)?;
        let current_plan = machine::whole(&current_content, &config, paths)?;
        ensure!(
            current_plan.changes == plan.changes,
            "the preview changed during setup; run `peerctx connect` again to review it"
        );
        if paths.config_file.try_exists()? {
            check_link(Some(&Config::load(paths)?), &config)?;
        } else {
            config.save(paths, false)?;
        }
        println!(
            "Linked to {} as {}.",
            config.content.display(),
            config.machine
        );
        let mut history = History::load(paths, &config)?;
        match crate::full_apply(paths, &config, &mut history, false) {
            Err(e) if e.is::<sync::SkippedConflict>() => {
                println!(
                    "Connected with conflicts. The conflicting files were kept. Run `peerctx status` to review them."
                );
            }
            result => {
                result?;
                println!("Connected. Run `peerctx status` to see the applied revision.");
            }
        }
        Ok(())
    }
}

fn check_link(current: Option<&Config>, requested: &Config) -> Result<()> {
    if let Some(current) = current {
        ensure!(
            current.content == requested.content && current.machine == requested.machine,
            "already linked to {} as {}. To replace that link deliberately, use `peerctx init --force`.",
            current.content.display(),
            current.machine
        );
    }
    Ok(())
}

fn checkout(
    path: Option<PathBuf>,
    remote: Option<String>,
    paths: &Paths,
    linked: Option<&Config>,
) -> Result<PathBuf> {
    let remote = if path.is_none()
        && remote.is_none()
        && linked.is_none()
        && confirm("Clone a Git repository instead of using an existing checkout?")?
    {
        Some(prompt("Git clone URL", None)?)
    } else {
        remote
    };
    let path = match path {
        Some(path) => path,
        None if remote.is_some() => PathBuf::from(prompt("Clone destination folder", None)?),
        None if let Some(config) = linked => config.content.clone(),
        None => PathBuf::from(prompt("Path to existing checkout", Some("."))?),
    };
    let path = match path.strip_prefix("~") {
        Ok(rest) => paths.home.join(rest),
        Err(_) => path,
    };
    if let Some(remote) = remote {
        ensure!(
            linked.is_none(),
            "this computer is already linked; use its existing checkout"
        );
        let status = Command::new("git")
            .args(["clone", "--"])
            .arg(remote)
            .arg(&path)
            .status()
            .context("cannot start git clone")?;
        ensure!(
            status.success(),
            "clone failed; check the URL, access and destination folder"
        );
        println!("Cloned to {}.", path.display());
    }
    path.canonicalize()
        .with_context(|| format!("cannot open checkout {}", path.display()))
}

fn register(content: &Content, config: &Config, detected: &[Agent]) -> Result<bool> {
    let choices: Vec<_> = content.engagements.keys().map(String::as_str).collect();
    ensure!(!choices.is_empty(), "the content repo has no engagements");
    for (name, engagement) in &content.engagements {
        println!("  {name}: {}", engagement.disclosure);
    }
    let default = (choices.len() == 1).then(|| choices[0]);
    let engagements = select("Engagements", &choices, default)?;
    let choices: Vec<_> = Agent::ALL.iter().map(ToString::to_string).collect();
    let choices: Vec<_> = choices.iter().map(String::as_str).collect();
    let default = names(detected);
    let agents = select(
        "Agents",
        &choices,
        (!detected.is_empty()).then_some(default.as_str()),
    )?
    .iter()
    .map(|s| Agent::from_str(s, false).map_err(anyhow::Error::msg))
    .collect::<Result<Vec<_>>>()?;
    println!(
        "Create machines/{}.toml with engagements {} and agents {}.",
        config.machine,
        names(&engagements),
        names(&agents)
    );
    if !confirm("Save this machine entry in the local checkout?")? {
        println!("Stopped before registration.");
        return Ok(false);
    }
    MachineCommand::Add {
        name: config.machine.clone(),
        content: config.content.clone(),
        engagements,
        agents,
    }
    .run()?;
    Ok(true)
}

fn names(items: impl IntoIterator<Item = impl ToString>) -> String {
    let items = items
        .into_iter()
        .map(|item| item.to_string())
        .collect::<Vec<_>>();
    if items.is_empty() {
        "(none)".to_owned()
    } else {
        items.join(", ")
    }
}

fn prompt(label: &str, default: Option<&str>) -> Result<String> {
    loop {
        print!("{label}");
        if let Some(value) = default {
            print!(" [{value}]");
        }
        print!(": ");
        io::stdout().flush()?;
        let mut line = String::new();
        ensure!(
            io::stdin().read_line(&mut line)? > 0,
            "input ended during setup"
        );
        let value = line.trim();
        if !value.is_empty() {
            return Ok(value.to_owned());
        }
        if let Some(value) = default {
            return Ok(value.to_owned());
        }
        println!("Enter a value to continue.");
    }
}

fn select(label: &str, choices: &[&str], default: Option<&str>) -> Result<Vec<String>> {
    println!("{label} choices: {}", choices.join(", "));
    loop {
        let input = prompt(label, default)?;
        let mut selected = Vec::new();
        for word in input.split(',').map(str::trim) {
            if !choices.contains(&word) {
                selected.clear();
                break;
            }
            if !selected.iter().any(|s| s == word) {
                selected.push(word.to_owned());
            }
        }
        if !selected.is_empty() {
            return Ok(selected);
        }
        println!("Choose one or more names from the list, separated by commas.");
    }
}

fn confirm(label: &str) -> Result<bool> {
    loop {
        match prompt(label, Some("no"))?.to_ascii_lowercase().as_str() {
            "y" | "yes" => return Ok(true),
            "n" | "no" => return Ok(false),
            _ => println!("Enter yes or no."),
        }
    }
}
