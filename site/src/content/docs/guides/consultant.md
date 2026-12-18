---
title: A consultant with several clients
description: One content repo for your own company and several clients, without one client seeing another's context or your private life.
sidebar:
  order: 1
---

You run your own company and work for several clients, each on its own laptop or in its own folders. You want one content repo, but a client's machine should see only your professional context and that client's projects.

## Manage engagements from the CLI

Available in development builds after v0.13.1. On a linked computer, run `peerctx engagement add` for guided setup, or use these examples.

```sh
peerctx engagement add acme --disclosure professional
peerctx engagement assign acme
peerctx engagement edit acme --context "Include the ticket number in each PR."
peerctx engagement list
```

Adding an engagement creates its settings. Assigning it to this computer can immediately change what the next sync includes globally. The ticket rule applies only to [matching projects](/scopes/). The `--context` option replaces the entire engagement instructions file. Check the diff before approving it.

Each change shows the impact before you save. Check the global disclosure level and the instructions, profile files and skills that would change. For another registered computer, use `peerctx engagement assign acme --machine laptop`. The preview lists possible project matches there because only the laptop can inspect its checkouts.

Review `peerctx sync --dry-run` and run `peerctx sync` to apply locally. Commit and push the reviewed changes in your content repo to share them.

### Change or retire a client

```sh
peerctx engagement edit acme --disclosure public
peerctx engagement assign acme --detach
peerctx engagement remove acme
```

Detaching a restrictive engagement can allow private context back into global instructions. A computer needs at least one engagement. Unmap any dependent folders first. Use `list` to find the remaining machines, scopes and targeted skills. Reassign or remove those references before deleting the engagement. Removal includes the optional `context.md`. Git history can still contain it.

## One engagement per client

```text
engagements/
  self/engagement.toml      disclosure = "private"
  acme/engagement.toml      disclosure = "professional"
  globex/engagement.toml    disclosure = "professional"
  acme/context.md           how Acme works: their process, tools, contacts' roles
```

`engagements/<name>/context.md` is optional. It goes into every scope of that engagement, never into the global file.

## One machine per laptop

```toml
# machines/acme-laptop.toml
engagements = ["acme"]
agents = ["claude"]
repo_roots = ["~/repos"]

# machines/home.toml
engagements = ["self", "acme", "globex"]
agents = ["claude", "codex"]
repo_roots = ["~/repos"]
```

The global file follows the strictest engagement on the machine. On `acme-laptop` that is `professional`, so files marked `private` stay out of the generated instructions. On `home` the strictest is also `professional`, because the client engagements are there too: private context is omitted from the generated instructions there too. The full source remains in the Git clone. [Work laptop setup](/guides/work-laptop/).

If you want your private context at home and still work for clients there, keep client work in a separate machine entry, such as a container or a second user account with its own `peerctx init`.

## Scopes per client

Each client's projects are scopes of that client's engagement:

```toml
# scopes/acme-shop/scope.toml
kind = "folder"
engagement = "acme"
```

A scope only applies on machines with its engagement. On `acme-laptop`, Globex's scopes do not exist; on `home`, each scope stays in its own folders and repos.

## Check

`peerctx status` on each machine shows which files are in and which are left out, and why. `peerctx where` in a project shows exactly which layers apply there.
