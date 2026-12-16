---
title: peerctx
description: Eén bron van context voor je coding agents, globaal, per machine, per opdracht en per project.
lastUpdated: 2026-12-16
---

peerctx geeft elke agent dezelfde basiscontext: wie je bent, hoe hij met je werkt en je codestijl. De inhoud staat in een eigen, privé content-repo. peerctx schrijft ze voor elke agent op elke machine, gefilterd op wat die machine mag zien.

| Pagina | Inhoud |
| --- | --- |
| [Content-repo](content-repo.md) | De mappen en bestanden die peerctx leest |
| [Agents](agents.md) | Waar peerctx voor elke agent schrijft |
| [Interview](interview.md) | Dekkingskaarten, antwoorden, voortgang en coverage |
| [Distilleren](distilleren.md) | Van antwoorden naar profiel en context, met bronnen en gevoeligheid |
| [Commando's](commandos.md) | Alle commando's van de CLI |
| [Codestijl](codestijl.md) | Afdwingbaar, principes en werkwijze; stijlbanken en `.editorconfig` |
| [Scopes](scopes.md) | Context per map en repo, waar peerctx schrijft, en nieuwe worktrees |
| [Plan](plan.md) | Fasen en wat nog komt |

## Lagen

| Laag | Bron | Stand |
| --- | --- | --- |
| Globaal | `context/*.md` | Werkt |
| Machine | `machines/<naam>.toml` en `.md` | Werkt |
| Opdracht | `engagements/<naam>/` | Het niveau, en `context.md` in elke scope van de opdracht |
| Stack | `stacks/<naam>/` | Zie [Codestijl](codestijl.md) |
| Map en repo | `scopes/<naam>/`, de `AGENTS.md` van de repo | Zie [Scopes](scopes.md) |

## Gevoeligheid

Elk contextbestand heeft een niveau: `public` < `professional` < `private`. Elke opdracht zegt tot welk niveau ze mag zien (`disclosure`). Het globale bestand op een machine geldt in elke map, dus het volgt de strengste opdracht van die machine. Bij `professional` blijven privécontext en privéprofielbestanden buiten de gegenereerde uitvoer. Een kloon van de volledige content-repo bevat wel de bronbestanden en hun Git-geschiedenis. Zie de [werklaptopgids](https://peerctx.thomaspeire.be/guides/work-laptop/).

## Eigendom van bestanden

peerctx houdt de SHA-256 bij van elk bestand dat het schrijft (op Linux in `~/.local/state/peerctx/state.json`). Een bestand wordt enkel vervangen of verwijderd zolang het die hash nog heeft. Een bestaand bestand dat peerctx niet schreef, of een bestand dat met de hand is aangepast, geeft een conflict. `sync --force` overschrijft het pas als je dat vraagt.
