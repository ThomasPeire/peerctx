---
title: Commando's
description: De commando's van de peerctx-CLI.
lastUpdated: 2026-12-16
---

| Commando | Doet |
| --- | --- |
| `peerctx new <map> [--machine <naam>]` | Zet een content-repo klaar: `peerctx.toml`, opdracht `self`, deze machine (standaard de hostnaam) met de agents op het `PATH`, twee startbestanden in `context/`, een README en `git init`. Weigert een map die al een content-repo is of niet leeg is |
| `peerctx connect` | [Guided setup](../site/src/content/docs/guides/connect.md#guided-setup-on-machine-02) (v0.9.0+) |
| `peerctx machine add <naam> --engagement … --agent …` | Registreert een toestel in de content-repo |
| `peerctx machine list` / `peerctx machine report` | Overzicht van agents, opdrachten en laatst bevestigde toepassing per toestel. Met `report` bewaar je de lokale bevestiging om te delen (v0.9.0+) |
| `peerctx rule add "<regel>" [--target global\|machine\|project]` | Toont het doelbestand en de toe te voegen regels vóór het opslaan (v0.9.0+) |
| `peerctx rule publishing [auto\|local\|ask]` | Zonder argument zie je de instelling voor deze checkout. Kies hoe goedgekeurde regels worden opgeslagen en gepubliceerd. Zie [automatisch publiceren](../site/src/content/docs/guides/project-rule.md#publish-approved-rules-automatically) (v0.10.0+) |
| `peerctx autosync enable/status/disable` | Stelt automatisch ontvangen in, toont de taak of verwijdert de beheerde taak (v0.8.0+) |
| `peerctx autosync run` | Doet een fast-forward pull en past de regels toe |
| `peerctx resolve` | Opent de [conflictoplosser](../site/src/content/docs/guides/autosync.md#resolve-diverged-commits) voor uiteenlopende commits (v0.11.0+). Gebruik `--preview` voor een JSON-voorbeeld of `--terminal` voor review via SSH. Vanaf v0.12.0 kies je een editor met `--terminal --editor nano`. |
| `peerctx init --content <map> --machine <naam>` | Koppelt deze machine aan een content-repo. Schrijft `~/.config/peerctx/config.toml`. `--force` vervangt een bestaande |
| `peerctx sync` | Schrijft de instructies en skills voor elke agent van de machine, en de context van elke scope (zie [Scopes](scopes.md)). Een conflict wordt overgeslagen en geeft exitcode 1 |
| `peerctx sync --here` | Enkel de repo of gemapte map van de huidige map. Laat de rest ongemoeid; bedoeld voor een git-hook |
| `peerctx sync --dry-run` | Toont wat zou veranderen, zonder te schrijven |
| `peerctx sync --force` | Overschrijft ook conflicten |
| `peerctx status` | Toont de laatst geslaagde pull en volledige toepassing met tijd en revisie, eventuele fout en herstelactie, lokale Git-wijzigingen, actieve lagen en de stand van elk gegenereerd bestand |
| `peerctx scope new <naam> --folder <pad> \| --repo [--engagement …] [--parent …]` | Maakt een scope aan in de content-repo. Zie [Scopes](scopes.md) |
| `peerctx scope list` | Elke scope en waar hij op deze machine geldt |
| `peerctx scope export <scope>` | Voorstel voor een gecommitte `AGENTS.md` van een repo |
| `peerctx stack list\|choices\|choose\|build\|copy` | Codestijl per stack: keuzes vastleggen en de `.editorconfig` genereren. Zie [Codestijl](codestijl.md) |
| `peerctx where` | Toont voor de huidige map de repo, de remotes, de hook, de scope, de lagen van specifiek naar algemeen met hun bronbestand, en wat peerctx hier schrijft |
| `peerctx doctor` | Controleert de configuratie, de content-repo, de agents op het `PATH`, de gemapte mappen en de bestanden. Exitcode 1 bij een fout |
| `peerctx coverage [--json]` | Wat het interview weet per domein, de gaten en het volgende domein |
| `peerctx bank list` | De domeinen van het interview |
| `peerctx bank show <domein>` | De dekkingskaart van een domein |
| `peerctx answer add <domein> --question … --answer … [--fact …] [--thread …] [--sensitivity …]` | Bewaart een antwoord en toont zijn id. Domein en feit moeten bestaan |
| `peerctx answer amend <domein> <id> [--answer …] [--fact …] [--thread …] [--sensitivity …]` | Verbetert een antwoord |
| `peerctx answer list <domein>` | Toont de antwoorden van een domein |
| `peerctx answer export` | Alle antwoorden als JSON, per domein, met `cited`: of een context- of profielbestand het antwoord al gebruikt |
| `peerctx answer list <domein> --stale` | Enkel antwoorden ouder dan `stale_after_days` van het domein |
| `peerctx answer confirm <domein> <id>…` | Markeert antwoorden als vandaag nog juist |
| `peerctx gap add <domein> --question … [--why …]` | Noteert iets dat een agent moest gokken, en toont zijn id |
| `peerctx gap list [--json]` | De open gaten |
| `peerctx gap close <id>…` | Sluit gaten die een antwoord nu dekt |
| `peerctx gap sync enable`, `run`, `status`, `disable` | Share interview questions through the separate `peerctx-gaps` branch |
| `peerctx interview set <domein> [--status …] [--depth 0-3] [--open …] [--close …] [--note …]` | Werkt de voortgang van een domein bij |

De commando's voor het interview gebruiken de content-repo uit de configuratie van `init`.

## Stand van een bestand

| Stand | Betekenis |
| --- | --- |
| `up to date` | Zoals gegenereerd |
| `create` | Bestaat nog niet |
| `update` | Van peerctx, de bron is veranderd |
| `remove` | Van peerctx, hoort er niet meer bij, en wordt verwijderd |
| `conflict` | Bestaat, maar peerctx schreef het niet of het is met de hand aangepast |
| `release` | Hoort er niet meer bij, maar is aangepast: blijft staan en wordt niet meer gevolgd |
