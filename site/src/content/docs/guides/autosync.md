---
title: Automatically receive shared changes
description: Enable automatic receiving on one computer and check which rules reached its assistants.
---

On **machine-01**, commit and push the source rule with a recognizable commit message. On **machine-02**, link a checkout of the same repo with `peerctx init`. The receiving account needs Git access to its upstream without a password prompt.

## Set up the receiver

Automatic receiving is available in peerctx v0.8.0 and later. Run them as the account that uses the assistants.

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

After the next scheduled run on **machine-02**, run **`peerctx status`**. Find the commit message and UTC timestamp beside **Last successful full apply**. **Last successful pull** identifies the upstream commit received. Local commits can put the applied checkout ahead of that revision. The output hash identifies the exact generated file set on this machine, including content from local edits.

Status also lists uncommitted changes and counts commits ahead of the locally known upstream. It works offline. A new installation, an old state file, or a pull performed outside peerctx can leave the pull history unknown. A dry run or a repo-only sync does not establish a full-machine success.

If a run fails, **Latest attempt** gives the phase, reason and recovery action. A pull failure leaves the generated files alone. An apply failure can leave some files updated. Inspect the reported conflict, save any hand edits you want to keep, and retry. Automatic receiving uses a fast-forward pull, stops for uncommitted source edits, and never pushes. Publish your own changes explicitly from the content checkout.

On v0.7.0 and earlier, an existing scheduler can run `git pull --no-rebase --ff-only --no-autostash` in the content checkout, followed by `peerctx sync` only if the pull succeeds. Use that scheduler's last run result until you upgrade.

## Resolve diverged commits

Available after v0.10.0. When both devices have committed changes and a fast-forward pull stops, the managed Windows task shows a notification once. Click it or choose **View conflict** from the peerctx tray icon. The icon is available for two minutes. If you dismissed the notification or Windows silenced it, run:

```sh
peerctx resolve
```

The window fetches the latest upstream and lists the local commits that would be published. Open a file tab to compare the common base, this device and upstream. Choose a version or edit the result. Git combines independent edits, and peerctx proposes a combined result for rules appended to the same rule list. **Close** leaves both branches alone. **Save and publish** records the reviewed merge, publishes it and applies the shared context on this device. If another device pushes during review, the remote keeps its newer commit and the resolution stays local. Reopen the resolver to review the new changes.

The window handles UTF-8 text conflicts in a clean checkout with Git 2.38 or newer. For a delete/edit conflict, a rename conflict or a binary file, use Git in the content checkout. On Linux and macOS, `peerctx resolve --preview` prints the same review data for supported conflicts. Complete the merge with Git and run `peerctx autosync run` afterward.

Offline pulls, uncommitted edits and hand-edited generated instructions have separate recovery steps in `peerctx status`. They do not trigger this notification.

## Check other machines

With peerctx v0.9.0 or later, run `peerctx machine list` to see the registered machines, agents, engagements, and last confirmed full apply. The linked machine uses its local sync history when available. Other rows use the reports already present in this checkout, so the table also works offline.

To share a confirmation, run `peerctx machine report` on the reporting computer after a successful full sync. Review, commit and push `machines/<name>.sync.json` in the content repo. The file contains the apply time in UTC, the recorded revision (including any local-change annotation), and the output digest. Other computers receive it with the next pull. Until you commit the report, autosync treats it as a local edit.

Failed or partial runs preserve the previous success. A registration without local history or a shared report shows **unknown**. The report time refers to the apply itself, even when you publish it later.
