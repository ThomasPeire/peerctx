---
title: Share a rule between computers
description: Publish a rule from one computer and check that Claude receives it on another.
---

These terminal examples use Linux or macOS. Run `peerctx status` for the path to your private content repo. Replace `~/repos/my-context` below with that path.

Suppose you want Claude to list the tests it ran in every summary. Edit a source file in your content repo. `~/.claude/CLAUDE.md` is the output peerctx generates. The same source rule reaches the other assistants configured on that machine.

## Publish the rule

On the computer where you edit your rules, open the source file in your content repo.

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

## Verify the rule on the receiving computer

On the other computer, open the checkout of the same content repo and apply the published change.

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

[Schedule the receiving computer](/guides/autosync/) if you want it to apply future pushes automatically.
