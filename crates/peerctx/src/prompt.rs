use std::io::{self, Write};

use anyhow::{Result, ensure};

pub fn prompt(label: &str, default: Option<&str>) -> Result<String> {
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

pub fn confirm(label: &str) -> Result<bool> {
    loop {
        match prompt(label, Some("no"))?.to_ascii_lowercase().as_str() {
            "y" | "yes" => return Ok(true),
            "n" | "no" => return Ok(false),
            _ => println!("Enter yes or no."),
        }
    }
}
