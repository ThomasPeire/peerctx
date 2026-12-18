//! Guided setup on a receiving computer. Preview, register and optionally publish a machine.
use std::path::PathBuf;
use std::process::Command;

use anyhow::{Context, Result, ensure};
use clap::{Args, ValueEnum};

use crate::agent::Agent;
use crate::config::{Config, Paths};
use crate::content::Content;
use crate::engagement::{Impact, New};
use crate::history::{self, History};
use crate::machine_command::{AddMachine, settings, validate_name};
use crate::prompt::{confirm, prompt};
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
            if !register(&mut content, &config, &detected, paths)? {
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
        match crate::full_apply(paths, &config, &mut history, false, None) {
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
    let expand = |path: PathBuf| match path.strip_prefix("~") {
        Ok(rest) => paths.home.join(rest),
        Err(_) => path,
    };
    let path = match path {
        Some(path) => expand(path),
        None if remote.is_some() => expand(prompt_path("Clone destination folder", None)?),
        None if let Some(config) = linked => config.content.clone(),
        None => loop {
            let path = expand(prompt_path("Path to existing checkout", Some("."))?);
            if path.is_dir() {
                break path;
            }
            println!(
                "Cannot open directory {}. Check the path and try again.",
                path.display()
            );
        },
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

fn prompt_path(label: &str, default: Option<&str>) -> Result<PathBuf> {
    let input = prompt(label, default)?;
    let path = ['"', '\'']
        .into_iter()
        .find_map(|quote| input.strip_prefix(quote)?.strip_suffix(quote))
        .unwrap_or(&input);
    Ok(PathBuf::from(path))
}

fn register(
    content: &mut Content,
    config: &Config,
    detected: &[Agent],
    paths: &Paths,
) -> Result<bool> {
    let mut choices: Vec<_> = content.engagements.keys().map(String::as_str).collect();

    println!(
        "Choose who you use this computer for. These names and disclosure levels come from your content repo."
    );
    if choices.contains(&"self") {
        println!("Choose self for your own work.");
    }
    let default = (choices.len() == 1).then(|| choices[0]);
    if default.is_some() {
        println!("Press Enter to accept the name in brackets.");
    } else {
        println!("Enter one or more names, separated by commas.");
    }
    for (name, engagement) in &content.engagements {
        println!("  {name}: {}", engagement.disclosure);
    }
    println!("Enter + to create an engagement, or combine it with existing names.");
    choices.push("+");
    let mut engagements = select("Engagements", &choices, default)?;
    let new = if let Some(slot) = engagements.iter_mut().find(|e| *e == "+") {
        let new = New::ask(content, None, None)?;
        slot.clone_from(&new.name);
        new.insert(content);
        Some(new)
    } else {
        None
    };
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
    let file = format!("machines/{}.toml", config.machine);
    let text = settings(&engagements, &agents)?;
    if let Some(new) = &new {
        new.preview();
    }
    println!("Create {file}:\n{text}");
    let preview = |repo: &mut Content| -> Result<Impact> {
        ensure!(
            !repo.machines.contains_key(&config.machine),
            "machine already registered"
        );
        repo.machines
            .insert(config.machine.clone(), toml::from_str(&text)?);
        repo.check_references()?;
        Impact::capture(repo, &config.machine, config, paths)
    };
    let impact = preview(content)?;
    impact.show(&config.machine, true, None);
    let destination = crate::publication::upstream(&config.content);
    if let Some(dest) = &destination {
        println!("Publish to {} on {}.", dest.branch, dest.remote);
    }
    let can_commit = crate::git::is_checkout(&config.content);
    let choice = loop {
        let options = if destination.is_some() {
            "publish, commit, save or cancel"
        } else if can_commit {
            "commit, save or cancel"
        } else {
            "save or cancel"
        };
        let default = if destination.is_some() {
            "publish"
        } else {
            "save"
        };
        let choice = prompt(&format!("Registration ({options})"), Some(default))?;
        match choice.to_ascii_lowercase().as_str() {
            "publish" if destination.is_some() => break "publish",
            "commit" if can_commit => break "commit",
            "save" | "y" | "yes" => break "save",
            "cancel" | "n" | "no" => {
                println!("Stopped before registration.");
                return Ok(false);
            }
            _ => println!("Choose {options}."),
        }
    };
    let _lock = history::lock(paths, "sync.lock")?;
    let mut current = Content::load(&config.content)?;
    if let Some(new) = &new {
        ensure!(
            !current.engagements.contains_key(&new.name),
            "engagement already exists"
        );
        new.insert(&mut current);
    }
    ensure!(
        preview(&mut current)? == impact,
        "registration preview changed; run `peerctx connect` again"
    );
    let mut files = vec![file.as_str()];
    let engagement_file;
    if let Some(new) = &new {
        new.save(&config.content)?;
        engagement_file = new.path();
        files.push(&engagement_file);
    }
    let result = AddMachine {
        name: config.machine.clone(),
        content: config.content.clone(),
        engagements,
        agents,
    }
    .run();
    if let Err(error) = result {
        if let Some(new) = &new {
            new.rollback(&config.content)?;
        }
        return Err(error);
    }
    if choice == "save" {
        println!("Saved {} locally.", files.join(", "));
    } else {
        let revision = crate::publication::commit(
            &config.content,
            &format!("Register {}", config.machine),
            &files,
        )?;
        if choice == "publish"
            && let Some(dest) = destination
        {
            crate::publication::publish(&config.content, &dest, &revision)?;
        }
    }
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
