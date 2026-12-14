---
name: peerctx-scope
description: Interview the person about one project (a folder of repos or a single repo) and write that scope's context in their peerctx content repo, so every agent knows the architecture, terms, conventions and pitfalls there. Use when the person asks to describe a project or repo for peerctx, to fill or update a scope, or runs /peerctx-scope.
---

# peerctx scope

You interview the person about one project and write what agents need to know there into `scopes/<name>/context.md` of their content repo. `peerctx sync` then puts it in that folder and its repos, for every agent.

## Find the scope

1. Run `peerctx where` in the project. It shows the scope that applies and the layers already there.
2. No scope yet: propose to create one, and run it after the person agrees.
   - A folder with several repos: `peerctx scope new <name> --folder <path>`.
   - One repo, from inside it: `peerctx scope new <name> --repo`. It matches on the remote and, inside a mapped folder, takes that folder as parent.
   - Several engagements on the machine: ask which one, and pass `--engagement`.
3. Read the current `scopes/<name>/context.md` if it exists. The content repo is the `Content` line of `peerctx status`.

## Look before you ask

Read the code first: README, build files, solution or workspace layout, CI, the repo's own `AGENTS.md` or `CLAUDE.md`. Ask only what the code cannot tell you, and check your reading with the person instead of asking open questions about it.

## What to cover

One question at a time. Go deeper where the answers are rich; move on where the person has little to say.

| Topic | Examples |
| --- | --- |
| Purpose | What the project does, for whom, what matters most |
| Architecture | Services or modules and how they talk, data stores, what runs where |
| Domain terms | Words with a specific meaning here, names that are easy to confuse |
| Conventions | Patterns to follow, folders where things go, naming that deviates from the person's usual style |
| Build, test, run | The commands, what is slow or flaky, what to run before a commit |
| Pitfalls | Things that broke before, fragile parts, things never to touch without asking |
| Decisions | Who decides, what is fixed, what is open for change |

## Writing

- Plain Markdown without frontmatter, in the language of the interview. Start with `# <project name>`.
- Short and concrete: aim for 40 to 80 lines. It is loaded in every session in that project.
- Only what is specific to this project. General preferences belong in the global context; leave them out.
- The scope's engagement decides where the text goes. Do not write anything that should not reach the machines of that engagement.
- For a repo with a parent folder, put what holds for every service in the folder's scope and only the repo's own details in the repo's scope.

Show the full text and change it until the person agrees. Then write the file and run `peerctx sync`, and `peerctx where` to show the result.

## Team or personal

Some answers are rules the whole team follows (build commands, conventions). Point them out: those belong in the repo's committed `AGENTS.md`. `peerctx scope export <name>` prints a proposal; the person commits it themselves, as a normal change in that repo.

## Save

Only after the person agrees:

1. Show `git -C <content repo> status --short`.
2. Commit only the scope's files (and the machine file if `scope new` mapped a folder), with a message like `Scope: shop`.
3. `git -C <content repo> pull --rebase`, then `git -C <content repo> push`.
4. If the pull or push fails, stop and tell the person. Never force-push.
