---
title: Keep a rule in one project
description: Record a project convention and make it available in matching checkouts.
---

## Add a rule from the terminal

With peerctx v0.9.0 or later, open the project checkout and run:

```sh
peerctx rule add "Run checkout tests before changing payments." --target project
```

The command matches the project's Git remote to a repo scope. For a new scope, review the proposed remote pattern and engagement alongside the rule. Confirm the additions to save them in the content checkout, then run `peerctx sync --here` in the project. Commit and push the source files when you want to share them.

Omit `--target` to choose interactively. A machine rule goes into the linked machine's notes. For a global rule, select `public`, `professional` or `private` to control which machines receive it. Run a full `peerctx sync` to apply a machine or global rule.

## Use the scope skill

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

When you approve publishing, the assistant can commit and push the scope through your content repo. On the other machine, pull that repo first. In another clone with a matching remote and engagement, `peerctx sync --here` applies the same instructions. A scheduled full sync also discovers new clones under configured search folders. [Repo discovery](/scopes/#matching-on-every-machine).
