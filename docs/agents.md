---
title: Agents
description: Waar peerctx de context en de skills voor elke agent schrijft.
lastUpdated: 2026-12-14
---

| Agent | Globale instructies | Skills |
| --- | --- | --- |
| `claude` (Claude Code) | `~/.claude/CLAUDE.md` | `~/.claude/skills/<naam>/` |
| `codex` | `~/.codex/AGENTS.md` | `~/.agents/skills/<naam>/` |
| `antigravity` | `~/.gemini/AGENTS.md` | `~/.gemini/config/skills/<naam>/` |

Opmerkingen:

- Antigravity leest ook `~/.gemini/GEMINI.md`, maar Gemini CLI gebruikt dat bestand ook. Daarom schrijft peerctx `AGENTS.md`.
- De documentatie van Antigravity noemt meerdere plaatsen voor globale skills. peerctx gebruikt `~/.gemini/config/skills/`, dat voor alle Antigravity-producten zou gelden.
- Er zijn meldingen dat Codex `~/.codex/AGENTS.md` of `~/.agents/skills` niet altijd laadt. Kijk bij twijfel in de sessie zelf na.
- Het profiel staat voor alle agents samen in `~/.peerctx/profile/`; het instructiebestand verwijst ernaar.
- Andere mappen in `~/.claude/skills/` (zoals skills die claude.ai synchroniseert) raakt peerctx niet aan.
