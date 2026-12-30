---
title: Automatically receive shared changes
description: Enable automatic receiving on one computer and check which rules reached its assistants.
---

On the computer where you edited the rule, commit and push it with a recognizable commit message. [Connect the receiving computer](/guides/connect/) to the same content repo. The receiving account needs Git access to its upstream without a password prompt.

## Set up the receiver

Automatic receiving is available in peerctx v0.8.0 and later. On the receiving computer, run these commands as the account that uses the assistants.

```sh
peerctx autosync status
peerctx autosync run
peerctx autosync enable
```

The first command inspects the scheduler. The second tests one complete receive and apply. The last schedules it every 15 minutes. Use `peerctx autosync status` to check registration and `peerctx autosync disable` to remove the managed job.

| Receiver | Where the job runs |
| --- | --- |
| Linux | The current user's systemd manager, via `peerctx-autosync.timer`. It must be running for the timer to fire. |
| Windows, including WinGet | Task Scheduler, under the current account while signed in. It uses the WinGet executable alias when that alias points to this installation. |
| macOS | The current user's crontab, while the computer is awake. |

In v0.9.0, the Windows task starts the console CLI directly, which can briefly show a window. After upgrading to v0.10.0 or later, run `peerctx autosync enable` once to update an existing managed task. The task runs while you are signed in, and `peerctx autosync status` shows its last exit code.

If another tool manages receiving, keep that job and have its owner change the scheduled command to `peerctx autosync run`. On Linux, peerctx checks system and user timer names containing `peerctx`, including `peerctx-sync.timer`. It also checks the user crontab. On macOS it checks the user crontab and loaded launchd labels. On Windows it checks visible task names and actions. Check custom wrapper jobs with your administrator if their names and commands do not mention peerctx.

## Check what reached this machine

After the next scheduled run, check **`peerctx status`** on the receiving computer. Find the commit message and UTC timestamp beside **Last successful full apply**. **Last successful pull** identifies the upstream commit received. Local commits can put the applied checkout ahead of that revision. The output hash identifies the exact generated file set on this machine, including content from local edits.

Status also lists uncommitted changes and counts commits ahead of the locally known upstream. It works offline. A new installation, an old state file, or a pull performed outside peerctx can leave the pull history unknown. A dry run or a repo-only sync does not establish a full-machine success.

If a run fails, **Latest attempt** gives the phase, reason and recovery action. A pull failure leaves the generated files alone. An apply failure can leave some files updated. Inspect the reported conflict, save any hand edits you want to keep, and retry. Autosync uses a fast-forward pull for the content branch and stops that pull for uncommitted source edits. It never pushes the content branch. Publish your own changes explicitly from the content checkout.

On v0.7.0 and earlier, an existing scheduler can run `git pull --no-rebase --ff-only --no-autostash` in the content checkout, followed by `peerctx sync` only if the pull succeeds. Use that scheduler's last run result until you upgrade.

## Share interview questions

Available since v0.15.0. By default, questions recorded with `peerctx gap add` stay local. To share them, use a **private** Git repo where each participating computer has read and write access to the same upstream. Anyone with repo access can read questions, reasons and their Git history, even after a question is closed. Review existing questions with `peerctx gap list` before enabling sharing.

Run these commands in each linked checkout's user account.

```sh
peerctx gap sync enable
peerctx gap sync run
peerctx gap sync status
```

The first command allows this checkout to share existing and future questions. The second runs the first exchange immediately. After that, every `peerctx autosync run` exchanges questions through the separate `peerctx-gaps` branch. The existing scheduler is sufficient. With no scheduler, use `peerctx gap sync run` to exchange questions manually. Plain `peerctx sync` stays offline.

- Adding or closing a question works offline. Changes wait for the next successful exchange. `peerctx status` shows pending changes and the last successful exchange. Content and gap sync run independently, so check both results after a failure.
- Run `peerctx gap list` on the computer where you answer a question. Use its local number with `peerctx gap close <id>`. The same question can have different numbers on different computers. A closure wins over an older open copy.
- Use `peerctx gap sync disable` to stop sharing from this checkout. Local questions and Git history remain. If the upstream changes, check its destination before enabling sharing again.
- On the first gap write or autosync after upgrading, peerctx imports `interview/gaps.toml` and keeps its numbers. An untracked original moves to a backup named `peerctx-gaps-legacy-*.toml` in the worktree's Git directory. Tracked files remain in place. Upgrade all participating computers before relying on shared closures.

## Resolve diverged commits

Available in v0.11.0 and later. When two devices commit changes and a fast-forward pull stops, the managed job can offer **View conflict** once. You can reopen the review at any time.

| Device | How to open the review |
| --- | --- |
| Windows | In v0.11.0, click the tray notification or run `peerctx resolve`. v0.12.0 opens a **Shared context needs review** window. In v0.13.0 and later, Windows shows a native peerctx notification. Since v0.13.1, the notification shows the **Peerctx** title and green pear icon. Open **View conflict** from the banner or Notification Center (Win+N on Windows 11). Windows notification settings control banners. A successful pull clears the notification. |
| Linux desktop | Choose **View conflict** in the desktop notification or run `peerctx resolve`. Notifications need the graphical user's systemd manager and an action-capable `notify-send` and notification server. |
| macOS | Choose **View conflict** in the peerctx dialog, or run `peerctx resolve` while signed in. **Later** dismisses the dialog. |
| SSH session or headless development server | Run `peerctx resolve --terminal` in your session. Check `peerctx status` to see why receiving stopped. |

On Linux and macOS the window uses Python 3 with Tk. Run `python3 -m tkinter` to check the installation. Use a Python with Tk on the scheduler's PATH for opening the window from an alert. If the desktop or Tk is unavailable, the CLI offers terminal review. Terminal review also works on Windows. The `edit` choice opens the executable named by `VISUAL` or `EDITOR`. The default is `vi` on Unix and Notepad on Windows. Confirm the result and the final publish prompt to send the merge.

In v0.13.0 and later, **Three-way merge** shows one change at a time. This device is on the left, the editable result in the middle, and upstream on the right. Line numbers locate each change in its source file. Highlighted text shows the differences. Independent changes already have a result. For an overlap, choose **Use device**, **Use upstream**, or **Use both** (device first). You can also edit the middle pane and choose **Accept result**. Expand **Common ancestor of this change** to see where both versions started. Move between changes with **Previous change** and **Next change**. Once all files are reviewed, choose **Save and publish**.

In v0.12.0 and later, choose **Select lines** in a file tab to see a numbered diff. Each changed row shows the line number on its side. Local-only lines are red and initially included. Upstream-only lines are green and initially excluded. Toggle rows to assemble the result below. Shared lines appear once. Choose **Edit result** to refine the preview before saving.

Over SSH, choose `lines` for line-by-line selection or `edit` to choose an installed editor. Press Enter to use `VISUAL`, then `EDITOR`, or the platform default. You can also choose the executable for one run:

```sh
peerctx resolve --terminal --editor nano
peerctx resolve --terminal --editor vim
```

Use a name on PATH or a quoted executable path. The editor must wait for you to finish. Closing the editor returns to the preview and publication prompt.

After upgrading an existing **peerctx-managed** Linux or macOS schedule, rerun `peerctx autosync enable` once to enable alerts. An externally managed job can opt in by setting `PEERCTX_DESKTOP_NOTICE=1` for `peerctx autosync run` in the user's graphical session. On a development server you access only over SSH, the existing timer is sufficient.

The window fetches the latest upstream and lists the local commits that would be published. Open a file tab to compare the common base, this device and upstream. Choose a version or edit the result. Git combines independent edits, and peerctx proposes a combined result for rules appended to the same rule list. **Close** leaves both branches alone. **Save and publish** records the reviewed merge, publishes it and applies the shared context on this device. If another device pushes during review, the remote keeps its newer commit and the resolution stays local. Reopen the resolver to review the new changes.

The window handles UTF-8 text conflicts in a clean checkout with Git 2.38 or newer. For a delete/edit conflict, a rename conflict or a binary file, use Git in the content checkout. After resolving a structural conflict with Git, run `peerctx autosync run`. On every platform, `peerctx resolve --preview` prints the review as JSON.

Offline pulls, uncommitted edits and hand-edited generated instructions have separate recovery steps in `peerctx status`. They do not trigger this notification.

## Check other machines

With peerctx v0.9.0 or later, run `peerctx machine list` to see the registered machines, agents, engagements, and last confirmed full apply. The linked machine uses its local sync history when available. Other rows use the reports already present in this checkout, so the table also works offline.

To share a confirmation, run `peerctx machine report` on the reporting computer after a successful full sync. Review, commit and push `machines/<name>.sync.json` in the content repo. The file contains the apply time in UTC, the recorded revision (including any local-change annotation), and the output digest. Other computers receive it with the next pull. Until you commit the report, autosync treats it as a local edit.

Failed or partial runs preserve the previous success. A registration without local history or a shared report shows **unknown**. The report time refers to the apply itself, even when you publish it later.
