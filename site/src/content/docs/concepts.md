---
title: Concepts
description: Layers, sensitivity and engagements, file ownership, and how answers become context.
---

## Layers

peerctx builds the context an agent sees from layers, from general to specific.

| # | Layer | Source | Reaches |
| --- | --- | --- | --- |
| 1 | Global | `context/*.md` | Every session on every machine that may see it |
| 2 | Machine | `machines/<name>.md` | Every session on that machine |
| 3 | Engagement | `engagements/<name>/context.md` | Every scope of that engagement |
| 4 | Stack | `stacks/<name>/principles.md` | Every scope that uses the stack |
| 5 | Folder scope | `scopes/<name>/context.md` | A folder with repos, and every repo in it |
| 6 | Repo scope | `scopes/<name>/context.md` | One repo, matched on its Git remote |
| 7 | Team | The repo's committed `AGENTS.md` or `CLAUDE.md` | Everyone who works on the repo |

When layers disagree, the more specific one wins, and the team's committed file wins over all of them: in a shared repo, the team decides. Layers 1 and 2 go into each agent's global instructions file; layers 3 to 6 go into the folder and the repo. See [Scopes](/peerctx/scopes/).

<pc-stack></pc-stack>

## Sensitivity and engagements

Every file in `context/` and `profile/` has a sensitivity:

| Level | Who may see it |
| --- | --- |
| `public` | Anyone |
| `professional` | Employers and clients |
| `private` | Only your own machines |

An engagement is someone you work for: yourself, an employer, a client. Each one has a `disclosure`, the most sensitive level it may see. A machine lists its engagements.

The global file applies in every folder on a machine, so it follows the strictest engagement there. With a client at `professional`, peerctx leaves private context and profile files out of the generated instructions. The Git clone still contains the original files. [Choose what reaches a work laptop](/peerctx/guides/work-laptop/).

<pc-disclosure></pc-disclosure>

```toml
# engagements/acme/engagement.toml
disclosure = "professional"

# machines/work-laptop.toml
engagements = ["acme"]
agents = ["claude", "codex"]
```

A consultant with several clients gives each its own engagement. Scopes belong to one engagement, and only reach machines that have it. See the [consultant guide](/peerctx/guides/consultant/).

## File ownership

<pc-flow scenario="sync"></pc-flow>

peerctx records the SHA-256 of every file it writes. It only replaces or removes a file while the file still has that hash.

| State | Meaning |
| --- | --- |
| `up to date` | As generated |
| `create` | Does not exist yet |
| `update` | Written by peerctx, the source changed |
| `remove` | Written by peerctx, no longer needed, removed |
| `conflict` | Exists, but peerctx did not write it or it was edited by hand: left alone |
| `release` | No longer needed but edited: left in place and no longer tracked |

A conflict is only overwritten with `peerctx sync --force`. Move what you want to keep into the content repo first.

## From answers to context

The interview stores raw answers in `answers/<domain>.toml`. Agents never load them. Distilling turns them into two kinds of files:

| Kind | Where | Loaded |
| --- | --- | --- |
| Context | `context/<nn>-<name>.md` | In every session; keep it under about 150 lines |
| Profile | `profile/<name>.md`, synced to `~/.peerctx/profile/` | On demand: the global file lists every profile file with a description |

Every distilled file cites the answers it uses (`sources: hobbies#3, hobbies#5`). peerctx refuses a file that is less sensitive than any answer it cites, so a private answer cannot leak into a professional file.
