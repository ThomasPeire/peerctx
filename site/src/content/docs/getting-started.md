---
title: Getting started
description: Install peerctx, create a content repo, link a machine and sync your agents.
---

You need Git and at least one agent: Claude Code, Codex or Antigravity.

## Install

Download the archive for your platform from the [latest release](https://github.com/ThomasPeire/peerctx/releases/latest): Linux (x86_64), macOS (Apple silicon and Intel) or Windows (x86_64). Each archive has a `.sha256` file next to it. Put the `peerctx` binary on your `PATH`.

Track the first WinGet release in the [catalog submission](https://github.com/microsoft/winget-pkgs/pull/506867). On Windows x64, use the release ZIP until `winget show --id ThomasPeire.peerctx --exact --source winget` lists the package. Extract `peerctx.exe` into a folder on your `PATH` and run `peerctx --version`.

Once the package appears in the catalog, install it with WinGet. Use the upgrade command for subsequent WinGet releases.

```powershell
winget install --id ThomasPeire.peerctx --exact --source winget
winget upgrade --id ThomasPeire.peerctx --exact --source winget
```

Or build it with Rust:

```sh
git clone https://github.com/ThomasPeire/peerctx.git
cargo install --path peerctx/crates/peerctx
```

`cargo install --git` does not work: the repository uses SHA-256 object IDs, which the Git library in Cargo cannot read yet.

## Create a content repo

The content repo holds what your agents should know about you. Keep it private.

```sh
peerctx new my-context --machine laptop
```

This creates `peerctx.toml`, one engagement (`self`, which may see everything), a machine file for this computer with the agents it finds, two starter files in `context/` and a Git repo. The example names this machine `laptop`. Use the same name in the next step.

Push it to a private remote to use it on other machines.

## Link this machine

```sh
peerctx init --content my-context --machine laptop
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

Use the same private content repo on both computers. For example, to give Codex on your own virtual machine the preferences you saved on your laptop:

1. In the content repo on your laptop, register the VM and share its settings.

   ```sh
   peerctx machine add vm --engagement self --agent codex
   git add -- machines/vm.toml
   git commit -m "Register my VM" -- machines/vm.toml
   git push
   ```

   The command creates `machines/vm.toml`. Your laptop keeps its own settings. The `self` engagement is for your personal machine. For a work VM, choose its work engagement instead.

   If your installed version lacks `machine add` (including v0.6.0), create `machines/vm.toml` with these two lines, then use the same Git commands above.

   ```toml
   engagements = ["self"]
   agents = ["codex"]
   ```

2. On the VM, install peerctx and clone that private repo. From inside the clone, run:

   ```sh
   peerctx init --content . --machine vm
   peerctx sync
   ```

3. When you change a preference on the laptop, commit and push the update. In the VM’s clone, run `git pull --ff-only` and then `peerctx sync`. Open a new Codex chat to use the updated instructions.
