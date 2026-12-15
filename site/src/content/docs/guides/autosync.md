---
title: Automatically receive shared changes
description: Schedule a pull and sync on the receiving computer and check when it last worked.
---

**On machine-01**, commit and push the source rules you want to share. **On machine-02**, the scheduled job below fetches those commits and runs `peerctx sync` only after a successful pull. It runs as the user who uses the assistants. You still decide when to publish local edits.

## Check the receiving computer

Installing peerctx leaves scheduling up to you. Before adding a job, check for one already managed by you or your administrator. On Linux, check both `systemctl list-timers --all peerctx-sync.timer` and `systemctl --user list-timers --all peerctx-sync.timer`. On macOS, check `crontab -l` and any managed LaunchAgents. On Windows, search Task Scheduler for peerctx.

On **machine-02**, open the linked content repo and run:

```sh
git pull --no-rebase --ff-only --no-autostash
peerctx sync
```

Continue when both succeed. The scheduled job needs read access to the private remote without a password prompt. If Git needs attention, leave the local edits in place and resolve the pull in that checkout.

## Linux or macOS with cron

Use this option if the computer has a running cron service and no existing sync job. In the linked repo, run `pwd`, `command -v git` and `command -v peerctx`. Note the absolute paths. Create `~/peerctx-receive.sh` with the following contents, replacing the three example paths.

```sh
#!/bin/sh
set -eu
cd "/absolute/path/to/my-context"
"/absolute/path/to/git" pull --no-rebase --ff-only --no-autostash
"/absolute/path/to/peerctx" sync
date -u '+Last successful sync: %Y-%m-%d %H:%M UTC'
```

Run `sh "$HOME/peerctx-receive.sh"` once. Open `crontab -e` and add this line to your existing entries:

```cron
*/15 * * * * /bin/sh "$HOME/peerctx-receive.sh" >> "$HOME/peerctx-sync.log" 2>&1
```

After the next quarter hour, run `tail -n 10 "$HOME/peerctx-sync.log"`. A success timestamp confirms both steps finished. If your Linux machine already uses a system timer named `peerctx-sync.timer`, check its output with `journalctl -u peerctx-sync.service -n 20`. For a user timer add `--user` to that command.

## Windows Task Scheduler

On **machine-02**, run `(Get-Command git.exe).Source` and `(Get-Command peerctx.exe).Source` in PowerShell. Save the following as `peerctx-receive.ps1` in your user folder, using your own absolute paths.

```powershell
$ErrorActionPreference = 'Stop'
Set-Location 'C:\absolute\path\to\my-context'
& 'C:\absolute\path\to\git.exe' pull --no-rebase --ff-only --no-autostash
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
& 'C:\absolute\path\to\peerctx.exe' sync
exit $LASTEXITCODE
```

1. Run the script once in PowerShell. In Task Scheduler, choose **Create Task**, select your account and **Run only when user is logged on**.
2. Add a daily trigger that repeats every 15 minutes for one day.
3. Add a **Start a program** action for `powershell.exe`. Use the arguments `-NoProfile -NonInteractive -File "C:\Users\YOUR-NAME\peerctx-receive.ps1"`, replacing the path with yours.
4. Choose **Run** and refresh the task. Check **Last Run Time** and **Last Run Result**. A result of `0x0` means both commands completed. If it fails, run the script interactively under the same account to see which command failed.

## Verify a scheduled change

On **machine-01**, publish one recognizable rule. After the next scheduled run on **machine-02**, open the generated instructions for the chosen agent and find that rule. Open a new chat. If it is missing, follow [A rule is missing on the other computer](/peerctx/troubleshooting/#a-rule-is-missing-on-the-other-computer).
