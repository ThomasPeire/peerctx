//! `peerctx doctor`: every check prints one line; any failure sets the exit code.

use std::env;
use std::process::ExitCode;

use anyhow::Result;

use crate::agent::Agent;
use crate::config::{Config, Paths};
use crate::content::Content;
use crate::layers::{GlobalLayer, LINE_BUDGET};
use crate::machine;
use crate::report;
use crate::stack_bank;
use crate::sync::Action;

#[derive(Default)]
struct Checks {
    failed: bool,
}

impl Checks {
    fn ok(&self, message: impl AsRef<str>) {
        println!("ok    {}", message.as_ref());
    }

    fn warn(&self, message: impl AsRef<str>) {
        println!("warn  {}", message.as_ref());
    }

    fn fail(&mut self, message: impl AsRef<str>) {
        self.failed = true;
        println!("FAIL  {}", message.as_ref());
    }

    /// Reports a step that has to succeed before later checks make sense.
    fn require<T>(&mut self, label: &str, result: Result<T>) -> Option<T> {
        match result {
            Ok(value) => {
                self.ok(label);
                Some(value)
            }
            Err(error) => {
                self.fail(format!("{label}: {error:#}"));
                None
            }
        }
    }
}

pub fn run(paths: &Paths) -> ExitCode {
    let mut checks = Checks::default();
    check(&mut checks, paths);
    if checks.failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn check(checks: &mut Checks, paths: &Paths) {
    let Some(config) = checks.require("configuration", Config::load(paths)) else {
        return;
    };
    let Some(content) = checks.require(
        &format!("content repo {}", config.content.display()),
        Content::load(&config.content),
    ) else {
        return;
    };
    let Some(layer) = checks.require(
        &format!("machine `{}`", config.machine),
        GlobalLayer::resolve(&content, &config.machine, &paths.home),
    ) else {
        return;
    };

    for &agent in layer.agents {
        if on_path(agent) {
            checks.ok(format!("agent {agent} is installed"));
        } else {
            checks.warn(format!(
                "agent {agent} is not on the PATH (`{}`)",
                agent.command()
            ));
        }
    }

    let lines = layer.document().lines().count();
    if lines > LINE_BUDGET {
        checks.warn(format!(
            "global context is {lines} lines, over the budget of {LINE_BUDGET}"
        ));
    }

    for (name, stack) in &content.stacks {
        let Some(bank) = stack_bank::bank(name).filter(|_| !stack.picks.is_empty()) else {
            continue;
        };
        let path = content.root.join("stacks").join(name).join(&bank.file);
        let current = std::fs::read_to_string(&path).unwrap_or_default();
        if bank.render(&stack.picks).ok().as_deref() != Some(current.as_str()) {
            checks.warn(format!(
                "stacks/{name}/{} does not match the picks; run `peerctx stack build {name}`",
                bank.file
            ));
        }
    }

    let plan = machine::whole(&content, &config, paths);
    let Some(plan) = checks.require("generated files can be planned", plan) else {
        return;
    };
    for (name, path) in &plan.scopes.missing_folders {
        checks.warn(format!(
            "folder scope `{name}` is mapped to {}, which does not exist",
            report::tilde(path, &paths.home)
        ));
    }
    for change in &plan.changes {
        let path = report::tilde(&change.path, &paths.home);
        match change.action {
            Action::UpToDate => {}
            Action::Conflict => checks.fail(format!(
                "{path} was edited by hand or not written by peerctx"
            )),
            action => checks.warn(format!(
                "{path}: {} pending, run `peerctx sync`",
                report::label(action)
            )),
        }
    }
}

fn on_path(agent: Agent) -> bool {
    let Some(path) = env::var_os("PATH") else {
        return false;
    };
    let names = [
        agent.command().to_string(),
        format!("{}.exe", agent.command()),
        format!("{}.cmd", agent.command()),
    ];
    env::split_paths(&path).any(|dir| names.iter().any(|name| dir.join(name).is_file()))
}
