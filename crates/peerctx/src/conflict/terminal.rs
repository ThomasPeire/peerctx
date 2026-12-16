use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

use super::{FileConflict, Review};
use crate::prompt::{confirm, prompt};
use anyhow::{Context, Result, ensure};

// Display Git text literally, even if a file contains terminal escape sequences.
fn display(text: &str) -> String {
    text.chars()
        .map(|c| {
            if c.is_control() && !matches!(c, '\n' | '\t') {
                c.escape_default().to_string()
            } else {
                c.to_string()
            }
        })
        .collect()
}

fn edit_file(initial: &str, editor: Option<&Path>) -> Result<String> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("resolution.txt");
    fs::write(&path, initial)?;
    let editor = match editor {
        Some(path) => path.to_owned(),
        None => {
            let default = ["VISUAL", "EDITOR"]
                .into_iter()
                .filter_map(|key| std::env::var(key).ok())
                .find(|value| !value.trim().is_empty())
                .unwrap_or_else(|| if cfg!(windows) { "notepad" } else { "vi" }.into());
            PathBuf::from(prompt(
                "Editor executable (e.g. nano, vim)",
                Some(&default),
            )?)
        }
    };
    let status = Command::new(editor)
        .arg(&path)
        .status()
        .context("Set VISUAL or EDITOR to an editor executable that waits until you finish.")?;
    ensure!(status.success(), "Editor exited before approval.");
    Ok(fs::read_to_string(path)?)
}

fn choose_lines(file: &FileConflict) -> Result<Option<String>> {
    let mut result = String::new();
    for line in &file.lines {
        let text = display(line.text.trim_end_matches(['\r', '\n']));
        let keep = if let (Some(a), Some(b)) = (line.local, line.upstream) {
            println!("  {a}/{b}  {text}");
            true
        } else {
            let (side, number, default) = match line.local {
                Some(n) => ("Device", n, "yes"),
                None => (
                    "Upstream",
                    line.upstream.context("Missing diff line number")?,
                    "no",
                ),
            };
            println!("{side} {number}  {text}");
            loop {
                match prompt("Include this line? (yes/no/close)", Some(default))?
                    .to_lowercase()
                    .as_str()
                {
                    "yes" | "y" => break true,
                    "no" | "n" => break false,
                    "close" => return Ok(None),
                    _ => continue,
                }
            }
        };
        if keep {
            if !result.is_empty() && !result.ends_with('\n') {
                result.push_str(if file.local.contains("\r\n") {
                    "\r\n"
                } else {
                    "\n"
                });
            }
            result.push_str(&line.text);
        }
    }
    Ok(Some(result))
}

pub(super) fn edit(review: &Review, editor: Option<&Path>) -> Result<Option<Vec<String>>> {
    println!(
        "Publishing to {}\nOutgoing local commits:\n{}\n\nChanges relative to upstream (before choices):\n{}",
        display(&review.target),
        display(&review.outgoing),
        display(&review.diff)
    );
    let mut results = Vec::new();
    for file in &review.files {
        println!(
            "\n{}\nCommon base:\n{}\nThis device:\n{}\nUpstream:\n{}",
            display(&file.path),
            display(file.base.as_deref().unwrap_or("(file absent)")),
            display(&file.local),
            display(&file.remote)
        );
        let options = if file.combined.is_some() {
            "local / upstream / combined / lines / edit / close"
        } else {
            "local / upstream / lines / edit / close"
        };
        let mut result = file.combined.as_ref().unwrap_or(&file.local).clone();
        loop {
            let choice = prompt(options, Some("close"))?;
            match choice.as_str() {
                "local" => result.clone_from(&file.local),
                "upstream" => result.clone_from(&file.remote),
                "combined" if let Some(text) = &file.combined => result.clone_from(text),
                "lines" => match choose_lines(file)? {
                    Some(text) => result = text,
                    None => return Ok(None),
                },
                "edit" => result = edit_file(&result, editor)?,
                "close" => return Ok(None),
                _ => continue,
            }
            println!("Result for {}:\n{}", display(&file.path), display(&result));
            if confirm("Use this result?")? {
                break;
            }
        }
        results.push(result);
    }
    Ok(confirm("Save and publish all reviewed changes?")?.then_some(results))
}
