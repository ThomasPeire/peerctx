---
title: Getting started
description: Create a content repo, apply your first rule and verify the generated instructions.
---

Start with one review convention on your first machine. Once you've verified the generated files, you can share the same configuration across machines.

| Where are you starting? | Start here |
| --- | --- |
| First time using peerctx | [Set up your first computer](#install) |
| My assistant already has an instructions file | [Keep my existing instructions](#i-already-have-instructions) |
| I already have a private peerctx repo | [Connect another computer](/guides/connect/) |

## Install

[Install peerctx](/install/) and verify the installation with `peerctx --version`. You'll need Git and at least one supported agent (Claude Code, Codex or Antigravity).

## Create a content repo

Your **content repo** holds the source instructions, skills and machine settings. The examples use `desktop` for your first computer and `laptop` for the one you add later. Choose your own names and use them consistently.

```sh
peerctx new my-context --machine desktop
cd my-context
peerctx init --content . --machine desktop
```

In `context/20-working-with-me.md`, add a rule under `# Working with me`, outside the commented example.

```markdown
- Lead code reviews with the highest-risk finding.
```

<span id="link-this-machine"></span>

## Apply the first rule

The link you created with `init` tells peerctx to read this folder and `machines/desktop.toml`. From there it selects rules and writes them to the home folder of the current user. [Follow a rule and a skill from Git to their destinations](/where-files-go/).

Preview the generated files.

```sh
peerctx sync --dry-run
```

If you see `conflict`, follow [the existing-instructions steps](#i-already-have-instructions) before continuing. Otherwise apply the rule and check the setup.

```sh
peerctx sync
peerctx doctor
```

### Check the result

Check that the review rule appears in the generated file for each configured agent.

| Assistant | File peerctx writes |
| --- | --- |
| Codex | `~/.codex/AGENTS.md` |
| Claude Code | `~/.claude/CLAUDE.md` |
| Antigravity | `~/.gemini/AGENTS.md` |

Start a fresh session and ask the agent to review a diff. If the rule is missing, check the configured agents and file status with `peerctx status`. Make future edits in the content repo and rerun `peerctx sync`.

Sync also installs [skills](/concepts/#instructions-and-skills) for specific tasks, including the optional [interview](/interview/#start).

### I already have instructions

On your first computer, [install peerctx](/install/) and complete the [create and link steps](#create-a-content-repo) if needed. If you already linked this machine, run `peerctx status` to find the content repo. Run `peerctx sync --dry-run` to identify the exact files marked `conflict`.

1. Make a backup of each conflicting file outside both the content repo and your agent's instructions folders. Open the backup and check it contains your original instructions.
2. Copy the rules you want to share into `context/20-working-with-me.md`. Keep the settings between the two `---` lines. Put private rules in a separate file marked `sensitivity: private`. Keep team and project rules [with their project](/scopes/).
3. After checking the backups, move the conflicting originals out of the generated paths. Run `peerctx sync --dry-run` again. Once the planned changes look right, run `peerctx sync` and inspect the generated files for your rules.

## Share the repo

`peerctx sync` applies your configuration locally. To share it across machines, push the content repo to a private Git remote.

From your first computer, [create an empty private GitHub repo](https://github.com/new) named `my-context`. Leave the README, license and .gitignore options empty. In the local `my-context` folder, replace `YOUR-ACCOUNT` with the account that owns it. Git may prompt you to sign in.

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

Follow [Connect a computer](/guides/connect/) to link your second computer to the private repo. You can [enable automatic receiving](/guides/autosync/) so it picks up future changes after you publish them.

### Add an agent to a machine you already registered

[Enable another assistant on an existing machine](/guides/connect/#add-an-agent-later).

<span id="fill-it"></span>

## Let your assistant interview you

After syncing, open a fresh session in Claude Code, Codex or Antigravity on the linked computer. Use an agent enabled for that machine and say **“Start the peerctx interview.”** Stop whenever you like. Run `peerctx coverage` to see what has been recorded. Ask **“Distill my peerctx profile”** when you want the approved answers turned into instructions, then run `peerctx sync`. [The interview](/interview/).
