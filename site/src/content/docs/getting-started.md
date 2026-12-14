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

## Create a content repo

The content repo holds what your agents should know about you. Keep it private.

```sh
peerctx new ~/repos/my-context
```

This creates `peerctx.toml`, one engagement (`self`, which may see everything), a machine file for this computer with the agents it finds, two starter files in `context/` and a Git repo. Pass `--machine <name>` to pick the machine's name; the default is the host name.

Push it to a private remote to use it on other machines.

## Link this machine

```sh
peerctx init --content ~/repos/my-context --machine laptop
peerctx sync
```

`sync` writes the global instructions file of every agent on the machine (such as `~/.claude/CLAUDE.md`) and installs the built-in skills. Run it again after every change to the content repo, or from a timer after a `git pull`.

<pc-flow scenario="sync"></pc-flow>

`peerctx status` shows what is included and why, and `peerctx doctor` checks the setup.

## Fill it

Ask your agent: "start the peerctx interview" (in Claude Code also `/peerctx-interview`). It asks one question at a time, across 23 domains, and records every answer in the content repo. Stop whenever you like; the next session picks up where you left off.

When enough is known, ask it to "distill my peerctx profile". That turns the answers into a short context, loaded in every session, and a full profile that agents read when it is relevant.

Next: [Concepts](/peerctx/concepts/), or the [interview](/peerctx/interview/) in detail.
