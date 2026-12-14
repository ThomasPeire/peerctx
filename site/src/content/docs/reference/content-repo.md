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
| `scope.toml` | `kind`, `engagement`, `parent`, `remotes`, `stacks`. See [Scopes](/peerctx/scopes/) |
| `stack.toml` | `title`, `files` (written into mapped folders of scopes that use the stack). See [Code style](/peerctx/code-style/) |
| `machines/<name>.toml` | `engagements` (at least one), `agents` (`claude`, `codex`, `antigravity`), `repo_roots`, `[folders]` |
| `skills/<name>/SKILL.md` | Frontmatter `name` equal to the folder name. Replaces a built-in skill of the same name |

## The global file

Every agent on a machine gets the same global instructions file: a generated-file comment, the context files up to the machine's level, `machines/<name>.md`, the profile index, and a short fixed section on how agents record what they learn. Keep it under about 150 lines; `status` shows the length and `doctor` warns above it.

## Built-in skills

| Skill | Does |
| --- | --- |
| `peerctx-interview` | The interview across 23 domains, with gaps first and a refresh mode |
| `peerctx-distill` | Answers into context and profile files |
| `peerctx-scope` | An interview about one project, into a scope's `context.md` |
| `peerctx-style` | Choice and scenario questions for a stack's code style |
| `peerctx-learn` | Moves feedback and agent memory into the content repo |
