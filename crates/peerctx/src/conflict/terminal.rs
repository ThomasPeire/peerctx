use std::{fs, process::Command};

use super::Review;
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

fn edit_file(initial: &str) -> Result<String> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("resolution.txt");
    fs::write(&path, initial)?;
    let editor = std::env::var_os("VISUAL")
        .or_else(|| std::env::var_os("EDITOR"))
        .unwrap_or_else(|| if cfg!(windows) { "notepad" } else { "vi" }.into());
    let status = Command::new(editor)
        .arg(&path)
        .status()
        .context("Set VISUAL or EDITOR to an editor executable that waits until you finish.")?;
    ensure!(status.success(), "Editor exited before approval.");
    Ok(fs::read_to_string(path)?)
}

pub(super) fn edit(review: &Review) -> Result<Option<Vec<String>>> {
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
            "local / upstream / combined / edit / close"
        } else {
            "local / upstream / edit / close"
        };
        let mut result = file.combined.as_ref().unwrap_or(&file.local).clone();
        loop {
            let choice = prompt(options, Some("close"))?;
            match choice.as_str() {
                "local" => result.clone_from(&file.local),
                "upstream" => result.clone_from(&file.remote),
                "combined" if let Some(text) = &file.combined => result.clone_from(text),
                "edit" => result = edit_file(&result)?,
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
