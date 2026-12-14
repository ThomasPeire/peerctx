---
title: Compared to other approaches
description: peerctx next to a hand-written CLAUDE.md or AGENTS.md, dotfiles, and spec frameworks.
---

| | Hand-written `CLAUDE.md`/`AGENTS.md` | Dotfiles manager | Spec frameworks | peerctx |
| --- | --- | --- | --- | --- |
| One source for several agents | No: one file per agent | Yes, if you template it | Per project | Yes |
| Across machines | Copy by hand | Yes | Per repo | Yes, from a Git repo |
| Less on a work machine | By hand | With templates and conditions | No | Sensitivity per file, disclosure per engagement |
| Per project, across a folder of repos | Per repo, committed | No | Per repo | Scopes, outside the team's files |
| Filled by | You, from scratch | You | You, per feature | An interview, then distilling |
| Keeps itself up to date | No | No | No | Gaps, `peerctx-learn`, refresh |

## When to use what

**A hand-written file** is the right start for one agent on one machine. It costs nothing and is easy to read. It stops working when you have several agents, several machines, or a work laptop that should not see everything.

**A dotfiles manager** such as chezmoi syncs files across machines well, with templates for differences. It does not know what is in the files: you write the context yourself, and keeping private content off a work machine is up to your templates. peerctx can live next to it: let the dotfiles manager install peerctx, and peerctx manage the agent files.

**Spec frameworks** describe what to build in a project: requirements, plans, tasks. They answer "what are we building", not "who am I and how do I work". They combine well with peerctx: the spec in the repo, you in peerctx.

**peerctx** is for when you want every agent to know you, on every machine, with control over what reaches where, and without writing it all yourself.
