use std::fs;
use std::io::{ErrorKind, Write};
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, ensure};

use super::{Autosync, checked, crontab, peerctx_cron};
use crate::config::Paths;

const TIMER: &str = "peerctx-autosync.timer";
const SERVICE: &str = "peerctx-autosync.service";
const MARK: &str = "# Managed by peerctx autosync enable\n";
const TIMER_BODY: &str = "[Unit]\nDescription=Receive peerctx content every 15 minutes\n[Timer]\nOnCalendar=*:0/15\nPersistent=true\n[Install]\nWantedBy=timers.target\n";

fn systemctl(user: bool, args: &[&str]) -> Result<String> {
    let mut command = Command::new("systemctl");
    if user {
        command.arg("--user");
    }
    checked(command.args(args))
}

fn owned(path: &Path) -> Result<bool> {
    match fs::read_to_string(path) {
        Ok(text) => {
            ensure!(
                text.starts_with(MARK),
                "externally managed file at {}; consult its owner",
                path.display()
            );
            Ok(true)
        }
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e.into()),
    }
}

fn install(path: &Path, body: &str) -> Result<()> {
    // Refuse to replace an unowned unit, including a concurrent installation.
    let mut file = tempfile::NamedTempFile::new_in(path.parent().unwrap())?;
    write!(file, "{MARK}{body}")?;
    if owned(path)? {
        file.persist(path)?;
    } else {
        file.persist_noclobber(path)?;
    }
    Ok(())
}

pub(super) fn manage(paths: &Paths, action: Autosync) -> Result<()> {
    let dir = paths
        .config_file
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("systemd/user");
    let timer = dir.join(TIMER);
    let service = dir.join(SERVICE);
    let has_timer = owned(&timer)?;
    let has_service = owned(&service)?;
    let mut external = Vec::new();
    for user in [false, true] {
        // systemctl exits with 1 when no unit matches a positional pattern.
        let units = systemctl(
            user,
            &[
                "list-unit-files",
                "--no-legend",
                "--no-pager",
                "--type=timer,service",
            ],
        )
        .with_context(|| {
            format!("cannot inspect {} timers; scheduler state is incomplete (external units seen: {:?})",
                if user { "user" } else { "system" }, external)
        })?;
        for line in units.lines() {
            let Some(name) = line.split_whitespace().next() else {
                continue;
            };
            if name != SERVICE && !(name.ends_with(".timer") && name.contains("peerctx")) {
                continue;
            }
            if user && ((name == TIMER && has_timer) || (name == SERVICE && has_service)) {
                let fragment = systemctl(true, &["show", "-p", "FragmentPath", "--value", name])?;
                if Path::new(fragment.trim()) == dir.join(name) {
                    continue;
                }
            }
            external.push(format!("{} {name}", if user { "user" } else { "system" }));
        }
    }
    if crontab()?.is_some_and(|table| table.lines().any(peerctx_cron)) {
        external.push("user crontab".into());
    }
    if !external.is_empty() {
        println!(
            "Externally managed: {}. Ask its owner to run `peerctx autosync run`.",
            external.join(", ")
        );
        if action == Autosync::Enable {
            anyhow::bail!("another peerctx schedule already exists");
        }
        if action == Autosync::Disable && !has_timer && !has_service {
            return Ok(());
        }
        if action == Autosync::Disable
            && external
                .iter()
                .any(|name| name == &format!("user {TIMER}") || name == &format!("user {SERVICE}"))
        {
            anyhow::bail!("unit name in use by an external owner");
        }
    }
    match action {
        Autosync::Status => {
            if has_timer || has_service {
                let status = systemctl(
                    true,
                    &[
                        "show",
                        TIMER,
                        "-p",
                        "ActiveState",
                        "-p",
                        "UnitFileState",
                        "-p",
                        "NextElapseUSecRealtime",
                    ],
                )?;
                println!("Managed user timer: {}", status.trim());
            } else {
                println!("Managed user timer: absent");
            }
        }
        Autosync::Enable => {
            let exe = std::env::current_exe()?;
            let exe = exe.to_str().context("executable path is not UTF-8")?;
            ensure!(!exe.contains(['\n', '\r']), "newline in executable path");
            let exe = exe
                .replace('\\', "\\\\")
                .replace('"', "\\\"")
                .replace('%', "%%")
                .replace('$', "$$");
            fs::create_dir_all(&dir)?;
            install(
                &service,
                &format!(
                    "[Unit]\nDescription=Receive and apply peerctx content\n[Service]\nType=oneshot\nEnvironment=PEERCTX_DESKTOP_NOTICE=1\nExecStart=\"{exe}\" autosync run\n"
                ),
            )?;
            install(&timer, TIMER_BODY)?;
            systemctl(true, &["daemon-reload"])?;
            systemctl(true, &["enable", "--now", TIMER])?;
            println!("Enabled user timer {TIMER} (every 15 minutes).");
        }
        Autosync::Disable if has_timer || has_service => {
            if has_timer {
                systemctl(true, &["disable", "--now", TIMER])?;
                fs::remove_file(timer)?;
            }
            if has_service {
                fs::remove_file(service)?;
            }
            systemctl(true, &["daemon-reload"])?;
            println!("Disabled managed user timer.");
        }
        Autosync::Disable => println!("Managed user timer: absent"),
        Autosync::Run => unreachable!(),
    }
    Ok(())
}
