# peerctx

One source of context for your coding agents. You describe who you are, how agents should work with you and your coding style once, in a private content repo. peerctx writes it for every agent on every machine, filtered by what each machine and engagement may see.

| Layer | Source | Status |
| --- | --- | --- |
| Global | `context/*.md` with a sensitivity (`public`, `professional`, `private`) | Works |
| Machine | `machines/<name>.toml` and `.md` | Works |
| Engagement | `engagements/<name>/` (yourself, your company, each client) | Disclosure works; matching by path and remote is planned |
| Stack and project | `stacks/<name>/`, the repo's own `AGENTS.md` | Planned |

Agents: Claude Code, Codex and Antigravity. An interview skill that fills the content repo through in-depth questions is planned.

```sh
peerctx init --content ~/repos/my-context --machine laptop
peerctx sync --dry-run
peerctx sync
peerctx status
peerctx doctor
```

peerctx never overwrites a file it did not write or that was edited by hand: `sync` reports a conflict instead.

Documentation (Dutch): [docs/index.md](docs/index.md). Plan: [docs/plan.md](docs/plan.md).

License: MIT.
