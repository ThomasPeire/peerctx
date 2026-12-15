---
title: Keep a rule in one project
description: Record a project convention and make it available in matching checkouts.
---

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

When you approve publishing, the assistant can commit and push the scope through your content repo. On the other machine, pull that repo first. In another clone with a matching remote and engagement, `peerctx sync --here` applies the same instructions. A scheduled full sync also discovers new clones under configured search folders. [Repo discovery](/peerctx/scopes/#matching-on-every-machine).
