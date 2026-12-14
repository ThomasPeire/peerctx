---
title: Scopes
description: Context per folder and per repo, how repos are matched, where peerctx writes, and new worktrees.
---

A scope is a place with its own context: a folder with several repos (a product with its services) or one repo. Every scope belongs to an engagement, and only reaches machines that have that engagement.

## In the content repo

```text
scopes/
  shop/
    scope.toml      kind = "folder", engagement = "acme", stacks = ["dotnet"]
    context.md      architecture, services, domain terms, pitfalls
  shop-orders/
    scope.toml      kind = "repo", parent = "shop", remotes = ["*/shop-orders.git"]
    context.md
```

| Field | Meaning |
| --- | --- |
| `kind` | `folder` or `repo` |
| `engagement` | Required for a folder. A repo names one or inherits it from its `parent` |
| `parent` | The folder scope a repo belongs to |
| `remotes` | For a repo: glob patterns on the Git remote URL. `*` matches anything, `/` included |
| `stacks` | Stacks used here; see [Code style](/peerctx/code-style/) |

`context.md` is plain Markdown. A scope without one still matches but writes no context.

## Matching on every machine

| Kind | Matches on | Why |
| --- | --- | --- |
| Repo | Its Git remote | The same on every machine, wherever the checkout lives |
| Folder | A path per machine | A folder has no remote |

```toml
# machines/work-laptop.toml
repo_roots = ["~/repos"]   # where sync looks for repos, three levels deep

[folders]
shop = "~/repos/acme/shop"
```

## Where peerctx writes

Claude Code reads instruction files in every folder above the one it works in. Codex and Antigravity stop at the repo root. So peerctx writes a folder scope in two places:

1. **In the folder:** `AGENTS.md`, and a `CLAUDE.md` that imports it.
2. **In every repo below, through side doors** that the team's files never see:

| Agent | Side door | Holds |
| --- | --- | --- |
| Claude Code | `.claude/rules/peerctx.md` | Only what Claude does not already read from the folder above |
| Codex | `AGENTS.override.md` | Every layer, with the repo's own `AGENTS.md` on top |
| Antigravity | `.agents/rules/peerctx.md` | Every layer, with `trigger: always_on` |

The side doors are listed in `.git/info/exclude`, so `git status` stays clean in every worktree. When a scope goes away, `sync` removes them.

<pc-flow scenario="repos"></pc-flow>

## New worktrees

`sync` installs a `post-checkout` hook in every repo with side doors. It runs `peerctx sync --here` after a branch checkout, which includes `git worktree add`, so a new worktree gets its context right away. A repo's own hook, or a `core.hooksPath`, is left alone. The hook never fails a checkout.

## Commands

| Command | Does |
| --- | --- |
| `peerctx scope new <name> --folder <path>` | Creates a folder scope and maps the folder on this machine |
| `peerctx scope new <name> --repo` | Creates a scope for the repo in the current directory, with its remote as pattern |
| `peerctx scope list` | Every scope and where it applies on this machine |
| `peerctx scope export <name>` | A proposal for the repo's committed `AGENTS.md` |
| `peerctx where` | Which layers apply here, from which file, and the state of the hook |
| `peerctx sync --here` | Only the repo or folder of the current directory |

The `peerctx-scope` skill interviews you about a project (purpose, architecture, terms, conventions, build and test, pitfalls) and writes its `context.md`. It reads the code first and asks only what the code cannot tell.

## Personal or team

| Belongs to | Where | Who commits |
| --- | --- | --- |
| You: your way of working, your notes on the project | A scope in your content repo | You, in your private repo |
| The team: build, tests, conventions everyone follows | The repo's own `AGENTS.md` | You, as a normal change in the repo |
