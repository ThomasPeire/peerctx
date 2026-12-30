mod agent;
mod agent_command;
mod answers;
mod autosync;
mod bank;
mod builtin;
mod changes;
mod checkout;
mod config;
mod conflict;
mod connect;
mod content;
mod coverage;
mod date;
mod doctor;
mod engagement;
mod frontmatter;
mod gaps;
mod git;
mod history;
mod interview;
mod layers;
mod machine;
mod machine_command;
mod machine_overview;
mod new;
mod progress;
mod prompt;
mod publication;
mod publishing;
mod receive;
mod report;
mod rule;
mod scope_command;
mod scopes;
mod sensitivity;
mod skill;
mod stack_bank;
mod stack_command;
mod sync;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};

use crate::config::{Config, Paths};
use crate::content::Content;
use crate::interview::{AnswerCommand, BankCommand, InterviewCommand};
use crate::machine::Plan;
use crate::scope_command::ScopeCommand;
use crate::stack_command::StackCommand;
use crate::sync::Action;

/// One source of context for your coding agents.
#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Create a new content repo to start from.
    New {
        /// The folder to create it in.
        dir: PathBuf,
        /// This machine's name; defaults to the host name.
        #[arg(long)]
        machine: Option<String>,
    },
    /// Edit rules in the linked content checkout.
    #[command(subcommand)]
    Rule(rule::RuleCommand),
    /// Import, scope and update skills in the linked content checkout.
    #[command(subcommand)]
    Skill(skill::SkillCommand),
    /// Configure agents for a registered computer.
    #[command(subcommand)]
    Agent(agent_command::AgentCommand),
    /// Manage clients, disclosure levels and machine assignments.
    #[command(subcommand)]
    Engagement(engagement::EngagementCommand),
    /// Manage machine entries in a content repo.
    #[command(subcommand)]
    Machine(machine_command::MachineCommand),
    /// Connect this computer to shared rules with a guided first sync.
    Connect(connect::Connect),
    /// Link this machine to a content repo.
    Init {
        /// Local checkout of the content repo.
        #[arg(long)]
        content: PathBuf,
        /// This machine's name in the content repo (machines/<name>.toml).
        #[arg(long)]
        machine: String,
        /// Replace an existing configuration.
        #[arg(long)]
        force: bool,
    },
    /// Write the context and skills for every agent on this machine.
    Sync {
        /// Show what would change without writing anything.
        #[arg(long)]
        dry_run: bool,
        /// Also overwrite files that were edited by hand or not written by peerctx.
        #[arg(long)]
        force: bool,
        /// Only the repo or mapped folder of the current directory (for a git hook).
        #[arg(long)]
        here: bool,
    },
    /// Configure and inspect automatic receiving on this machine.
    #[command(subcommand)]
    Autosync(autosync::Autosync),
    /// Review diverged content branches and publish the approved result.
    Resolve {
        /// Print the merge preview as JSON on any platform.
        #[arg(long)]
        preview: bool,
        /// Review in the terminal, including over SSH.
        #[arg(long, conflicts_with = "preview")]
        terminal: bool,
        /// Editor executable for terminal edits, for example nano or vim.
        #[arg(long, requires = "terminal")]
        editor: Option<PathBuf>,
    },
    /// Show which layers are active on this machine and the state of every generated file.
    Status,
    /// Compare rules and skills from the two latest successful full applies.
    Changes,
    /// Explain where the context in the current directory comes from.
    Where,
    /// Create, list and export scopes: context per folder or repo.
    #[command(subcommand)]
    Scope(ScopeCommand),
    /// Code style per language: record choices and generate .editorconfig.
    #[command(subcommand)]
    Stack(StackCommand),
    /// Check the configuration, the content repo and the agents.
    Doctor,
    /// Show what the interview knows per domain, and what to ask next.
    Coverage {
        /// Machine-readable output for the interview skill.
        #[arg(long)]
        json: bool,
    },
    /// Read the coverage maps of the interview.
    #[command(subcommand)]
    Bank(BankCommand),
    /// Record and correct interview answers.
    #[command(subcommand)]
    Answer(AnswerCommand),
    /// Track the progress of the interview.
    #[command(subcommand)]
    Interview(InterviewCommand),
    /// Record what an agent had to guess about you, for the next interview.
    #[command(subcommand)]
    Gap(gaps::GapCommand),
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(code) => code,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<ExitCode> {
    let paths = Paths::from_env()?;
    match cli.command {
        Command::New { dir, machine } => new::run(&dir, machine).map(|()| ExitCode::SUCCESS),
        Command::Connect(command) => command.run(&paths).map(|()| ExitCode::SUCCESS),
        Command::Skill(command) => command.run(&paths).map(|()| ExitCode::SUCCESS),
        Command::Rule(command) => command.run(&paths).map(|()| ExitCode::SUCCESS),
        Command::Agent(command) => command.run(&paths).map(|()| ExitCode::SUCCESS),
        Command::Engagement(command) => command.run(&paths).map(|()| ExitCode::SUCCESS),
        Command::Machine(command) => command.run(&paths).map(|()| ExitCode::SUCCESS),
        Command::Init {
            content,
            machine,
            force,
        } => init(&paths, content, machine, force),
        Command::Sync {
            dry_run,
            force,
            here,
        } => sync(&paths, dry_run, force, here),
        Command::Autosync(command) => autosync::run(&paths, command).map(|()| ExitCode::SUCCESS),
        Command::Resolve {
            preview,
            terminal,
            editor,
        } => {
            conflict::run(&paths, preview, terminal, editor.as_deref()).map(|()| ExitCode::SUCCESS)
        }
        Command::Changes => {
            history::History::load(&paths, &Config::load(&paths)?)?.print_changes();
            Ok(ExitCode::SUCCESS)
        }
        Command::Status => status(&paths),
        Command::Where => where_(&paths),
        Command::Scope(command) => scope_command::run(&paths, command).map(|()| ExitCode::SUCCESS),
        Command::Stack(command) => stack_command::run(&paths, command).map(|()| ExitCode::SUCCESS),
        Command::Doctor => Ok(doctor::run(&paths)),
        Command::Coverage { json } => coverage(&paths, json),
        Command::Bank(command) => interview::bank(command).map(|()| ExitCode::SUCCESS),
        Command::Answer(command) => {
            interview::answer(&Config::load(&paths)?.content, command).map(|()| ExitCode::SUCCESS)
        }
        Command::Gap(command) => {
            gaps::run(&Config::load(&paths)?.content, command).map(|()| ExitCode::SUCCESS)
        }
        Command::Interview(command) => {
            interview::interview(&Config::load(&paths)?.content, command)
                .map(|()| ExitCode::SUCCESS)
        }
    }
}

fn init(paths: &Paths, content: PathBuf, machine: String, force: bool) -> Result<ExitCode> {
    let content = content
        .canonicalize()
        .with_context(|| format!("cannot find {}", content.display()))?;
    Content::load(&content)?.machine(&machine)?;
    let _lock = history::lock(paths, "sync.lock")?;
    Config { content, machine }.save(paths, force)?;
    println!(
        "Wrote {}. Next: `peerctx sync`.",
        paths.config_file.display()
    );
    Ok(ExitCode::SUCCESS)
}

fn sync(paths: &Paths, dry_run: bool, force: bool, here: bool) -> Result<ExitCode> {
    let _lock = if dry_run {
        None
    } else {
        Some(history::lock(paths, "sync.lock")?)
    };
    let config = Config::load(paths)?;
    if !here && !dry_run {
        let mut history = history::History::load(paths, &config)?;
        full_apply(paths, &config, &mut history, force, None)?;
    } else {
        let (_, snapshot) = apply(paths, &config, dry_run, force, here, None)?;
        if here && !dry_run {
            history::History::load(paths, &config)?.record_sites(paths, snapshot)?;
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn full_apply(
    paths: &Paths,
    config: &Config,
    history: &mut history::History,
    force: bool,
    extra_site: Option<&Path>,
) -> Result<()> {
    let recovery = "Run `peerctx status`, correct the reported input or output conflict, then run `peerctx sync`.";
    history.begin(paths, "apply", recovery)?;
    let revision = receive::revision(&config.content);
    match apply(paths, config, false, force, false, extra_site) {
        Ok((digest, snapshot)) => {
            let revision = if receive::revision(&config.content) == revision {
                revision
            } else {
                "checkout changed during apply; revision uncertain".into()
            };
            history.applied(paths, revision, digest, snapshot)
        }
        Err(e) => {
            history.fail(paths, &e, recovery)?;
            Err(e)
        }
    }
}

fn apply(
    paths: &Paths,
    config: &Config,
    dry_run: bool,
    force: bool,
    here: bool,
    extra_site: Option<&Path>,
) -> Result<(String, changes::Snapshot)> {
    let content = Content::load(&config.content)?;
    let plan = if here {
        machine::here(&content, config, paths, &std::env::current_dir()?)?
    } else {
        machine::whole_including(&content, config, paths, extra_site)?
    };
    let Plan { sites, changes, .. } = &plan;

    report::print_changes(changes, &paths.home);
    let conflict = changes.iter().find(|c| c.action == Action::Conflict);
    if dry_run {
        return Ok(Default::default());
    }
    sync::apply(changes, &paths.state_file, &paths.home, force)?;
    for site in sites.iter().filter(|site| {
        !plan.layer.agents.is_empty() && (!site.layers.is_empty() || !site.skills.is_empty())
    }) {
        site.install()?;
    }
    if !force && let Some(conflict) = conflict {
        return Err(sync::SkippedConflict(conflict.path.clone()).into());
    }
    Ok((
        sync::output_digest(changes),
        changes::Snapshot::capture(&plan),
    ))
}

fn status(paths: &Paths) -> Result<ExitCode> {
    let config = Config::load(paths)?;
    history::History::load(paths, &config)?.print();
    if let Err(e) = gaps::status(&config.content) {
        eprintln!("Gap status unavailable: {e:#}");
    }
    let content = Content::load(&config.content)?;
    let plan = machine::whole(&content, &config, paths)?;

    report::print_layer(&plan.layer, &content.root);
    report::print_sites(&plan, &paths.home);
    report::print_changes(&plan.changes, &paths.home);
    Ok(ExitCode::SUCCESS)
}

fn where_(paths: &Paths) -> Result<ExitCode> {
    let config = Config::load(paths)?;
    let content = Content::load(&config.content)?;
    let dir = std::env::current_dir()?;
    let plan = machine::here(&content, &config, paths, &dir)?;
    report::print_where(&plan, &dir, &paths.home);
    Ok(ExitCode::SUCCESS)
}

fn coverage(paths: &Paths, json: bool) -> Result<ExitCode> {
    let content = Content::load(&Config::load(paths)?.content)?;
    let coverage = coverage::compute(&content.root, content.language, &date::today())?;
    if json {
        println!("{}", serde_json::to_string_pretty(&coverage)?);
    } else {
        coverage::print(&coverage);
    }
    Ok(ExitCode::SUCCESS)
}
