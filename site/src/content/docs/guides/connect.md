---
title: Connect a computer or an agent
description: Register machine-02 on your first computer, link its clone and verify your shared preferences.
---

**machine-01** already uses your private content repo. **machine-02** is the computer you want to add. Either can be a laptop, desktop or VM. Keep your existing machine names if you already chose them. For an employer's computer, [choose what may reach the device](/peerctx/guides/work-laptop/) before cloning anything.

## On machine-01, register machine-02

In your private content repo on **machine-01**, create `machines/machine-02.toml`. This is the setup for release **v0.6.0**.

```toml
engagements = ["self"]
agents = ["claude", "codex"]
```

List the assistants you want on **machine-02**. Use `["codex"]` for just Codex, or include `"antigravity"` for Antigravity. Use the existing work engagement instead of `self` on a work computer.

<details>
<summary>Building from main? Create the same entry with a command.</summary>

If `peerctx machine add --help` is available, this command creates the file above. Repeat `--agent` for each assistant.

```sh
peerctx machine add machine-02 --engagement self --agent claude --agent codex
```

</details>

Still on **machine-01**, publish the entry.

```sh
git add -- machines/machine-02.toml
git commit -m "Register machine-02" -- machines/machine-02.toml
git push
```

## On machine-02, link the clone

[Install peerctx](/peerctx/install/), Git and the selected assistants. From a terminal on **machine-02**, clone your private repo. Replace the URL with the one from your repo's **Code** menu. If you already cloned it, open that folder and run `git pull --ff-only` instead of cloning again.

```sh
git clone https://github.com/YOUR-ACCOUNT/my-context.git
cd my-context
peerctx init --content . --machine machine-02
peerctx sync --dry-run
```

If the preview shows a conflict, [keep your existing instructions](/peerctx/troubleshooting/#sync-reports-a-conflict) first. Then apply and check.

```sh
peerctx sync
peerctx doctor
```

Open the generated instructions for Claude (`~/.claude/CLAUDE.md`) or Codex (`~/.codex/AGENTS.md`) on **machine-02**. Look for the same rule you verified on **machine-01**, such as `list the tests you ran`. Start a new chat. [All agent paths](/peerctx/reference/agents/).

## Add an agent later

On **machine-01**, edit the existing `agents` line in `machines/machine-02.toml`. For example, to keep Claude and Codex and add Antigravity:

```toml
agents = ["claude", "codex", "antigravity"]
```

Commit and push that file from **machine-01** as above. On **machine-02**, install the new agent. If it already has an instructions file, [import your rules first](/peerctx/getting-started/#i-already-have-instructions) when the sync preview reports a conflict. Run these commands inside the private repo.

```sh
git pull --ff-only
peerctx sync --dry-run
peerctx sync
peerctx doctor
```

For subsequent changes, you can [schedule the pull and sync](/peerctx/guides/autosync/) on **machine-02**.
