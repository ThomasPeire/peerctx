use std::io::Write;
use std::process::Command;

use super::{Autosync, checked, crontab, peerctx_cron};
use anyhow::{Context, Result, ensure};

const MARK: &str = " # peerctx-managed-autosync";

pub(super) fn manage(action: Autosync) -> Result<()> {
    let table = crontab()?.context("crontab is unavailable")?;
    let managed = table.lines().filter(|l| l.ends_with(MARK)).count();
    let launch = checked(Command::new("launchctl").arg("list"))?;
    let external = table.lines().any(|l| !l.ends_with(MARK) && peerctx_cron(l))
        || launch.lines().any(|l| l.to_lowercase().contains("peerctx"));
    if external {
        println!(
            "External peerctx cron job or LaunchAgent found. Ask its owner to run `peerctx autosync run`."
        );
        ensure!(
            action != Autosync::Enable,
            "another peerctx schedule already exists"
        );
    }
    if action == Autosync::Status {
        println!("Managed crontab entries: {managed}");
        return Ok(());
    }
    if action == Autosync::Disable && managed == 0 {
        println!("Managed crontab entry: absent");
        return Ok(());
    }
    let mut next: String = table
        .split_inclusive('\n')
        .filter(|l| !l.trim_end_matches('\n').ends_with(MARK))
        .collect();
    if action == Autosync::Enable {
        let path = std::env::current_exe()?;
        let path = path.to_str().context("executable path is not UTF-8")?;
        ensure!(
            !path.contains(['%', '\n', '\r']),
            "cron cannot run this executable path"
        );
        if !next.is_empty() && !next.ends_with('\n') {
            next.push('\n');
        }
        next.push_str(&format!(
            "*/15 * * * * PEERCTX_DESKTOP_NOTICE=1 '{}' autosync run{MARK}\n",
            path.replace('\'', "'\\''")
        ));
    }
    if next != table {
        let mut file = tempfile::NamedTempFile::new()?;
        file.write_all(next.as_bytes())?;
        ensure!(
            crontab()?.as_deref() == Some(&table),
            "crontab changed; retry"
        );
        checked(Command::new("crontab").arg(file.path()))?;
    }
    println!(
        "Managed crontab entry: {}",
        if action == Autosync::Enable {
            "enabled (every 15 minutes)"
        } else {
            "removed"
        }
    );
    Ok(())
}
