---
title: A product with several repos
description: Context for a folder of services and for each service, for every agent, without touching the team's files.
sidebar:
  order: 2
---

A product lives in one folder with a repo per service:

```text
~/repos/acme/shop/
  orders/      git@example.com:acme/shop-orders.git
  payments/    git@example.com:acme/shop-payments.git
  web/         git@example.com:acme/shop-web.git
```

You want agents to know the architecture across the services, and the details of each service, without committing personal notes into the team's repos.

## Create the scopes

```sh
peerctx scope new shop --folder ~/repos/acme/shop --engagement acme
cd ~/repos/acme/shop/orders
peerctx scope new shop-orders --repo
```

The first command creates `scopes/shop/` and maps the folder in this machine's file. The second matches the repo on `*/shop-orders.git` and, because the repo lies in the mapped folder, makes `shop` its parent.

## Fill them

Ask your agent to run the `peerctx-scope` skill in the folder: it reads the code and interviews you about purpose, architecture, domain terms, conventions, build and test, and pitfalls. Put what holds for every service in `shop`, and only the service's own details in `shop-orders`. Then:

```sh
peerctx sync
peerctx where
```

## What every agent sees

| Agent working in | Gets |
| --- | --- |
| `shop/` itself | `shop/AGENTS.md` (and `CLAUDE.md` importing it) |
| `shop/orders/`, Claude Code | The folder's `CLAUDE.md` above, plus `.claude/rules/peerctx.md` with the `shop-orders` context |
| `shop/orders/`, Codex | `AGENTS.override.md`: the repo's own `AGENTS.md` on top, then `shop-orders`, `shop` and the engagement |
| `shop/payments/` without its own scope | The `shop` layers, through the same side doors |

`git status` stays clean in every repo, and a new worktree gets the side doors through the `post-checkout` hook. If the product uses .NET, add `stacks = ["dotnet"]` to the folder scope: the folder then also gets your `.editorconfig`.

## Share what the team needs

Some of what you wrote is a team rule: how to build, what to run before a commit. Print a proposal and commit it as the repo's own `AGENTS.md`:

```sh
peerctx scope export shop-orders > proposal.md
```
