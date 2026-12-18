---
title: Troubleshooting
description: Find the first step that failed when an installation, sync or agent instruction does not look right.
---

## My terminal cannot find peerctx

Open a new terminal on the affected computer and run `peerctx --version`. On macOS or Linux, `command -v peerctx` shows the executable selected by your shell. In PowerShell, use `(Get-Command peerctx.exe).Source`. If the path is missing or points to an old copy, follow the [installation steps for your OS](/install/).

## My chat cannot find the interview

On the computer where the agent runs, check `peerctx status`. If your agent is missing from **Agents**, [enable it for that machine](/guides/connect/#add-an-agent-later). Run `peerctx sync` and check for `peerctx-interview/SKILL.md` under [that agent’s skills directory](/reference/agents/#global-files). For example, for Codex on Windows, run this in PowerShell under the same user account:

```powershell
Test-Path "$HOME/.agents/skills/peerctx-interview/SKILL.md"
```

If it returns `False`, review the sync output for the missing skill or a conflict. If it returns `True`, open a fresh local Codex session and say **“Start the peerctx interview.”** The agent uses the local CLI to record your answers.

## Machine add is an unknown command

Run `peerctx --version`. The command is available from v0.7.0. [Update the CLI](/guides/update/) or use the [machine file example for v0.6.0](/guides/connect/#manual-setup-on-the-existing-computer).

## Sync reports a conflict

An existing instructions file or local edit can make `peerctx sync` skip that file and exit with an error. Other files may already have been written. On the affected computer, run `peerctx sync --dry-run` and look for the path marked `conflict`. [Back up and import the instructions you want to keep](/getting-started/#i-already-have-instructions), then run the preview and sync again. The `--force` option authorizes overwriting conflicting files across that sync.

## Autosync says the commits diverged

In v0.11.0 and later, open `peerctx resolve` on the affected device, or use `peerctx resolve --terminal` over SSH. Review both versions and the outgoing commits before choosing **Save and publish**. See [Resolve diverged commits](/guides/autosync/#resolve-diverged-commits).

## A rule is missing on the other computer

| Where | Check | What to do |
| --- | --- | --- |
| Computer where you edited the rule, in the content repo | `git status --short --branch` | Confirm the intended source file was committed and pushed. Check that the remote repo shows your change. |
| Receiving computer, in the content repo | `git pull --no-rebase --ff-only --no-autostash` | If the pull stops, read the Git error and reconcile the local work before syncing. For scheduled pulls, check the [last run](/guides/autosync/). |
| Receiving computer | `peerctx status` | Check the **Content** path, machine, agents and disclosure level. A file marked `-` is excluded. |
| Receiving computer | `peerctx sync --dry-run`, then `peerctx sync` | Inspect planned writes or conflicts. Check the [file for your agent](/reference/agents/) and start a fresh chat. |
| Receiving computer, in the project repo | `peerctx where` | Check which project scope matches. Use `peerctx sync --here` to apply that scope in this checkout. |

If the rule was saved as an interview answer, ask your assistant to [distill it into instructions](/interview/#distilling) first.

## Doctor reports a missing agent

On the computer that produced the warning, check the agent is installed and its CLI is on your terminal's PATH. Compare it with the `agents` list in the machine file. If you intended to use another assistant, [update that entry](/guides/connect/#add-an-agent-later), then run `peerctx sync` and `peerctx doctor` again.
