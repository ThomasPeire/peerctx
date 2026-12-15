---
title: Automatically receive shared changes
description: Enable automatic receiving on one computer and check which rules reached its assistants.
---

On **machine-01**, commit and push the source rule with a recognizable commit message. On **machine-02**, link a checkout of the same repo with `peerctx init`. The receiving account needs Git access to its upstream without a password prompt.

## Set up the receiver

These commands require a build with `peerctx autosync --help` (after v0.7.0). Run them as the account that uses the assistants.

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

If another tool manages receiving, keep that job and have its owner change the scheduled command to `peerctx autosync run`. On Linux, peerctx checks system and user timer names containing `peerctx`, including `peerctx-sync.timer`. It also checks the user crontab. On macOS it checks the user crontab and loaded launchd labels. On Windows it checks visible task names and actions. Check custom wrapper jobs with your administrator if their names and commands do not mention peerctx.

## Check what reached this machine

After the next scheduled run on **machine-02**, run **`peerctx status`**. Find the commit message and UTC timestamp beside **Last successful full apply**. **Last successful pull** identifies the upstream commit received. Local commits can put the applied checkout ahead of that revision. The output hash identifies the exact generated file set on this machine, including content from local edits.

Status also lists uncommitted changes and counts commits ahead of the locally known upstream. It works offline. A new installation, an old state file, or a pull performed outside peerctx can leave the pull history unknown. A dry run or a repo-only sync does not establish a full-machine success.

If a run fails, **Latest attempt** gives the phase, reason and recovery action. A pull failure leaves the generated files alone. An apply failure can leave some files updated. Inspect the reported conflict, save any hand edits you want to keep, and retry. Automatic receiving uses a fast-forward pull, stops for uncommitted source edits, and never pushes. Publish your own changes explicitly from the content checkout.

On v0.7.0 and earlier, an existing scheduler can run `git pull --no-rebase --ff-only --no-autostash` in the content checkout, followed by `peerctx sync` only if the pull succeeds. Use that scheduler's last run result until you upgrade.
