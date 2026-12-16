use std::{
    fs,
    io::Write,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
};

use anyhow::{Context, Result, ensure};

use serde::Serialize;

use windows::{
    Data::Xml::Dom::{XmlDocument, XmlElement},
    UI::Notifications::{NotificationSetting, ToastNotification, ToastNotificationManager},
    core::{HRESULT, Interface, init_mta},
};

use super::Review;
use crate::{
    config::{Config, Paths},
    history, publication,
};

const APP_ID: &str = "ThomasPeire.peerctx";
const TOAST_TAG: &str = "context";
const TOAST_GROUP: &str = "sync";

// A newly registered desktop sender may have no settings entry until its first Show.
const SETTING_NOT_FOUND: HRESULT = HRESULT(0x80070490_u32 as i32);

fn check_notification_setting(setting: windows::core::Result<NotificationSetting>) -> Result<()> {
    let setting = match setting {
        Err(error) if error.code() == SETTING_NOT_FOUND => return Ok(()),
        result => result.context("Windows could not read notification settings for peerctx")?,
    };
    let reason = match setting {
        NotificationSetting::Enabled => return Ok(()),
        NotificationSetting::DisabledForApplication => "disabled for peerctx",
        NotificationSetting::DisabledForUser => "disabled for this user",
        NotificationSetting::DisabledByGroupPolicy => "disabled by group policy",
        NotificationSetting::DisabledByManifest => "disabled by the app manifest",
        _ => "unavailable",
    };
    anyhow::bail!("Windows notifications are {reason}. Check notification settings.")
}

// The same pear that Peerhub uses for its notifications. Keep it available to
// Notification Center after the scheduled process has exited.
const ICON: &[u8] = include_bytes!("notification-pear.png");
const ICON_NAME: &str = "notification-pear.png";

fn install_icon(path: &Path) -> Result<()> {
    match fs::read(path) {
        Ok(existing) => {
            ensure!(
                existing == ICON,
                "A different file exists at {}",
                path.display()
            );
            return Ok(());
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
        Err(e) => return Err(e.into()),
    }
    let mut temp =
        tempfile::NamedTempFile::new_in(path.parent().context("missing icon directory")?)?;
    temp.write_all(ICON)?;
    temp.persist_noclobber(path)?;
    Ok(())
}

fn submit_toast(icon_uri: &str) -> Result<()> {
    init_mta()?;
    let notifier = ToastNotificationManager::CreateToastNotifierWithId(&APP_ID.into())
        .context("Could not open the peerctx notification channel")?;
    check_notification_setting(notifier.Setting())?;
    let xml = XmlDocument::new()?;
    xml.LoadXml(&include_str!("toast.xml").into())?;
    let image: XmlElement = xml
        .SelectSingleNode(&"/toast/visual/binding/image".into())?
        .cast()?;
    image.SetAttribute(&"src".into(), &icon_uri.into())?;
    let toast = ToastNotification::CreateToastNotification(&xml)?;
    toast.SetTag(&TOAST_TAG.into())?;
    toast.SetGroup(&TOAST_GROUP.into())?;
    notifier
        .Show(&toast)
        .context("Windows could not submit the peerctx conflict notification")
}

fn powershell(script: &str) -> Result<Command> {
    let root = std::env::var_os("SystemRoot").context("Missing Windows system directory")?;
    let mut command =
        Command::new(PathBuf::from(root).join(r"System32\WindowsPowerShell\v1.0\powershell.exe"));
    command
        .creation_flags(0x08000000) // CREATE_NO_WINDOW
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-STA",
            "-Command",
            "& ([ScriptBlock]::Create($env:PEERCTX_WINDOW_SCRIPT))",
        ])
        .env("PEERCTX_WINDOW_SCRIPT", script);
    Ok(command)
}

pub(super) fn edit(review: &Review) -> Result<Option<Vec<String>>> {
    let dir = tempfile::tempdir()?;
    let input = dir.path().join("preview.json");
    let output = dir.path().join("approved.json");
    history::save_json(&input, review)?;
    let process = powershell(include_str!("editor.ps1"))?
        .env("PEERCTX_REVIEW", &input)
        .env("PEERCTX_APPROVED", &output)
        .output()?;
    ensure!(
        process.status.success(),
        "Could not open the Windows conflict window: {}",
        String::from_utf8_lossy(&process.stderr)
    );
    if !output.try_exists()? {
        return Ok(None);
    }
    Ok(Some(serde_json::from_slice(&fs::read(output)?)?))
}

// Distinguish Notification Center submissions from both older marker formats.
#[derive(Serialize)]
struct Notification {
    channel: &'static str,
    content: PathBuf,
    machine: String,
    branch: String,
}

pub fn notify(paths: &Paths, config: &Config) -> Result<()> {
    let Some(exe) = std::env::var_os("PEERCTX_AUTOSYNC_EXE") else {
        return Ok(());
    };
    let marker = paths
        .state_file
        .with_file_name("conflict-notification.json");
    let branch = publication::git(&config.content, &["symbolic-ref", "HEAD"])?;
    let episode = Notification {
        channel: "windows-toast",
        content: config.content.clone(),
        machine: config.machine.clone(),
        branch,
    };
    let notification = serde_json::to_value(&episode)?;
    if fs::read(&marker)
        .ok()
        .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
        == Some(notification)
    {
        return Ok(());
    }
    // The launcher sets this variable to the executable it actually started.
    let exe = PathBuf::from(exe);
    ensure!(
        exe.canonicalize()? == std::env::current_exe()?.canonicalize()?,
        "Scheduled executable changed"
    );
    let icon = paths.state_file.with_file_name(ICON_NAME);
    install_icon(&icon)?;
    let registration = powershell(include_str!("notify.ps1"))?
        .env("PEERCTX_RESOLVER_EXE", &exe)
        .env("PEERCTX_TOAST_ICON", &icon)
        .env("PEERCTX_TOAST_MODE", "register")
        .env("PEERCTX_TOAST_ID", APP_ID)
        .output()
        .context("Could not register Windows notifications")?;
    ensure!(
        registration.status.success(),
        "Could not register the peerctx notification identity: {}",
        String::from_utf8_lossy(&registration.stderr).trim()
    );
    let icon_uri = std::str::from_utf8(&registration.stdout)?.trim();
    submit_toast(icon_uri)?;
    history::save_json(&marker, &episode)
}

pub fn clear(paths: &Paths) {
    let marker = paths
        .state_file
        .with_file_name("conflict-notification.json");
    if marker.is_file() {
        let removed = init_mta()
            .and_then(|_| ToastNotificationManager::History())
            .and_then(|history| {
                history.RemoveGroupedTagWithId(
                    &TOAST_TAG.into(),
                    &TOAST_GROUP.into(),
                    &APP_ID.into(),
                )
            });
        if removed.is_ok() {
            let _ = fs::remove_file(marker);
        }
    }
}

pub fn unregister() -> Result<()> {
    let paths = Paths::from_env()?;
    clear(&paths);
    let status = powershell(include_str!("notify.ps1"))?
        .env("PEERCTX_TOAST_MODE", "unregister")
        .env("PEERCTX_TOAST_ID", APP_ID)
        .output()?;
    ensure!(
        status.status.success(),
        "Could not remove notification registration: {}",
        String::from_utf8_lossy(&status.stderr).trim()
    );
    let icon = paths.state_file.with_file_name(ICON_NAME);
    if fs::read(&icon).is_ok_and(|bytes| bytes == ICON) {
        fs::remove_file(icon)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::core::Error;

    #[test]
    fn first_submission_can_proceed_before_windows_has_a_settings_entry() {
        assert!(check_notification_setting(Err(Error::from_hresult(SETTING_NOT_FOUND))).is_ok());
        assert!(check_notification_setting(Ok(NotificationSetting::Enabled)).is_ok());
        assert!(
            check_notification_setting(Ok(NotificationSetting::DisabledByGroupPolicy)).is_err()
        );
        let access_denied = HRESULT(0x80070005_u32 as i32);
        let error =
            check_notification_setting(Err(Error::from_hresult(access_denied))).unwrap_err();
        assert_eq!(error.downcast_ref::<Error>().unwrap().code(), access_denied);
    }
}
