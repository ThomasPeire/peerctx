---
title: Choose what reaches a work laptop
description: Decide which source files may be on the device and which instructions may reach its assistants.
sidebar:
  order: 3
---

Decide **before cloning** whether private files may be stored on the work computer.

| Requirement | Setup |
| --- | --- |
| Private files must stay off the device | Create a separate private work repo with only approved files and clean history. Give the laptop access to that repo. A branch in your personal repo can still share history and a normal clone can fetch other branches. |
| The full source repo may be on the device, but personal notes should stay out of generated instructions | Clone your personal repo and apply the work engagement below. Filtering controls the generated files. The clone, including its Git history, remains readable on the computer. |

## Set the level

```toml
# engagements/employer/engagement.toml
disclosure = "professional"

# machines/work-laptop.toml
engagements = ["employer"]
agents = ["claude"]
```

Every file in `context/` and `profile/` has a `sensitivity`. From those two folders, only `public` and `professional` files are included in the generated output. Review machine notes, skills and project instructions separately before sharing them. Distilled files cite their answers, and peerctx refuses a file that is less sensitive than any answer it cites, so a private answer cannot end up in a professional file by accident.

## Check before the first sync

```sh
peerctx init --content ~/repos/my-context --machine work-laptop
peerctx status
```

`status` lists every file with a `+` (included) or a `-` (left out, with the reason). Only then run `peerctx sync`.

## Read-only access

A work laptop only needs to read the content repo. Use a read-only deploy key or token there, and run the interview on a machine of your own: whoever can push to the content repo shapes the context of all your agents.
