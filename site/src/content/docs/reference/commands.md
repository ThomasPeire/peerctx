---
title: Commands
description: Every command of the peerctx CLI.
sidebar:
  order: 2
---

## Setup and sync

| Command | Does |
| --- | --- |
| `peerctx new <dir> [--machine <name>]` | Creates a content repo to start from |
| `peerctx machine add <name> --engagement <name> --agent <agent> [--content <dir>]` | **Since v0.7.0**. On v0.6.0 use the [machine file](/guides/connect/). Creates a machine entry in the content repo (default: current directory). Repeat either flag for multiple engagements or agents. |
| `peerctx rule add "<rule>" [--target global\|machine\|project] [--sensitivity <level>]` | Review the destination and additions before saving to the content checkout (since v0.9.0). See [adding a rule](/guides/project-rule/#add-a-rule-from-the-terminal). |
| `peerctx rule publishing [auto\|local\|ask]` | Show or change how approved rules are published from the linked checkout (since v0.10.0). See [automatic rule publishing](/guides/project-rule/#publish-approved-rules-automatically). |
| `peerctx skill add [source] [--target TARGET] [--path DIR] [--ref REF]` | Preview a local or GitHub skill and choose where it applies. See [Import a skill](/reference/content-repo/#import-a-skill). |
| `peerctx skill update NAME [--ref REF]` | Review a GitHub skill against its saved revision before accepting the changes. |
| `peerctx skill publishing [ask\|local\|auto]` | Inspect or change the publishing choice for approved skills in this checkout. |
| `peerctx skill list [--here]` | Inspect managed skills on this machine or in the current workspace, including source, scope, revision and local file state. |
| `peerctx changes` | Compare rule text and skill revisions between the last two successful full applies on this machine. |
| `peerctx machine list` | List registered machines, agents, engagements and the last confirmed full apply (since v0.9.0). |
| `peerctx machine report` | Write the local confirmation to a file for explicit sharing (since v0.9.0). See [machine reports](/guides/autosync/#check-other-machines). |
| `peerctx connect [--content <dir>] [--clone <URL>] [--machine <name>]` | Guided checkout, machine registration, conflict preview and first sync (since v0.9.0). See [Connect a computer](/guides/connect/#guided-setup-on-the-new-computer). |
| `peerctx init --content <dir> --machine <name> [--force]` | Links this machine to a content repo |
| `peerctx sync [--dry-run] [--force]` | Writes instructions, skills, profile and scope files for every agent on the machine. A conflict is skipped and exits with 1 |
| `peerctx sync --here` | Only the repo or mapped folder of the current directory |
| `peerctx autosync enable/status/disable` | Register, inspect or remove automatic receiving on this device (since v0.8.0). See [Automatic receiving](/guides/autosync/). |
| `peerctx resolve` / `--terminal` / `--preview` | Since v0.11.0. [Review diverged commits](/guides/autosync/#resolve-diverged-commits) in a desktop window or the terminal, or print the review as JSON. In v0.12.0 and later, select individual lines or use `--terminal --editor nano`. Since v0.13.0, the desktop editor highlights changes side by side with an editable merge result. |
| `peerctx autosync run` | Exchange interview questions if enabled, then pull and apply content updates |
| `peerctx status` | Last successful pull and full apply, latest failure and recovery, local Git changes, machine, engagements, level, what is included or left out, scopes, and the state of every file |
| `peerctx where` | Which layers apply in the current directory, from which file, and the state of the hook |
| `peerctx doctor` | Checks configuration, content repo, agents, mapped folders, generated stack files and every file. Exits with 1 on a failure |

## Agents

Available since v0.14.0. [Manage agents on a registered computer](/guides/connect/#add-an-agent-later). Use `claude`, `codex` or `antigravity`, or omit the agent name to choose interactively.

| Command | Action |
| --- | --- |
| `peerctx agent list [--machine NAME]` | Show configured agents and local detection. Detection on another computer is unknown. |
| `peerctx agent add [agent] [--machine NAME] [--dry-run]` | Enable instructions and skills. Install the application separately. |
| `peerctx agent remove [agent] [--machine NAME] [--dry-run]` | Disable an agent and keep hand edits and files needed by other agents. |

Confirming a local change runs a full sync. A change for another computer only updates its machine file in the checkout. Publish it through Git.

## Engagements

Available since v0.14.0. [Manage clients and review privacy changes](/guides/consultant/#manage-engagements-from-the-cli) in the linked checkout. Save locally, then sync to apply.

| Command | Action |
| --- | --- |
| `peerctx engagement list` | Show disclosure levels, computers, scopes and targeted skills. |
| `peerctx engagement add [name] [--disclosure LEVEL]` | Create an engagement. Omit the arguments for guided setup. |
| `peerctx engagement edit <name> [--disclosure LEVEL]` | Choose public, professional or private. Use `--context "text"` instead to replace project instructions. |
| `peerctx engagement assign <name> [--machine NAME] [--detach]` | Add or detach an engagement on this or another registered computer. |
| `peerctx engagement remove <name>` | Delete an unused engagement after reviewing its files. |

## Scopes and stacks

| Command | Does |
| --- | --- |
| `peerctx scope new <name> --folder <path> \| --repo [--engagement …] [--parent …]` | Creates a scope |
| `peerctx scope list` | Every scope and where it applies on this machine |
| `peerctx scope export <name>` | A proposal for a repo's committed `AGENTS.md` |
| `peerctx stack list` | Stacks, picks, principles, and the scopes that use them |
| `peerctx stack choices <stack> [--json]` | The choices of a style bank and the current picks |
| `peerctx stack choose <stack> <choice> <option>` | Records a pick and regenerates the stack's file |
| `peerctx stack build <stack>` | Regenerates the stack's file |
| `peerctx stack copy <stack> [--force]` | Copies the stack's files into the current repo |

## Interview

These commands are what the skills use; you rarely need them yourself.

| Command | Does |
| --- | --- |
| `peerctx coverage [--json]` | What is known per domain, the gaps, and the next domain |
| `peerctx bank list`, `bank show <domain>` | The domains and their coverage maps |
| `peerctx answer add <domain> --question … --answer … [--fact …] [--thread …] [--sensitivity …]` | Records an answer |
| `peerctx answer amend <domain> <id> …` | Corrects an answer |
| `peerctx answer list <domain> [--stale]` | The answers of a domain, or only the old ones |
| `peerctx answer confirm <domain> <id>…` | Marks answers as still true today |
| `peerctx answer export` | Every answer as JSON, with whether a file cites it |
| `peerctx interview set <domain> [--status …] [--depth …] [--open …] [--close …] [--note …]` | Updates a domain's progress |
| `peerctx gap add <domain> --question … [--why …]`, `gap list`, `gap close <id>…` | What agents had to guess |
| `peerctx gap sync enable`, `run`, `status`, `disable` | Since v0.15.0. [Share questions and closures](/guides/autosync/#share-interview-questions) with other computers |
