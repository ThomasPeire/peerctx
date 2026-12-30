---
title: The interview
description: How the interview fills your content repo, how to resume it, and how agents feed back what they learn.
---

The interview is a skill that peerctx installs for every agent. The agent does the talking; the `peerctx` CLI stores every answer, so the content repo stays valid and nothing depends on one chat.

## Start

On the linked computer, run `peerctx sync` to install the skill for the agents listed by `peerctx status`. Open a fresh local session in one of those agents (Claude Code, Codex or Antigravity) and say **“Start the peerctx interview.”** In Claude Code you can also type `/peerctx-interview`. The agent explains what will happen and asks one question at a time.

A chat that only has access to its own memory cannot discover the skills installed on your computer. If your assistant says it cannot find peerctx, [check the local agent and skill file](/troubleshooting/#my-chat-cannot-find-the-interview).

## Coverage maps

The interview covers 23 domains, such as identity, values, communication, autonomy, code style, testing, git workflow, hobbies and health. Each has a coverage map built into peerctx: the minimum facts to know, how to go deeper, and when the domain is saturated. A map is not a fixed list of questions. If you mention diving, the next questions are about diving.

| Depth | Meaning |
| --- | --- |
| 0 | Nothing yet |
| 1 | The minimum facts are known |
| 2 | Deepened: the main threads explored |
| 3 | Saturated |

The interview goes breadth first: every domain to depth 1 before going deeper anywhere, unless you want otherwise. Some domains are optional and only offered.

## Explore architecture and clean code

The expanded architecture and code-style scenarios below are available since v0.14.0.

Ask your agent, “Interview me about architecture and clean code. Start with a design decision.” You can go straight to that topic. For example, the agent might ask when two features should share validation, how to recover from a failed event, or whether splitting a method to reduce cognitive complexity makes the code easier to review. After exploring trade-offs, try a fresh example and compare the agent's review with yours.

You can inspect the prompts with `peerctx bank show architecture` and `peerctx bank show code-style`. General answers feed your context and profile through distillation. In a C# style interview, stack-specific guidance goes in `stacks/dotnet/principles.md` for agents working in scopes that use that stack. Formatting choices such as indentation generate `.editorconfig` settings. A rule for just one project belongs in its scope.

## Resume

Stop whenever you like. `peerctx coverage` shows per domain what is known, the missing facts, open threads and the next domain. The next session reads it and continues without asking twice.

```console
$ peerctx coverage
Domain           Group                 Facts Depth  Answers  Last        Status
identity         Who I am                5/5 ●●○         11  2026-12-14  in progress
values           Who I am                1/5 ●○○          2  2026-12-14  in progress
...
Next: values
```

## Privacy

Each answer gets a sensitivity, by default the one of its domain. The agent asks when unsure ("may agents on a work machine know this?"). It never asks for secrets or for confidential details of employers or clients, and it records nothing you ask it to leave out.

At the end of a session the agent shows what changed and, only after you agree, commits the answers and pushes them. That machine needs write access to the content repo, and whoever can push there shapes the context of all your agents: read the diff before you agree.

## Distilling

Ask "distill my peerctx profile" (`/peerctx-distill`). The skill turns answers into context and profile files, each citing its sources, and peerctx checks that no file is less sensitive than its sources. See [Concepts](/concepts/#from-answers-to-context).

## Learning from use

Agents learn while they work. peerctx brings that back in three ways.

<pc-flow scenario="learn"></pc-flow>

| Way | How |
| --- | --- |
| Gaps | When an agent has to guess something about you, it records the guess with `peerctx gap add <domain> --question … --why …`. The global file tells it to. The next interview session starts with those domains. You can [share questions between computers](/guides/autosync/#share-interview-questions) |
| Feedback and memory | The `peerctx-learn` skill finds rules in the session, the agent's memory and project instructions, and proposes for each where it belongs: an answer, a stack, a scope or the team's file. It changes nothing without your agreement |
| Refresh | Answers older than their domain's refresh period show up in `coverage`. The interview reads them back and asks whether they still hold |

## Keep a correction for future chats

Try giving ordinary feedback during a review, such as **“For future code reviews, put the findings first.”** When a preference applies across projects, the generated instructions tell the assistant to offer to save it with `peerctx-learn`. The assistant proposes where it belongs and waits for your approval. You can also ask **“Use peerctx-learn to remember this correction.”** A request limited to the current review stays in that chat.

An approved project rule reaches its project at the next sync. For a preference saved as an interview answer, ask **“Use peerctx-distill to turn my answer into instructions.”** Review the proposed text, then apply it locally.

```sh
peerctx sync
```

Start a new chat to try the preference. When you approve publishing, the assistant can commit and push the source changes. The other computer picks them up on its next pull and sync.
