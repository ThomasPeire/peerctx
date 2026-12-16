---
title: Getting started
description: Set up your first computer, keep the instructions you already use, or connect a new computer to your existing preferences.
---

| Where are you starting? | Start here |
| --- | --- |
| First time using peerctx | [Set up machine-01](#install) |
| My assistant already has an instructions file | [Keep my existing instructions](#i-already-have-instructions) |
| I already have a private peerctx repo | [Connect machine-02](/guides/connect/) |

## Install

On **machine-01**, your first computer, [install the CLI for your operating system](/install/). Have Git and at least one supported assistant installed. Run `peerctx --version` in a new terminal before continuing.

## Create a content repo

On **machine-01**, open a terminal in the folder where you keep your repos. The following commands create a local content repo, detect your installed assistants and link this computer to it. `machine-01` is an example name.

```sh
peerctx new my-context --machine machine-01
cd my-context
peerctx init --content . --machine machine-01
```

Open `context/20-working-with-me.md` in your editor. Keep the existing frontmatter and add a rule below the heading, for example:

```markdown
- In change summaries, list the tests you ran.
```

<span id="link-this-machine"></span>

## Apply the first rule

From the same terminal on **machine-01**, preview the files peerctx will write.

```sh
peerctx sync --dry-run
```

If you see `conflict`, follow [the existing-instructions steps](#i-already-have-instructions) before continuing. Otherwise apply the rule and check the setup.

```sh
peerctx sync
peerctx doctor
```

Open the instructions file for an agent you selected and search for `list the tests you ran`. For Claude Code, open `~/.claude/CLAUDE.md`; for Codex, open `~/.codex/AGENTS.md`. On Windows, `~` means your user folder. Open a new assistant chat to use the rule. [Paths for all agents](/reference/agents/).

### I already have instructions

On **machine-01**, [install peerctx](/install/) and complete the [create and link steps](#create-a-content-repo) if needed. If you already linked this machine, run `peerctx status` to find the content repo. Run `peerctx sync --dry-run` to identify the exact files marked `conflict`.

1. Make a backup of each conflicting file outside both the content repo and your agent's instructions folders. Open the backup and check it contains your original instructions.
2. Copy the rules you want to share into `context/20-working-with-me.md`. Keep its frontmatter. Put private rules in a separate file marked `sensitivity: private`. Keep team and project rules [with their project](/scopes/).
3. After checking the backups, move the conflicting originals out of the generated paths. Run `peerctx sync --dry-run` again. Once the planned changes look right, run `peerctx sync` and inspect the generated files for your rules.

## Share the repo

On **machine-01**, [create an empty private GitHub repo](https://github.com/new) named `my-context`. Leave the README, license and .gitignore options empty. In the local `my-context` folder, replace `YOUR-ACCOUNT` with the account that owns it. Git may prompt you to sign in.

```sh
git add .
git diff --cached
git commit -m "Save my initial agent preferences"
git branch -M main
git remote add origin https://github.com/YOUR-ACCOUNT/my-context.git
git push -u origin main
```

Open your private repo on GitHub and check that `context/20-working-with-me.md` contains the rule. If your repo already has commits and a remote, use its existing branch and push your reviewed changes.

## Add another computer

<span id="on-machine-01-register-machine-02"></span>
<span id="on-machine-02-link-the-clone"></span>

Follow [Connect machine-02](/guides/connect/) to register the second computer on **machine-01**, clone the private repo on **machine-02** and verify the same rule there.

### Add an agent to a machine you already registered

[Enable another assistant on an existing machine](/guides/connect/#add-an-agent-later).

## Fill it

After syncing, open a fresh session in Claude Code, Codex or Antigravity on the linked computer. Use an agent enabled for that machine and say **“Start the peerctx interview.”** Stop whenever you like. Run `peerctx coverage` to see what has been recorded. Ask **“Distill my peerctx profile”** when you want the approved answers turned into instructions, then run `peerctx sync`. [The interview](/interview/).
