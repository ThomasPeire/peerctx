# peerctx

**peerctx is a CLI that keeps instructions and skills in sync across Claude Code, Codex and Antigravity.**

If you use Codex on your laptop and Claude Code on another machine, the same review conventions can end up in several files. Change one copy and the others drift. Project-specific rules complicate things further. A convention for one client might be wrong for another.

Keep your preferences in a private Git repo. On each machine, `peerctx sync` selects the rules that apply, generates the agent's instruction files (such as `AGENTS.md` and `CLAUDE.md`) and installs its skills. [Autosync](https://peerctx.thomaspeire.be/guides/autosync/) can pull and apply published changes on your other machines.

## Rules and skills

A **rule** is a standing instruction, such as “Lead code reviews with the highest-risk finding.” A **skill** is a reusable workflow described in `SKILL.md`, optionally bundled with scripts or examples. A review skill for an order service could walk the agent through discount calculations, rounding and missing test cases.

peerctx ships with five skills, including an interview that helps you capture your preferences. You can also maintain your own skills or reuse third-party ones.

[Getting started](https://peerctx.thomaspeire.be/getting-started/) · [Example skill](https://peerctx.thomaspeire.be/concepts/#instructions-and-skills)

## Check the active configuration

Run `peerctx status` to see which instructions this computer should receive and which files still need updating.

```console
$ peerctx status
Machine      work-laptop
Engagements  self, acme
Level        professional (strictest engagement on this machine)
Agents       claude, codex

Global context
  + context/10-about-me.md         professional
  + context/20-working-with-me.md  professional
  - context/30-home.md             private (above professional)
  31 lines (budget 150)

Files
  up to date   ~/.claude/CLAUDE.md
  update       ~/.codex/AGENTS.md
```

## How it works

[Follow a rule and a skill from your private Git repo to the files on your computer](https://peerctx.thomaspeire.be/where-files-go/).

```text
 your content repo (private)                     every machine
 ─────────────────────────────                   ──────────────────────────────
 context/*.md      with a sensitivity    ─┐
 engagements/      what each may see      ├─ peerctx sync ─▶  ~/.claude/CLAUDE.md
 machines/         engagements, agents    │                   ~/.codex/AGENTS.md
 skills/           shared skills         ─┘                   ~/.gemini/AGENTS.md
                                                              + skills per agent
```

- **One source.** Context lives in one repo of your own, in plain Markdown, under version control. The files the agents read are generated and never edited by hand.
- **Layers.** Global context, machine notes, engagement rules, stack principles and project scopes. The narrowest layer wins.
- **Sensitivity.** Each context file is `public`, `professional` or `private`. Each engagement (yourself, your own company, each client) says how much it may see. With a professional disclosure level, peerctx omits private context and profile files from the generated output. Cloning the full content repo still puts its source files and Git history on the laptop. For a device that may store only approved files, use a [separate work repo with clean history](https://peerctx.thomaspeire.be/guides/work-laptop/).
- **Safe by default.** peerctx tracks the hash of every file it writes. It never overwrites a file it did not write, or one you edited by hand. That is a conflict until you pass `--force`.
- **Agent-neutral.** Claude Code, Codex and Antigravity today. An agent is a set of file paths, so adding one is cheap.

## Quick start

Download the binary for your platform from the [latest release](https://github.com/ThomasPeire/peerctx/releases/latest). For Windows x64, see the [installation and WinGet upgrade instructions](https://peerctx.thomaspeire.be/install/#windows-x64).

To build from source with stable Rust:

```sh
git clone https://github.com/ThomasPeire/peerctx
cargo install --path peerctx/crates/peerctx
```

Create a **content repo** for your preferences and register your first machine.

```sh
peerctx new ~/my-context --machine laptop
```

The starter files look like this if peerctx finds Claude Code and Codex on your laptop.

```text
my-context/
├── peerctx.toml                      schema = 1
├── context/
│   ├── 10-about-me.md
│   └── 20-working-with-me.md
├── engagements/self/engagement.toml  disclosure = "private"
└── machines/laptop.toml              engagements = ["self"]
                                      agents = ["claude", "codex"]
```

Add a rule to `context/20-working-with-me.md`, preserving the frontmatter.

```markdown
---
sensitivity: professional
---
# Working with me

- Lead code reviews with the highest-risk finding.
```

Link the machine and sync:

```sh
peerctx init --content ~/my-context --machine laptop
peerctx sync --dry-run   # see what would change
peerctx sync
peerctx doctor           # check config, content, agents and files
```

On a linked computer, [add or remove an agent](https://peerctx.thomaspeire.be/guides/connect/#add-an-agent-later) with `peerctx agent list`, `peerctx agent add codex` or `peerctx agent remove codex` (since v0.14.0). Review the full local sync before confirming.

## Engagements

A consultant with their own company and several clients adds one engagement per context:

```toml
# engagements/acme/engagement.toml
disclosure = "professional"   # acme sees your role and style, not your private life
```

```toml
# machines/work-laptop.toml
engagements = ["self", "acme"]
agents = ["claude"]
```

The global file on a machine applies in every folder, so it follows the strictest engagement on that machine. Context for one engagement, folder or repo lives in a *scope*, and only goes into the places it belongs to.

## Scopes

A scope is a folder with several repos (a product with its services) or one repo. Repos match on their Git remote, so the same scope works on every machine; folders map to a path per machine.

```toml
# scopes/shop/scope.toml
kind = "folder"
engagement = "acme"

# scopes/shop-orders/scope.toml
kind = "repo"
parent = "shop"
remotes = ["*/shop-orders.git"]

# machines/work-laptop.toml
repo_roots = ["~/repos"]
[folders]
shop = "~/repos/acme/shop"
```

peerctx writes a folder scope into the folder itself (`AGENTS.md`, and a `CLAUDE.md` that imports it). Codex and Antigravity do not look above a repo, so every repo also gets the layers through side doors that the team's files never see: `.claude/rules/peerctx.md`, `AGENTS.override.md` (with the repo's own `AGENTS.md` on top) and `.agents/rules/peerctx.md`. They are listed in `.git/info/exclude`, so `git status` stays clean, in every worktree. A `post-checkout` hook (only where the repo has none of its own) gives every new worktree its side doors. `peerctx scope new` creates a scope, the `peerctx-scope` skill interviews you about the project and writes its context, and `peerctx where` explains, in any folder, which layers apply and where they come from.

## Code style

Style comes in three layers. What a tool can enforce goes into the tool: the `peerctx-style` skill asks choice questions with code samples from a built-in style bank (braces, `var`, namespaces, naming rules and more for .NET), records each pick with `peerctx stack choose`, and peerctx generates the `.editorconfig` from them. Principles (function size, error handling, when to abstract) become `stacks/<stack>/principles.md`, in your words with a wrong and a right example, from scenario questions. A scope with `stacks = ["dotnet"]` gets the principles in every agent's context, and a mapped folder gets the `.editorconfig`.

## Learning from use

Agents learn while they work, and peerctx brings that back. The global file ends with a short instruction: when an agent has to guess something about you, it records the guess with `peerctx gap add`, and the next interview session starts there. The `peerctx-learn` skill moves feedback and project memory that hold beyond one project into the right place: an interview answer, a stack, a scope. Answers older than their domain's refresh period come back for a quick confirmation.

In a Git checkout, open questions stay in local Git metadata so they never dirty the content branch. To share all existing and future questions and reasons, run `peerctx gap sync enable` on each computer. The next autosync exchanges them through a separate `peerctx-gaps` branch. Everyone with repository access can read its history. See [sharing interview questions](site/src/content/docs/guides/autosync.md#share-interview-questions).

## Agents

| Agent | Global instructions | Skills |
| --- | --- | --- |
| Claude Code | `~/.claude/CLAUDE.md` | `~/.claude/skills/` |
| Codex | `~/.codex/AGENTS.md` | `~/.agents/skills/` |
| Antigravity | `~/.gemini/AGENTS.md` | `~/.gemini/config/skills/` |

## Commands

| Command | What it does |
| --- | --- |
| `peerctx new <dir> [--machine <name>]` | Create a content repo to start from |
| `peerctx connect` | Since v0.9.0. Choose a checkout and preview the first sync on another machine |
| `peerctx autosync enable/status/disable` | Set up and inspect automatic receiving on this device (v0.8.0+) |
| `peerctx resolve` / `--terminal` / `--preview` | Since v0.11.0. [Review diverged content branches](site/src/content/docs/guides/autosync.md#resolve-diverged-commits). In v0.12.0 and later, select individual lines or use `--terminal --editor nano`. Since v0.13.0, the desktop editor highlights changes side by side with an editable merge result. |
| `peerctx autosync run` | Exchange interview questions if enabled, then pull and apply content updates |
| `peerctx rule add "<rule>"` | Since v0.9.0. Preview and save a global, machine or project rule |
| `peerctx rule publishing [auto\|local\|ask]` | Since v0.10.0. Choose whether approved rules are committed and pushed from this checkout |
| `peerctx agent list\|add\|remove` | Since v0.14.0. Manage agents on a registered computer and preview changes |
| `peerctx engagement list\|add\|edit\|assign\|remove` | Since v0.14.0. Manage clients, disclosure levels and machine assignments |
| `peerctx skill add\|update\|list\|publishing` | Since v0.14.0. Import local or GitHub skills, choose where they apply and review updates |
| `peerctx changes` | Since v0.14.0. Compare rules and skills between the last two successful full syncs |
| `peerctx machine list` / `machine report` | Since v0.9.0. Inspect the machine inventory or export this machine's last successful full apply |
| `peerctx init --content <dir> --machine <name>` | Link this machine to a content repo |
| `peerctx sync [--dry-run] [--force]` | Write instructions and skills for every agent on this machine, and the context of every scope |
| `peerctx sync --here` | Only the repo or folder of the current directory, for a Git hook |
| `peerctx status` | Last successful pull and full apply, latest failure and recovery, local Git changes, active layers and generated files |
| `peerctx where` | Show which layers apply in the current directory and where they come from |
| `peerctx stack list\|choices\|choose\|build\|copy` | Record code style choices per stack and generate `.editorconfig` |
| `peerctx scope new\|list\|export` | Create a scope for a folder or repo, list scopes, or propose a team `AGENTS.md` |
| `peerctx doctor` | Check the configuration, the content repo, the agents and the files |
| `peerctx coverage` | What the interview knows per domain, the gaps, and the next domain |
| `peerctx gap add\|list\|close` | Record what an agent had to guess about you, for the next interview |
| `peerctx gap sync enable\|run\|status\|disable` | Since v0.15.0. Share questions and closures through a separate Git branch |
| `peerctx bank`, `answer`, `interview` | Used by the interview skill: read coverage maps, record answers, track progress |

## Status and roadmap

peerctx is young. What works: the global and machine layers, sensitivity, scopes per folder and repo, `init`, `sync`, `status`, `where` and `doctor`, and the interview. The `peerctx-interview` skill interviews you in depth across 23 domains, breadth first, and records every answer through the CLI. `peerctx coverage` shows what is known, what is missing and what to ask next. The `peerctx-distill` skill then turns the answers into a full profile (read on demand) and a short context (always loaded). Every file cites the answers it uses, and peerctx refuses a file that is less sensitive than its sources. The `peerctx-scope` skill interviews you about one project and writes the context of its scope, the `peerctx-style` skill captures your code style per stack, and the `peerctx-learn` skill moves what agents learned into your context.

| Next | |
| --- | --- |
| More style banks | TypeScript/React, Rust and infra, next to .NET |
| Rollout | Every device including Windows, agent containers |

The full plan is in [docs/plan.md](docs/plan.md) (in Dutch, like the rest of `docs/` for now).

## License

[MIT](LICENSE)
