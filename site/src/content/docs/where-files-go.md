---
title: Where files go
description: Follow one rule and one skill from a private Git repo to the files your agents read on Windows, Linux and macOS.
---

**Git brings the source files to each computer. On that computer, peerctx generates the files each agent reads.** You choose where to keep the clone. The agent determines the destination paths.

## Follow one rule and one skill

Suppose you use Codex on a Windows laptop. Your private repo is called `my-context`. In [`peerctx connect`](/guides/connect/), choose a clone folder such as `P:\repos\my-context`, name this computer `laptop` and select Codex. peerctx remembers the folder and machine name locally.

```text
Private Git remote (my-context)
  │ clone once, then pull updates
  ▼
P:\repos\my-context\
  machines\laptop.toml           selects Codex and your engagements
  context\20-working-with-me.md  contains your review rule
  skills\review\SKILL.md         describes a review workflow
  │ peerctx sync
  ▼
C:\Users\Alex\
  .codex\AGENTS.md               includes your rule alongside other instructions
  .agents\skills\review\SKILL.md contains the review workflow
```

The same checkout can serve another computer. For example, with Claude Code on Linux, the same rule goes into `/home/alex/.claude/CLAUDE.md` and the skill goes into `/home/alex/.claude/skills/review/SKILL.md`. You only need to maintain the originals in `my-context`.

## How sync chooses the files

1. Read `machines/laptop.toml` in the linked checkout. Its `agents` list selects destinations. Its `engagements` list determines the strictest disclosure level. For example, a professional engagement keeps private context and profile files out of the generated output. [The clone still contains the source.](/guides/work-laptop/)
2. Combine the allowed `context/*.md` files and optional `machines/laptop.md` notes into one instructions file per agent. Write allowed profile files under `~/.peerctx/profile/` and link to them from the instructions.
3. Copy each applicable global or machine skill, including its supporting files, into each agent's skills directory. A project skill goes inside the matching workspace.
4. Compare the planned files with the last versions peerctx wrote. A changed or unfamiliar file can cause a [conflict](/troubleshooting/). Review it before replacing anything.

Here `~` means your home folder, typically `C:\Users\Alex` on Windows, `/home/alex` on Linux or `/Users/alex` on macOS.

| Enabled agent | Global instructions | Global skill example |
| --- | --- | --- |
| Codex | `~/.codex/AGENTS.md` | `~/.agents/skills/review/SKILL.md` |
| Claude Code | `~/.claude/CLAUDE.md` | `~/.claude/skills/review/SKILL.md` |
| Antigravity | `~/.gemini/AGENTS.md` | `~/.gemini/config/skills/review/SKILL.md` |

## How a project gets its own instructions

A client rule in `engagements/acme/context.md` belongs in Acme workspaces. Assigning the engagement makes its scopes eligible. A [scope](/scopes/) identifies the actual folder or repo.

- **Folder**. Map the `shop` folder scope to a local path in the machine file. If it points to `P:/work/shop`, its instructions go into `P:/work/shop/AGENTS.md`. Another computer can map the same scope to `~/work/shop`.
- **Repo**. peerctx searches mapped folders and the machine's `repo_roots` for Git checkouts and matches their remote URLs against repo scope patterns. For Codex, a matching repo receives `AGENTS.override.md` at its root. The team's `AGENTS.md` stays in place. See [paths for every agent](/reference/agents/#in-folders-and-repos).

For example, if `acme` is assigned to this computer and `P:/work/shop` already exists, create its folder scope once.

```sh
peerctx scope new shop --folder P:/work/shop --engagement acme
```

This saves the scope in `scopes/shop/scope.toml` and the local path under `[folders]` in `machines/laptop.toml`. Add a rule to `scopes/shop/context.md` and preview the result below.

## Verify it on your computer

After connecting, run these from any folder to preview and apply the **local checkout**, then check the result.

```sh
peerctx sync --dry-run
peerctx sync
peerctx status
```

Check the destination paths in the preview. Open the generated instructions and search for your rule. Inside a project, run `peerctx where` to see which sources apply there.

For future edits, change the source in the private repo and publish the commit. On the other computer, run `peerctx autosync run` once to pull and apply it, or [enable scheduled receiving](/guides/autosync/). Running `peerctx sync` alone uses the files already on disk.
