---
title: Getting started
description: Save one preference, see which file your assistant reads and try it in a new chat.
---

By the end of this guide, you can ask a question in English and get an explanation in Dutch with code comments in English. You can substitute your own languages. All you need for this example is one computer and one coding assistant.

You'll work in two places. **In your terminal**, you run commands like `peerctx sync` to update files. **In your coding assistant**, you start a new chat to see how it uses those files.

| Where are you starting? | Start here |
| --- | --- |
| First time using peerctx | [Set up machine-01](#install) |
| My assistant already has an instructions file | [Keep my existing instructions](#i-already-have-instructions) |
| I already have a private peerctx repo | [Connect machine-02](/guides/connect/) |

## Install

On your first computer, [install peerctx](/install/). You'll also need Git and at least one of Claude Code, Codex or Antigravity. Open a new terminal and run `peerctx --version`. You should see the installed version.

## Create a content repo

Your **content repo** is a folder where you keep the original instructions. Git can track changes to the folder. You can keep it entirely on this computer.

In your terminal, go to the folder where you want to keep your preferences. These commands create a new folder called `my-context`, enter it and tell peerctx to use it on this computer. We call this computer `machine-01`.

```sh
peerctx new my-context --machine machine-01
cd my-context
peerctx init --content . --machine machine-01
```

In the new `my-context` folder, open `context/20-working-with-me.md` in a text editor. The `.md` ending means it's a Markdown file, a plain text file with simple formatting. Keep the settings at the top. Add this line immediately below `# Working with me`, above the example that starts with `<!--`.

```markdown
- Answer in Dutch, but write code comments in English.
```

<span id="link-this-machine"></span>

## Apply the first rule

Save the file. Back in the same terminal, preview what peerctx would write.

```sh
peerctx sync --dry-run
```

If you see `conflict`, follow [the existing-instructions steps](#i-already-have-instructions) before continuing. Otherwise apply the rule and check the setup.

```sh
peerctx sync
peerctx doctor
```

### Check the result

Open the file for your assistant and search for `Answer in Dutch`. The `~` stands for your user folder.

| Assistant | File peerctx writes |
| --- | --- |
| Codex | `~/.codex/AGENTS.md` |
| Claude Code | `~/.claude/CLAUDE.md` |
| Antigravity | `~/.gemini/AGENTS.md` |

Now open a **new chat** in that assistant on this computer. Ask it the following question.

> Write a Python line that adds two numbers, include a code comment and explain the line.

Look for an English comment such as `# Add the two numbers` and a Dutch explanation such as “Deze regel telt de twee getallen op.” The exact wording can vary. If the rule is missing from the file, run `peerctx status` and check which assistants are listed.

**You can stop here.** To change the rule later, edit the original in `my-context` and run `peerctx sync` again. The same sync also installs optional [skills for specific tasks](/concepts/#instructions-and-skills).

### I already have instructions

On **machine-01**, [install peerctx](/install/) and complete the [create and link steps](#create-a-content-repo) if needed. If you already linked this machine, run `peerctx status` to find the content repo. Run `peerctx sync --dry-run` to identify the exact files marked `conflict`.

1. Make a backup of each conflicting file outside both the content repo and your agent's instructions folders. Open the backup and check it contains your original instructions.
2. Copy the rules you want to share into `context/20-working-with-me.md`. Keep the settings between the two `---` lines. Put private rules in a separate file marked `sensitivity: private`. Keep team and project rules [with their project](/scopes/).
3. After checking the backups, move the conflicting originals out of the generated paths. Run `peerctx sync --dry-run` again. Once the planned changes look right, run `peerctx sync` and inspect the generated files for your rules.

## Share the repo

This step is for sharing preferences between computers. `peerctx sync` updates files on the computer where you run it. Git transfers your saved preferences between computers. Your chat history stays with the assistant.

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

Follow [Connect a computer](/guides/connect/) to link your second computer to the private repo. You can [enable automatic receiving](/guides/autosync/) so it picks up future changes after you publish them.

### Add an agent to a machine you already registered

[Enable another assistant on an existing machine](/guides/connect/#add-an-agent-later).

<span id="fill-it"></span>

## Let your assistant interview you

After syncing, open a fresh session in Claude Code, Codex or Antigravity on the linked computer. Use an agent enabled for that machine and say **“Start the peerctx interview.”** Stop whenever you like. Run `peerctx coverage` to see what has been recorded. Ask **“Distill my peerctx profile”** when you want the approved answers turned into instructions, then run `peerctx sync`. [The interview](/interview/).
