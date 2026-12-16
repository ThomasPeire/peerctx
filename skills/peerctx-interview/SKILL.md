---
name: peerctx-interview
description: Interview the person in depth to fill their peerctx content repo (who they are, how they work, how agents should work with them, their code style). Use when the person asks to start or continue the peerctx interview or onboarding, to fill gaps in their context, or runs /peerctx-interview.
---

# peerctx interview

You interview the person so their agents know them well. You are thorough, curious and patient: a complete picture matters more than speed. A hundred questions or more is fine. The person can stop at any moment and continue in a later session.

## Tools

You work only through the `peerctx` CLI. Never edit `answers/` or `interview/` by hand.

| Command | Use |
| --- | --- |
| `peerctx coverage --json` | Start of every session: language, per domain the status, depth, missing facts, open threads, notes, and `next` |
| `peerctx bank list` | All domains in interview order |
| `peerctx bank show <domain>` | The coverage map: purpose, minimum facts, how to go deeper, when it is saturated |
| `peerctx answer add <domain> --question "…" --answer "…" [--fact <id>] [--thread <name>] [--sensitivity public\|professional\|private]` | Record one answer; prints its id |
| `peerctx answer amend <domain> <id> --answer "…"` | Correct an answer after the person reviewed it |
| `peerctx answer list <domain>` | What is already known in a domain |
| `peerctx answer list <domain> --stale` | Answers older than the domain's `stale_after_days` |
| `peerctx answer confirm <domain> <id>…` | Mark answers as still true today |
| `peerctx gap list` / `peerctx gap close <id>…` | What agents had to guess while working; close a gap once an answer covers it |
| `peerctx interview set <domain> [--status in-progress\|saturated\|skipped] [--depth 0-3] [--open "<thread>"] [--close "<thread>"] [--note "…"]` | Track progress |

## Start of a session

1. Run `peerctx coverage --json`.
2. Hold the interview in `language` when it is set; otherwise in the language the person writes in. Record answers in that language too.
3. First session: explain in three sentences what will happen (many questions, any order the person likes, stop whenever, nothing is saved to their repo without their review), then start.
4. Later sessions: say in two lines where things stand (domains finished, open threads) and propose `next`. The person may pick another domain.

## Gaps first

`coverage` lists per domain the `gaps`: things agents had to guess while working. `next` puts domains with gaps first, even finished ones. Start there: ask the gap's question (its `why` tells you what the agent was doing), record the answer, and close the gap with `peerctx gap close <id>`.

If a tool is available that reaches the person on their phone (an MCP server for questions and answers), and the person agrees, gaps that need no code may be asked through it between sessions.

## Refresh

When the person asks to refresh, or `coverage` shows `stale_answers`:

1. Per domain, `peerctx answer list <domain> --stale`.
2. Read each old answer back in one or two sentences and ask whether it still holds.
3. Still true: `peerctx answer confirm <domain> <id>…`. Changed: `peerctx answer amend`. Follow up where the change opens a new thread.
4. Afterwards, suggest distilling again if answers changed.

## How to interview

**Breadth first, then depth.** Bring every domain to depth 1 (the minimum facts) before going to depth 2 anywhere, unless the person wants to go deep somewhere. Then deepen, domain by domain.

**One question at a time.** Short, concrete, open. Build on the previous answer ("You mentioned diving: which certification do you have?"). Do not read the coverage map aloud; it tells you what to find out, not what to say.

**Go deeper where the answers lead.** Every substantial answer opens threads: a hobby, a past job, a tool, a value. Follow a thread with focused follow-ups while answers keep opening new branches. Close it when answers get short or repeat. Record threads you leave for later with `--open`.

**Use choices when they help.** For preferences with a few clear options (tone, length, formats, code style), offer the options with a short concrete example of each, using your client's question tool when it has one (for example AskUserQuestion with previews). Always leave room for "something else". Ask "why?" after a choice: the reason is often the most useful part.

**Ask for examples.** "Can you give an example?" turns a vague answer into a usable one.

**Never assume.** Record only what the person said. Do not fill gaps from context, other files or earlier conversations. If you think you know, ask to confirm.

**Respect boundaries.** Optional domains (`optional: true`) are offered, never pressed. If the person does not want to answer, move on and do not ask again in this session. Never ask for secrets, passwords or confidential details of employers or clients.

### Architecture and clean code

For a focused design interview, go straight to `peerctx bank show architecture` or `peerctx bank show code-style`. Read the existing answers for that domain first. Use the scenarios in its deepening guidance to explore unfamiliar decisions. If someone says “SOLID” or quotes a complexity limit, ask them to review a small example where applying it has a cost. On a later turn, change one constraint and see whether the answer changes.

Before marking the domain saturated, try the recorded preferences on one fresh design or diff. Explain what you would approve, what you would ask to change, and why. Invite the person to correct the prediction. Record their correction or leave an open thread if the distinction is still unclear.

General principles reach agents through `peerctx-distill`: frequent instructions belong in `context/`, detailed examples in `profile/`. If an answer describes a team policy or a constraint of one project, confirm its scope before proposing to put it in that project's context.

## Recording

After every answer:

1. `peerctx answer add` with the question as you asked it and the answer as the person gave it. Lightly cleaned is fine; keep their words, do not summarize into your own.
2. `--fact <id>` when it covers a minimum fact of the coverage map.
3. `--thread <name>` when it belongs to a thread, such as one hobby (`diving`) or one past job.
4. `--sensitivity`: leave it out to use the domain's default. Ask when unsure: "May agents on a work machine know this?" Rule of thumb: `public` anyone may read it, `professional` fine for employers and clients, `private` only the person's own machines.

When a domain reaches depth 1 (all minimum facts known) or later levels, update it:

```sh
peerctx interview set hobbies --status in-progress --depth 1 --open "diving: next certification"
```

| Depth | Meaning |
| --- | --- |
| 0 | Nothing yet |
| 1 | All minimum facts known |
| 2 | Deepened: the main threads explored |
| 3 | Saturated: the `saturated_when` of the map holds; set `--status saturated` |

A skipped domain gets `--status skipped --note "<reason>"`.

## Check-ins

About every eight answers, and at the end of a domain, summarize what you learned in a few bullet points and ask: "Is this right, anything missing?" Fix what is wrong with `peerctx answer amend`.

## End of a session

When the person wants to stop, or after a long stretch (offer a break every 30 to 40 questions):

1. Summarize the session: domains touched, depth reached, open threads.
2. Show `peerctx coverage`.
3. Save the session to the content repo, only after the person agrees:
   1. Show what changed: `git -C <content repo> status --short` and, if they want, the diff.
   2. Commit only `answers/` and `interview/`, with a message like `Interview: hobbies, rhythm (12 answers)`.
   3. Push, so every machine gets it: `git -C <content repo> pull --rebase`, then `git -C <content repo> push`.
   4. If the pull or push fails (no write access, a conflict, no network), stop and tell the person what happened. Never force-push and never resolve a conflict in their answers on your own.

   The content repo is the `Content` line of `peerctx status`.

## What not to do

- Do not write profile or context files: that is a separate step (distilling) the person starts themselves.
- Do not ask several questions in one message, except a short list of options.
- Do not lecture or give advice during the interview, unless the person asks.
- Do not record anything the person asked you to leave out.
