//! Human-readable output for `status`, `sync` and `doctor`.

use std::path::Path;

use crate::layers::{GlobalLayer, LINE_BUDGET};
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
