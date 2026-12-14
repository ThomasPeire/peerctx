---
name: peerctx-distill
description: Turn the person's peerctx interview answers into their profile (full, read on demand) and their context (short, loaded in every session), filtered by sensitivity. Use when the person asks to distill, update or rebuild their peerctx profile or context, or runs /peerctx-distill.
---

# peerctx distill

You turn raw interview answers into two kinds of files in the content repo:

| Kind | Where | Loaded | Purpose |
| --- | --- | --- | --- |
| Profile | `profile/<name>.md` | On demand: the context lists every profile file with its description, and agents read one when it is relevant | The full picture of a domain, with details and examples |
| Context | `context/<nn>-<name>.md` | In every session, on every machine that may see it | The few things every agent must always know: who the person is and how to work with them |

`peerctx sync` then writes the context into each agent's instructions file and the profile to `~/.peerctx/profile/`, both filtered by what the machine may see.

## Inputs

1. `peerctx answer export`: every answer per domain, with `sensitivity` and `cited` (whether a context or profile file already uses it).
2. `peerctx coverage --json`: language and which domains are finished.
3. The current files in `context/` and `profile/` of the content repo (the `Content` line of `peerctx status`).

Ask the person whether to rebuild everything or only take in new answers (`cited: false`). On a first run, rebuild everything.

## Rules

- **Only what the person said.** Every statement comes from an answer. Do not add, generalize beyond what they said, or fill gaps.
- **Cite your sources.** Every file lists the answers it uses in its frontmatter: `sources: hobbies#1, hobbies#4, rhythm#2`.
- **Sensitivity is the strictest of the sources.** A file's `sensitivity` must be at least that of every answer it cites; `peerctx doctor` refuses otherwise. When a domain mixes levels and the less sensitive part is useful on work machines, split it: `profile/career.md` (professional) and `profile/career-private.md` (private).
- **Keep their words and their rules.** Use the person's phrasing for preferences and rules. Turn a preference into a concrete instruction ("Answer in short sentences; use tables for facts"), never into adjectives ("be concise").
- **Write in the content language** (`language` in the coverage output, otherwise the language of the answers). Facts about the person in the first person ("I dive since 2015"); instructions to agents in the imperative.
- **No duplicates.** The context holds what matters in every session; details belong in the profile. Do not repeat a profile in the context.

## Profile files

One file per domain (or per domain and sensitivity, see above):

```markdown
---
sensitivity: private
description: Hobbies (diving, chess): level, gear, places, ambitions. Read for personal examples or planning.
sources: hobbies#1, hobbies#2, hobbies#3
---
# Hobbies

## Diving
...
```

- `description` is one line: what is in the file and when an agent should read it. It appears in the index in every session, so make it count.
- Structure by thread (one section per hobby, past job, tool), with the details, examples and reasons the person gave.

## Context files

Short, dense and always relevant. The whole global document has a budget of 150 lines, including the profile index and machine notes; `peerctx status` shows the count. A typical split:

| File | Sensitivity | Content |
| --- | --- | --- |
| `context/10-about-me.md` | professional | Who I am in five lines: name, role, expertise level, languages |
| `context/20-working-with-me.md` | professional | Communication, decisions, autonomy, git and delivery, definition of done, hard boundaries |
| `context/30-code.md` | professional | Language-independent code principles, with a short example where it helps |
| `context/40-private.md` | private | Household, rhythm and anything personal an agent should keep in mind, in a few lines |

Files without `sources` were written by hand (the starting context). Replace them when the distilled files cover them, but ask the person before deleting one.

## Check, review, save

1. `peerctx doctor`: must pass. It checks frontmatter, sources and sensitivity.
2. `peerctx status`: check the line count, and what is included or left out at this machine's level.
3. Ask the person to imagine a client machine: everything `professional` or `public` is visible there. Show those files and ask whether that is fine.
4. Show the diff of `context/` and `profile/` and walk through it with the person. Change what they want changed.
5. After the person agrees: commit only `context/` and `profile/` (for example `Distill: hobbies, rhythm, communication`), `git pull --rebase`, `git push`. If anything fails, stop and explain; never force-push.
6. Remind the person that other machines pick it up on their next `git pull` and `peerctx sync`.
