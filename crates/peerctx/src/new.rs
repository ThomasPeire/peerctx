//! `peerctx new`: a fresh content repo to start from.

use std::fs;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, ensure};

use crate::agent::Agent;
use crate::content::SCHEMA;

const README: &str = "# My peerctx content

The context my coding agents get, managed by [peerctx](https://github.com/ThomasPeire/peerctx).
Keep this repo private: it is about me.

| Folder | What |
| --- | --- |
| `context/` | Loaded in every session; keep it short |
| `profile/` | The full picture, read on demand (written by the `peerctx-distill` skill) |
| `engagements/` | Who I work for, and how much each may see |
| `machines/` | Each machine: its engagements, agents and folders |
| `scopes/`, `stacks/` | Context per project and per language |
| `answers/`, `interview/` | Written by the interview |

Ask an agent to start the peerctx interview to fill it, or edit the files by hand. Then run `peerctx sync`.
";

const ABOUT_ME: &str = "---
sensitivity: professional
description: Who I am
---
# About me

<!-- A few lines about you: name, role, what you work on. The peerctx interview can write this for you. -->
";

const WORKING_WITH_ME: &str = "---
sensitivity: professional
description: How agents work with me
---
# Working with me

<!-- How agents should work with you, for example:
- Ask before large or irreversible changes.
- Keep answers short; use tables for facts.
-->
";

pub fn run(dir: &Path, machine: Option<String>) -> Result<()> {
    ensure!(
        !dir.join("peerctx.toml").exists(),
        "{} is already a peerctx content repo",
        dir.display()
    );
    if dir.exists() {
        let empty = fs::read_dir(dir)?.next().is_none();
        ensure!(
            empty || dir.join(".git").exists(),
            "{} exists and is not empty",
            dir.display()
        );
    }
    let machine = match machine {
        Some(machine) => machine,
        None => hostname().context("cannot find this machine's name; pass --machine")?,
    };
    ensure!(
        valid_name(&machine),
        "`{machine}` is not a valid machine name: use letters, digits, `-` and `_`"
    );

    let mut agents: Vec<Agent> = Agent::ALL
        .into_iter()
        .filter(|agent| agent.is_installed())
        .collect();
    if agents.is_empty() {
        agents.push(Agent::Claude);
    }
    let agents: Vec<String> = agents.iter().map(|a| format!("\"{a}\"")).collect();

    let files = [
        ("README.md", README.to_string()),
        ("peerctx.toml", format!("schema = {SCHEMA}\n")),
        (
            "engagements/self/engagement.toml",
            "# My own work and life: may see everything.\ndisclosure = \"private\"\n".to_string(),
        ),
        (
            &format!("machines/{machine}.toml"),
            format!(
                "engagements = [\"self\"]\nagents = [{}]\n",
                agents.join(", ")
            ),
        ),
        ("context/10-about-me.md", ABOUT_ME.to_string()),
        ("context/20-working-with-me.md", WORKING_WITH_ME.to_string()),
    ];
    for (name, text) in files {
        let path = dir.join(name);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&path, text).with_context(|| format!("cannot write {}", path.display()))?;
    }
    if !dir.join(".git").exists() {
        // Best effort: without git the repo still works locally.
        let _ = Command::new("git").arg("init").arg("-q").arg(dir).status();
    }

    let dir = dir.canonicalize()?;
    println!("Created a content repo in {}.", dir.display());
    println!();
    println!("Next:");
    println!(
        "  peerctx init --content {} --machine {machine}",
        dir.display()
    );
    println!("  peerctx sync");
    println!(
        "Then ask your agent to start the peerctx interview. Push the repo to a private remote to use it on other machines."
    );
    Ok(())
}

fn hostname() -> Option<String> {
    let output = Command::new("hostname").output().ok()?;
    let name = String::from_utf8(output.stdout).ok()?;
    let name = name.trim().split('.').next()?.to_lowercase();
    (!name.is_empty()).then_some(name)
}

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}
