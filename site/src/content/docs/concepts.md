---
title: Concepts
description: What your assistant reads, when it uses a skill and how peerctx chooses which instructions apply.
---

## Instructions and skills

Use a **rule** for a convention that applies across sessions. For example, “Lead code reviews with the highest-risk finding” belongs in your shared instructions. `peerctx sync` includes it in each configured agent's instructions file, such as `AGENTS.md` or `CLAUDE.md`.

Use a **skill** for a workflow the agent can follow when a particular task comes up. A skill directory contains a `SKILL.md` and can include scripts, references and examples. Here's a review workflow for an order service.

```markdown
---
name: review-orders
description: Review changes to the way the shop calculates order totals.
---
1. Trace the order of discounts, tax and delivery fees through the diff.
2. Check rounding at the line-item and order levels.
3. For each discrepancy, give a failing input and the expected total.
```

Ask the agent to “Use review-orders to review this diff.” The skill specifies what to check. The shared rule determines which finding to present first.

### Installing skills

- **Built-in skills.** Sync installs [five skills](/reference/content-repo/#built-in-skills), including [the interview](/interview/#start) for capturing your preferences.
- **Shared skills.** Save the example as `skills/review-orders/SKILL.md` in your [content repo](/getting-started/#create-a-content-repo). Sync installs it for all configured agents.
- **Project skills.** Development builds after v0.13.1 can [import a skill from a local directory or GitHub](/reference/content-repo/#import-a-skill) and limit installation to matching projects.

## Layers

peerctx combines rules from several layers. Your review conventions might apply globally, PowerShell preferences only on your Windows laptop and a client's testing requirements only in their repos.

| # | Layer | Source | Reaches |
| --- | --- | --- | --- |
| 1 | Global | `context/*.md` | Every session on every machine that may see it |
| 2 | Machine | `machines/<name>.md` | Every session on that machine |
| 3 | Engagement | `engagements/<name>/context.md` | Every scope of that engagement |
| 4 | Stack | `stacks/<name>/principles.md` | Every scope that uses the stack |
| 5 | Folder scope | `scopes/<name>/context.md` | A folder with repos, and every repo in it |
| 6 | Repo scope | `scopes/<name>/context.md` | One repo, matched on its Git remote |
| 7 | Team | The repo's committed `AGENTS.md` or `CLAUDE.md` | Everyone who works on the repo |

When layers disagree, the more specific one wins, and the team's committed file wins over all of them: in a shared repo, the team decides. Layers 1 and 2 go into each agent's global instructions file; layers 3 to 6 go into the folder and the repo. See [Scopes](/scopes/).

<pc-stack></pc-stack>

## Sensitivity and engagements

Every file in `context/` and `profile/` has a sensitivity:

| Level | Who may see it |
| --- | --- |
| `public` | Anyone |
| `professional` | Employers and clients |
| `private` | Only your own machines |

An engagement is someone you work for: yourself, an employer, a client. Each one has a `disclosure`, the most sensitive level it may see. A machine lists its engagements.

The global file applies in every folder on a machine, so it follows the strictest engagement there. With a client at `professional`, peerctx leaves private context and profile files out of the generated instructions. The Git clone still contains the original files. [Choose what reaches a work laptop](/guides/work-laptop/).

<pc-disclosure></pc-disclosure>

```toml
# engagements/acme/engagement.toml
disclosure = "professional"

# machines/work-laptop.toml
engagements = ["acme"]
agents = ["claude", "codex"]
```

A consultant with several clients gives each its own engagement. Scopes belong to one engagement, and only reach machines that have it. See the [consultant guide](/guides/consultant/).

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
