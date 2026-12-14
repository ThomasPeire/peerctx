# peerctx

**One source of context for your coding agents.**

Every coding agent starts a session knowing nothing about you. Each one reads a different file (`CLAUDE.md`, `AGENTS.md`, `GEMINI.md`), on every machine, in every repo. Without a central source you copy rules around until they drift apart, or you put your personal notes on the work laptop.

peerctx fixes that. Describe yourself once in a private Git repo: who you are, how agents should work with you, your coding style. peerctx writes it for every agent on every machine. Each machine and engagement gets only the context it is allowed to see.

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
- **Layers.** Global context, notes per machine, and (planned) rules per engagement, stack and project. The narrowest layer wins.
- **Sensitivity.** Each context file is `public`, `professional` or `private`. Each engagement (yourself, your own company, each client) says how much it may see. A laptop used for a client never gets your private context.
- **Safe by default.** peerctx tracks the hash of every file it writes. It never overwrites a file it did not write, or one you edited by hand. That is a conflict until you pass `--force`.
- **Agent-neutral.** Claude Code, Codex and Antigravity today. An agent is a set of file paths, so adding one is cheap.

## Quick start

peerctx is a single binary. Until the first release, build it from source with a recent stable Rust:

```sh
git clone https://github.com/ThomasPeire/peerctx
cargo install --path peerctx/crates/peerctx
```

Create a content repo:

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

Each context file states its sensitivity:

```markdown
---
sensitivity: professional
---
# Working with me

- Answer in short sentences; use tables for facts.
- Recommend one option instead of listing them all.
```

Link the machine and sync:

```sh
peerctx init --content ~/my-context --machine laptop
peerctx sync --dry-run   # see what would change
peerctx sync
peerctx doctor           # check config, content, agents and files
```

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

The global file on a machine applies in every folder, so it follows the strictest engagement on that machine. Rules per engagement go into the repos of that engagement, matched by path and Git remote. That part is planned.

## Agents

| Agent | Global instructions | Skills |
| --- | --- | --- |
| Claude Code | `~/.claude/CLAUDE.md` | `~/.claude/skills/` |
| Codex | `~/.codex/AGENTS.md` | `~/.agents/skills/` |
| Antigravity | `~/.gemini/AGENTS.md` | `~/.gemini/config/skills/` |

## Commands

| Command | What it does |
| --- | --- |
| `peerctx init --content <dir> --machine <name>` | Link this machine to a content repo |
| `peerctx sync [--dry-run] [--force]` | Write instructions and skills for every agent on this machine |
| `peerctx status` | Show the active layers, what is included or left out, and the state of each file |
| `peerctx doctor` | Check the configuration, the content repo, the agents and the files |
| `peerctx coverage` | What the interview knows per domain, the gaps, and the next domain |
| `peerctx bank`, `answer`, `interview` | Used by the interview skill: read coverage maps, record answers, track progress |

## Status and roadmap

peerctx is young. What works: the global and machine layers, sensitivity, `init`, `sync`, `status` and `doctor`, and the interview. The `peerctx-interview` skill interviews you in depth across 23 domains, breadth first, and records every answer through the CLI. `peerctx coverage` shows what is known, what is missing and what to ask next. The `peerctx-distill` skill then turns the answers into a full profile (read on demand) and a short context (always loaded). Every file cites the answers it uses, and peerctx refuses a file that is less sensitive than its sources.

| Next | |
| --- | --- |
| Coding style | Choice questions with code samples per language, turned into `.editorconfig` for what tools can enforce and Markdown for the rest |
| Engagements and projects | Matching by path and remote, rules per repo, support for worktrees |
| Site | A documentation site with guides, built from `docs/` |

The full plan is in [docs/plan.md](docs/plan.md) (in Dutch, like the rest of `docs/` for now).

## License

[MIT](LICENSE)
