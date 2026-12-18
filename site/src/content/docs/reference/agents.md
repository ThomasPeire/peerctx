---
title: Agents
description: The agents peerctx supports and where it writes for each.
sidebar:
  order: 3
---

[Follow a rule and a skill from your private Git repo to these paths](/where-files-go/).

## Global files

| Agent | Instructions | Skills |
| --- | --- | --- |
| Claude Code | `~/.claude/CLAUDE.md` | `~/.claude/skills/` |
| Codex | `~/.codex/AGENTS.md` | `~/.agents/skills/` |
| Antigravity | `~/.gemini/AGENTS.md` | `~/.gemini/config/skills/` |

The profile goes to `~/.peerctx/profile/`, shared by all agents.

## In folders and repos

| Agent | Mapped folder | Repo side door |
| --- | --- | --- |
| Claude Code | `CLAUDE.md` importing `AGENTS.md` | `.claude/rules/peerctx.md` |
| Codex | `AGENTS.md` | `AGENTS.override.md` |
| Antigravity | `AGENTS.md` | `.agents/rules/peerctx.md` |

Side doors are listed in `.git/info/exclude`. See [Scopes](/scopes/).

## Adding an agent

[Enable or disable an agent](/guides/connect/#add-an-agent-later) with `peerctx agent` in development builds after v0.13.1. The guide also covers earlier releases.

## Contributing support for a new provider

An agent needs a global instructions file and, ideally, a skills folder and a rule mechanism inside a repo. Support for an agent lives in `crates/peerctx/src/agent.rs` and `scopes.rs`; contributions are welcome.
