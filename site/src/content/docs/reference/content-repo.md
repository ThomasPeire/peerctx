---
title: Content repo
description: Every folder and file peerctx reads in a content repo.
sidebar:
  order: 1
---

```text
peerctx.toml                        schema = 1, optional language = "en"
context/<nn>-<topic>.md             always loaded, frontmatter `sensitivity`
profile/<name>.md                   full profile, read on demand
engagements/<name>/engagement.toml  disclosure = "private" | "professional" | "public"
engagements/<name>/context.md       optional: context for every scope of it
scopes/<name>/scope.toml            a folder of repos, or one repo
scopes/<name>/context.md            optional: the scope's context
stacks/<name>/stack.toml            a language or toolset
stacks/<name>/principles.md         optional: principles with examples
stacks/<name>/choices.toml          picks from the style bank
stacks/<name>/.editorconfig         generated from the picks
machines/<name>.toml                engagements, agents and folders of a machine
machines/<name>.md                  optional: notes for that machine only
skills/<name>/SKILL.md              skills for every agent
skill-packages/<name>/package.toml  target and optional GitHub source and revision
answers/<domain>.toml               interview answers
interview/state.toml                interview progress
interview/gaps.toml                 what agents had to guess
```

Unknown fields are an error, so a typo is never silently ignored.

| File | Fields |
| --- | --- |
| `peerctx.toml` | `schema` (now `1`), `language` (optional: the language of the interview) |
| `context/*.md`, `profile/*.md` | Frontmatter: `sensitivity` (required), `description`, `sources` (`<domain>#<id>, …`). Context files are joined in file name order |
| `engagement.toml` | `disclosure`: the most sensitive level the engagement may see |
| `scope.toml` | `kind`, `engagement`, `parent`, `remotes`, `stacks`. See [Scopes](/scopes/) |
| `stack.toml` | `title`, `files` (written into mapped folders of scopes that use the stack). See [Code style](/code-style/) |
| `machines/<name>.toml` | `engagements` (at least one), `agents` (`claude`, `codex`, `antigravity`), `repo_roots`, `[folders]` |
| `skills/<name>/SKILL.md` | Frontmatter `name` equal to the folder name. Replaces a built-in skill of the same name |

## The global file

Every agent on a machine gets the same global instructions file: a generated-file comment, the context files up to the machine's level, `machines/<name>.md`, the profile index, and a short fixed section on how agents record what they learn. Keep it under about 150 lines; `status` shows the length and `doctor` warns above it.

## Import a skill

Available in development builds after v0.13.1. Run `peerctx skill add` for the guided flow, or supply a source and target:

```sh
peerctx skill add ./my-skill --target machine
peerctx skill add https://github.com/OWNER/REPO --path skills/review --ref main --target project
```

Choose the folder containing `SKILL.md`. Its frontmatter must declare a unique lowercase `name` using letters, digits or dashes. The preview shows the local installation paths, text changes and binary file sizes. Read the instructions and scripts before approving an external skill.

| Target | Where the skill is installed |
| --- | --- |
| `global` | User-level skill directories on all configured machines |
| `machine` or `machine:NAME` | User-level directories on the current or named machine |
| `project` | Checkouts matching the current repo's registered scope. To register it first, run `peerctx scope new NAME --repo` in the checkout. |
| `scope:NAME` | A registered repo scope, or a mapped folder and its matching repos |
| `engagement:NAME` | Workspaces that resolve to that engagement |
| `stack:NAME` | Workspaces using that stack, including inherited stacks |

Project skills go into `.claude/skills` for Claude or `.agents/skills` for Codex and Antigravity. Agents that share a directory discover the same skills there. Target selection controls installation. Every computer that clones the private content repo receives the source files.

After approval, run `peerctx sync` and check `peerctx status`. For a matching worktree outside the configured roots, run `peerctx sync --here` inside it. Commit and push the skill's directory under `skill-packages/` to share it. The receiving machine's next autosync applies that copy. Older clients ignore this directory.

Local imports can be edited in `skill-packages/<name>/files/`. GitHub imports store the URL, subdirectory, requested ref and resolved commit in `package.toml`. Sync uses the saved files offline. To review upstream changes, run:

```sh
peerctx skill update review
peerctx skill update review --ref v2
```

Declining keeps the previous revision. After approving, sync and publish the package again. Peerctx copies regular files, including scripts and binary assets. Run scripts with their interpreter and install any dependencies separately. To withdraw a skill, remove its package from the content repo, publish and sync. Locally edited generated files are preserved.

## Built-in skills

| Skill | Does |
| --- | --- |
| `peerctx-interview` | The interview across 23 domains, with gaps first and a refresh mode |
| `peerctx-distill` | Answers into context and profile files |
| `peerctx-scope` | An interview about one project, into a scope's `context.md` |
| `peerctx-style` | Choice and scenario questions for a stack's code style |
| `peerctx-learn` | Moves feedback and agent memory into the content repo |
