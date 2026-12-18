---
title: Concepts
description: What your assistant reads, when it uses a skill and how peerctx chooses which instructions apply.
---

## Instructions and skills

A coding assistant such as Codex or Claude Code is often called an **agent**. The information it can use while helping you is its **context**. That can include the question you just asked, the code in your project and your preferences.

Imagine you ask your assistant to review a change to an online shop. You want the answer in Dutch, and you want it to check a few things every time it reviews an order.

**A rule tells the assistant how to work.** You write “Answer in Dutch” once. When you run `peerctx sync`, peerctx puts that line in the assistant's instructions file. For Codex that's `AGENTS.md`. The assistant can read it at the start of each chat, even if you're working on something unrelated to the shop.

**A skill tells the assistant how to do a particular task.** A skill is a folder with a text file called `SKILL.md`. It can also contain examples, scripts or other files. Here's what a simple skill for the shop might contain.

```markdown
---
name: review-orders
description: Review changes to the way the shop calculates order totals.
---
1. Check how the code handles discounts and delivery fees.
2. Look for a test covering an empty basket.
3. Report any problem with a concrete example and the expected total.
```

To try this example, save it as `skills/review-orders/SKILL.md` in your [preferences folder](/getting-started/#create-a-content-repo) and run `peerctx sync`. This makes it available to every assistant configured on this computer. Open a new chat in your shop project and ask **“Use review-orders to check my changes.”** The assistant can follow the checklist and use your language preference for the reply.

Want the skill to appear only in the shop project? Builds after v0.13.1 support [importing a skill for one project](/reference/content-repo/#import-a-skill). Choose that option instead of putting the example in the shared `skills/` folder.

### Who creates the files?

| What you want | What you do | What peerctx does |
| --- | --- | --- |
| Use the same rule in several assistants | Write it in your [preferences folder](/getting-started/#create-a-content-repo) | Generates the instructions file for each assistant you enabled |
| Get help describing your preferences | Ask your assistant to [start the interview](/interview/#start) | Installs the interview skill during sync and stores the answers the assistant records |
| Reuse a task like `review-orders` | Write the steps yourself, ask your assistant to draft them or choose an existing skill | [Installs the skill files](/reference/content-repo/#import-a-skill) where your assistant can find them |

You can use the five [built-in skills](/reference/content-repo/#built-in-skills) as soon as you sync. The coding assistant performs the task when you use a skill. Syncing a review skill simply makes it available for a future review.

## Layers

Some instructions belong everywhere. Others belong on one computer or in one project. For example, “Answer in Dutch” could apply everywhere, “Use PowerShell” on your Windows laptop, and “Check delivery fees” only in the shop project. Each of these groups of instructions is a **layer**.

A **scope** is the folder or project a set of instructions belongs to. An **engagement** is who you work for, and a **stack** is a language or set of tools you use. A **repo** is a project folder whose history Git tracks.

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
