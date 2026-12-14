---
title: Commando's
description: De commando's van de peerctx-CLI.
lastUpdated: 2026-12-14
---

| Commando | Doet |
| --- | --- |
| `peerctx init --content <map> --machine <naam>` | Koppelt deze machine aan een content-repo. Schrijft `~/.config/peerctx/config.toml`. `--force` vervangt een bestaande |
| `peerctx sync` | Schrijft de instructies en skills voor elke agent van de machine. Een conflict wordt overgeslagen en geeft exitcode 1 |
| `peerctx sync --dry-run` | Toont wat zou veranderen, zonder te schrijven |
| `peerctx sync --force` | Overschrijft ook conflicten |
| `peerctx status` | Toont machine, opdrachten, niveau, welke contextbestanden mee- of niet meegaan, de lengte en de stand van elk bestand |
| `peerctx doctor` | Controleert de configuratie, de content-repo, de agents op het `PATH` en de bestanden. Exitcode 1 bij een fout |

## Stand van een bestand

| Stand | Betekenis |
| --- | --- |
| `up to date` | Zoals gegenereerd |
| `create` | Bestaat nog niet |
| `update` | Van peerctx, de bron is veranderd |
| `remove` | Van peerctx, hoort er niet meer bij, en wordt verwijderd |
| `conflict` | Bestaat, maar peerctx schreef het niet of het is met de hand aangepast |
| `release` | Hoort er niet meer bij, maar is aangepast: blijft staan en wordt niet meer gevolgd |
