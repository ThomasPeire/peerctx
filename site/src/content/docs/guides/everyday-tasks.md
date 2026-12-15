---
title: Everyday tasks
description: Share a Claude instruction with another computer, add a project rule, save feedback, or keep personal notes out of work chats.
sidebar:
  order: 0
---

These examples use a terminal on Linux or macOS. Run `peerctx status` to find your content repo on the **Content** line. The examples call it `~/repos/my-context`. Replace that path with yours.

## Add a Claude instruction and share it with another computer

Suppose you want Claude to list the tests it ran in every summary. Edit a source file in your content repo. `~/.claude/CLAUDE.md` is the output peerctx generates. The same source rule reaches the other assistants configured on that machine.

**On machine-01**, the computer where you decide on the rule, open a file for your handwritten preferences.

```sh
cd ~/repos/my-context
git pull --ff-only
nano context/25-my-rules.md
```

For a new file, enter the following text. If the file already exists, append only the bullet under its existing heading. Save and exit the editor.

```markdown
---
sensitivity: professional
---
# Working preferences

- When you summarize a change, list the tests you ran.
```

Apply it locally, review the change, then publish it.

```sh
peerctx sync
git add -- context/25-my-rules.md
git diff --cached -- context/25-my-rules.md
git commit --only -m "Record my preference for test summaries" -- context/25-my-rules.md
git push
```

**On machine-02**, the second computer already linked to the same repo, fetch and apply the change.

```sh
cd ~/repos/my-context
git pull --ff-only
peerctx sync
```

If Claude is enabled there and the machine accepts professional context, this prints the rule Claude will read in a new chat.

```sh
grep -F 'list the tests you ran' ~/.claude/CLAUDE.md
```

**What happens automatically?** Each `peerctx sync` writes the eligible files for all configured assistants on that computer. Git transfers the change when you push and pull. A scheduled pull and sync on the receiving computer can do those last two commands for you. Installing peerctx alone does not schedule them or publish local edits.

## Connect a new laptop or VM

**On machine-01** (your existing computer), open the content repo. Register **machine-02** (your new computer) with the agents it will use. Repeat `--agent` to choose more than one. For v0.6.0, use the [machine file example](/peerctx/getting-started/#add-another-computer) for the first command.

```sh
peerctx machine add machine-02 --engagement self --agent claude --agent codex
git add -- machines/machine-02.toml
git commit -m "Register machine-02" -- machines/machine-02.toml
git push
```

**On machine-02**, install peerctx and your selected assistants. Clone the same private repo and run these commands inside the clone.

```sh
peerctx init --content . --machine machine-02
peerctx sync
peerctx doctor
```

Your interview answers are already in the repo. Later, you can [add another assistant to machine-02](/peerctx/getting-started/#add-an-agent-to-a-machine-you-already-registered) or [update the CLI on either computer](/peerctx/guides/update/).

## Keep a rule in one project

In the project checkout, use `where` to see which rules already apply. For a repo called shop with a Git remote, create a scope if it has none.

```sh
cd ~/repos/shop
peerctx where
peerctx scope new shop --repo
```

Ask your assistant **“Use peerctx-scope. Record that we run the checkout tests before changing payments.”** It reads the repo, shows you the proposed instructions and writes the approved text to `scopes/shop/context.md` in your content repo. The assistant runs sync after you approve. You can also apply the rule and inspect it yourself from the project checkout.

```sh
peerctx sync --here
peerctx where
```

When you approve publishing, the assistant can commit and push the scope through your content repo. On the other machine, pull that repo first. In another clone with a matching remote and engagement, `peerctx sync --here` applies the same instructions. A scheduled full sync also discovers new clones under configured search folders. [Repo discovery](/peerctx/scopes/#matching-on-every-machine).

## Keep personal notes out of work chats

Set the notes’ `sensitivity` to `private` and the work engagement’s `disclosure` to `professional`. Assign that engagement to the work laptop. Check the filter and apply it on the work laptop.

```sh
peerctx status
peerctx sync
```

Look for the personal notes marked `-` in the status output. Sync then leaves them out of the generated instructions. The Git clone itself still contains the source files. [Work laptop configuration](/peerctx/guides/work-laptop/).

## Keep a correction for future chats

In the conversation where you gave feedback, say **“Use peerctx-learn to remember this correction. Show me where it belongs.”** The assistant proposes a destination and asks for approval. A project rule can reach that project at the next sync. For a correction saved as a personal interview answer, ask **“Use peerctx-distill to turn my answer into instructions”**, review the text, then apply it locally.

```sh
peerctx sync
```

Start a new chat to try the preference. When you approve publishing, the assistant can commit and push the source changes. The other computer picks them up on its next pull and sync. [Learning from use](/peerctx/interview/#learning-from-use).
