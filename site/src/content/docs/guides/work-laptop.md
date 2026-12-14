---
title: A work laptop without private context
description: Use the same content repo on an employer's laptop, and make sure nothing private reaches it.
sidebar:
  order: 3
---

Your employer's laptop should get your way of working and your code style, but nothing about your family, health or hobbies.

## Set the level

```toml
# engagements/employer/engagement.toml
disclosure = "professional"

# machines/work-laptop.toml
engagements = ["employer"]
agents = ["claude"]
```

Every file in `context/` and `profile/` has a `sensitivity`. On this machine only `public` and `professional` files are written. Distilled files cite their answers, and peerctx refuses a file that is less sensitive than any answer it cites, so a private answer cannot end up in a professional file by accident.

## Check before the first sync

```sh
peerctx init --content ~/repos/my-context --machine work-laptop
peerctx status
```

`status` lists every file with a `+` (included) or a `-` (left out, with the reason). Only then run `peerctx sync`.

## Read-only access

A work laptop only needs to read the content repo. Use a read-only deploy key or token there, and run the interview on a machine of your own: whoever can push to the content repo shapes the context of all your agents.

## What still reaches the laptop

The content repo itself is cloned on the laptop, including private files that peerctx does not write into the agents' files. If that is too much, keep a separate content repo for work, or a branch with only professional content.
