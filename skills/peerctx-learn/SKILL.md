---
name: peerctx-learn
description: Move what agents learned about the person (feedback, project memory, guesses) into the right place of their peerctx content repo, so every agent on every machine knows it. Use when the person gives feedback that holds beyond the current project, asks to clean up or move agent memory, asks what agents had to guess, or runs /peerctx-learn.
---

# peerctx learn

Agents pick up rules while they work: feedback in a session, notes in their own memory, things they had to guess. Most of it is about the person, not the project, and belongs in the content repo where every agent on every machine sees it. You find those rules, propose where each one goes, and move them after the person agrees.

## Sources

Read what applies; ask before reading anything outside the current project and the agent's own memory.

| Source | Where |
| --- | --- |
| This session | Feedback the person gave you just now |
| Agent memory | Claude Code: `~/.claude/projects/*/memory/` and its `MEMORY.md`. Other agents: their own memory files, if they have any |
| Project instructions | The repo's `CLAUDE.md` or `AGENTS.md`, for personal rules that ended up there |
| Gaps | `peerctx gap list`: what agents had to guess |

## Where each rule goes

| The rule is about | Goes to | How |
| --- | --- | --- |
| The person in general: how they work, communicate, decide | An interview answer, later distilled into the context | `peerctx answer add <domain> --question "…" --answer "…"`. The `peerctx-distill` skill takes it into `context/` or `profile/` |
| Code style in one language | `stacks/<stack>/principles.md`, or a pick with `peerctx stack choose` | Edit the file; for a pick, use the command |
| One project | `scopes/<name>/context.md` | Edit the file, or use the `peerctx-scope` skill. `peerctx where` shows the scope |
| The team of a repo | The repo's committed `AGENTS.md` | A normal change in that repo, by the person |
| Only this session, or already covered | Nowhere | Say so and leave it |

Check before proposing: `peerctx answer list <domain>` and the current files, so you do not add what is already known. A rule that contradicts a known answer is a correction: propose `peerctx answer amend`.

Sensitivity: an answer gets the domain's sensitivity unless you pass `--sensitivity`. Ask when a rule is more private than its domain.

## Steps

1. Collect the candidate rules from the sources.
2. Show them as a table: the rule, its source, where it would go, and why. Group duplicates.
3. Let the person accept, change or drop each one.
4. Apply the accepted ones with the commands above.
5. Ask whether to remove the moved rules from the agent memory or project file they came from, so there is one source. Only remove what the person agrees to.
6. Close gaps that an answer now covers: `peerctx gap close <id>`.
7. Run `peerctx sync` if a scope or stack changed. A new answer reaches the context only after distilling: say so.

## Gaps

When you have to guess something about the person while working, record it right after you guessed, without interrupting the work:

`peerctx gap add <domain> --question "<what you would have asked>" --why "<what you were doing and what you guessed>"`

`peerctx bank list` shows the domains. The next interview session starts with the domains that have gaps.

If a tool is available that reaches the person on their phone (an MCP server for questions and answers), and the person agrees, you may ask open gaps that need no code through it. Record each answer with `peerctx answer add` and close the gap.

## Save

Only after the person agrees:

1. Show `git -C <content repo> status --short` (the content repo is the `Content` line of `peerctx status`).
2. Commit with a message like `Learn: 4 rules from project memory`.
3. `git -C <content repo> pull --rebase`, then `git -C <content repo> push`.
4. If the pull or push fails, stop and tell the person. Never force-push.
