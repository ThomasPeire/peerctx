---
title: Getting started
description: Install peerctx, create a content repo, link a machine and sync your agents.
---

You need Git and at least one agent: Claude Code, Codex or Antigravity.

## Install

Download the archive for your platform from the [latest release](https://github.com/ThomasPeire/peerctx/releases/latest): Linux (x86_64), macOS (Apple silicon and Intel) or Windows (x86_64). Each archive has a `.sha256` file next to it. Put the `peerctx` binary on your `PATH`.

Or build it with Rust:

```sh
git clone https://github.com/ThomasPeire/peerctx.git
cargo install --path peerctx/crates/peerctx
```

`cargo install --git` does not work: the repository uses SHA-256 object IDs, which the Git library in Cargo cannot read yet.

Already installed? See [Update peerctx](/peerctx/guides/update/) to upgrade each computer.

## Create a content repo

Start on **machine-01**, your existing computer. The content repo holds what your agents should know about you. Keep it private.

```sh
peerctx new my-context --machine machine-01
```

This creates `peerctx.toml`, one engagement (`self`, which may see everything), a machine file for this computer with the agents it finds, two starter files in `context/` and a Git repo. Use the same machine name in the next step.

Push it to a private remote to use it on other machines.

## Link this machine

On **machine-01**, link this checkout and apply its instructions.

```sh
peerctx init --content my-context --machine machine-01
peerctx sync
```

`sync` writes the global instructions file of every agent on the machine (such as `~/.claude/CLAUDE.md`) and installs the built-in skills. Run it again after every change to the content repo, or from a timer after a `git pull`.

<pc-flow scenario="sync"></pc-flow>

`peerctx status` shows what is included and why, and `peerctx doctor` checks the setup.

## Fill it

Ask your agent: "start the peerctx interview" (in Claude Code also `/peerctx-interview`). It asks one question at a time, across 23 domains, and records every answer in the content repo. Stop whenever you like; the next session picks up where you left off.

When enough is known, ask it to "distill my peerctx profile". That turns the answers into a short context, loaded in every session, and a full profile that agents read when it is relevant.

Next: [Concepts](/peerctx/concepts/), or the [interview](/peerctx/interview/) in detail.

## Add another computer

**machine-01** is the computer already using peerctx. **machine-02** is the computer you want to add. Both can be laptops, desktops or VMs. These are example names you choose in peerctx. If your first computer already has a name, keep using it.

### On machine-01, register machine-02

Open your private content repo on **machine-01**. Choose the assistants you use on **machine-02**. For Claude Code and Codex together, repeat `--agent` in the same command.

```sh
peerctx machine add machine-02 --engagement self --agent claude --agent codex
```

For just Codex, use only `--agent codex`. To include Antigravity too, add `--agent antigravity`. The `self` engagement is for a personal computer. For a work computer, use its work engagement.

If your version lacks `machine add` (including v0.6.0), create `machines/machine-02.toml` on **machine-01** with the following contents instead.

```toml
engagements = ["self"]
agents = ["claude", "codex"]
```

Still on **machine-01**, publish the new machine entry.

```sh
git add -- machines/machine-02.toml
git commit -m "Register machine-02" -- machines/machine-02.toml
git push
```

### On machine-02, link the shared repo

[Install peerctx](#install) and the assistants you selected on **machine-02**. Clone the same private content repo. Run these commands inside that clone.

```sh
peerctx init --content . --machine machine-02
peerctx sync
peerctx doctor
```

Open a new chat in Claude Code or Codex on **machine-02** to use the shared preferences. You only need to link this computer once.

### Add an agent to a machine you already registered

For example, to add Antigravity on **machine-02**, open `machines/machine-02.toml` in the content repo on **machine-01**. Extend the existing `agents` line and keep the other settings in the file.

```toml
agents = ["claude", "codex", "antigravity"]
```

On **machine-01**, commit that file and push it. On **machine-02**, install Antigravity, then run these commands inside the content repo.

```sh
git pull --ff-only
peerctx sync
peerctx doctor
```

The same pull and sync also pick up later changes to your preferences. If you have configured a timer on **machine-02** to run both commands, it picks them up automatically.
