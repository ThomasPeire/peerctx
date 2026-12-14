//! Human-readable output for `status`, `sync`, `where` and `doctor`.

use std::path::Path;

use crate::layers::{GlobalLayer, LINE_BUDGET};
use crate::machine::Plan;
use crate::scopes::{self, Hook, Place, Site};
use crate::sync::{Action, Change};

pub fn print_layer(layer: &GlobalLayer, content_root: &Path) {
    println!("Content      {}", content_root.display());
    println!("Machine      {}", layer.machine);
    println!("Engagements  {}", layer.engagements.join(", "));
    println!(
        "Level        {} (strictest engagement on this machine)",
        layer.level
    );
    println!("Agents       {}", join(layer.agents));
    println!();
    println!("Global context");
    for file in &layer.included {
        println!("  + {:<32} {}", file.name, file.sensitivity);
    }
    for file in &layer.excluded {
        println!(
            "  - {:<32} {} (above {})",
            file.name, file.sensitivity, layer.level
        );
    }
    if layer.machine_notes.is_some() {
        println!("  + machines/{}.md", layer.machine);
    }
    let lines = layer.document().lines().count();
    let budget = if lines > LINE_BUDGET {
        "  over budget"
    } else {
        ""
    };
    println!("  {lines} lines (budget {LINE_BUDGET}){budget}");
    if !layer.profile_included.is_empty() || !layer.profile_excluded.is_empty() {
        println!(
            "Profile (read on demand, from {})",
            layer.profile_dir.display()
        );
        for file in &layer.profile_included {
            println!("  + {:<32} {}", file.name, file.sensitivity);
        }
        for file in &layer.profile_excluded {
            println!(
                "  - {:<32} {} (above {})",
                file.name, file.sensitivity, layer.level
            );
        }
    }
    if !layer.skills.is_empty() {
        let names: Vec<&str> = layer.skills.iter().map(|s| s.name.as_str()).collect();
        println!("Skills       {}", names.join(", "));
    }
}

pub fn print_sites(plan: &Plan, home: &Path) {
    if plan.sites.is_empty() && plan.scopes.missing_folders.is_empty() {
        return;
    }
    println!("Scopes");
    for site in &plan.sites {
        println!(
            "  {:<7} {:<40} {}",
            site.kind(),
            tilde(&site.path, home),
            describe(site)
        );
    }
    for (name, path) in &plan.scopes.missing_folders {
        println!("  folder  {:<40} {name}: missing", tilde(path, home));
    }
}

/// `scope peerhub, folder shop, engagement self` for the parts that apply.
fn describe(site: &Site) -> String {
    let mut parts = Vec::new();
    if let Some(scope) = site.scope {
        parts.push(format!("scope {scope}"));
    }
    if let Some(folder) = site.folder {
        parts.push(format!("folder {folder}"));
    }
    parts.push(format!("engagement {}", site.engagement));
    if !site.stacks.is_empty() {
        parts.push(format!("stacks {}", site.stacks.join(", ")));
    }
    parts.join(", ")
}

pub fn print_where(plan: &Plan, dir: &Path, home: &Path) {
    let Some(site) = plan.sites.first() else {
        println!("Here         {}", tilde(dir, home));
        println!();
        println!("No scope applies here: the agents see only the global layer.");
        println!();
        println!("Layers");
        print_global_sources(plan);
        return;
    };
    println!("Here         {} ({})", tilde(&site.path, home), site.kind());
    if let Place::Repo(repo) = &site.place {
        let remotes = if repo.remotes.is_empty() {
            "(none)".to_string()
        } else {
            repo.remotes.join(", ")
        };
        println!("Remotes      {remotes}");
        let hook = match scopes::hook(repo) {
            Ok(Hook::Installed) => "post-checkout runs `peerctx sync --here`",
            Ok(Hook::Missing) => "not yet: `peerctx sync` installs it",
            Ok(Hook::Own) => "the repo has its own post-checkout; left alone",
            Ok(Hook::Elsewhere) => "core.hooksPath is set; left alone",
            Err(_) => "unknown",
        };
        println!("Hook         {hook}");
    }
    println!("Scope        {}", describe(site));
    println!();
    println!("Layers, most specific first");
    if matches!(site.place, Place::Repo(_)) {
        for team in ["AGENTS.md", "CLAUDE.md"] {
            if site.path.join(team).exists() {
                println!("  {:<40} team file of the repo, wins", team);
            }
        }
    }
    for layer in &site.layers {
        let note = if site.covered.contains(&layer.source) {
            "for Claude via the folder's CLAUDE.md"
        } else {
            ""
        };
        println!("  {:<40} {note}", layer.source);
    }
    if site.layers.is_empty() {
        println!("  (the scopes here have no context.md yet)");
    }
    print_global_sources(plan);
    print_changes(&plan.changes, home);
}

fn print_global_sources(plan: &Plan) {
    if plan.layer.machine_notes.is_some() {
        println!(
            "  {:<40} global",
            format!("machines/{}.md", plan.layer.machine)
        );
    }
    for file in &plan.layer.included {
        println!("  {:<40} global", file.name);
    }
}

pub fn print_changes(changes: &[Change], home: &Path) {
    println!();
    println!("Files");
    if changes.is_empty() {
        println!("  (none)");
    }
    for change in changes {
        println!(
            "  {:<12} {}",
            label(change.action),
            tilde(&change.path, home)
        );
    }
}

pub fn label(action: Action) -> &'static str {
    match action {
        Action::UpToDate => "up to date",
        Action::Create => "create",
        Action::Update => "update",
        Action::Remove => "remove",
        Action::Conflict => "conflict",
        Action::Release => "release",
    }
}

pub fn tilde(path: &Path, home: &Path) -> String {
    match path.strip_prefix(home) {
        Ok(relative) => format!("~/{}", relative.display()),
        Err(_) => path.display().to_string(),
    }
}

fn join<T: std::fmt::Display>(items: &[T]) -> String {
    items
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}
