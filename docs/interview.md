---
title: Interview
description: Hoe het interview van peerctx de content-repo vult, met dekkingskaarten, antwoorden, voortgang en coverage.
lastUpdated: 2026-12-14
---

Het interview vult de content-repo. Een agent stelt de vragen via de skill `peerctx-interview`; de CLI bewaart de antwoorden en houdt de voortgang bij. Grondig gaat voor snel: honderd vragen of meer is normaal, verspreid over sessies.

## Starten

Vraag in Claude Code, Codex of Antigravity: "start het peerctx-interview" (of `/peerctx-interview` in Claude Code). `peerctx sync` installeert de skill voor elke agent van de machine. Een skill met dezelfde naam in de content-repo vervangt de ingebouwde.

## Dekkingskaarten

Elk domein heeft een dekkingskaart in `banks/domains/<domein>.toml`, ingebouwd in de binary. Een kaart is geen vaste vragenlijst. Ze zegt wat minimaal geweten moet zijn en hoe het interview dieper gaat.

| Veld | Betekenis |
| --- | --- |
| `id`, `title`, `group` | Naam en groep van het domein |
| `sensitivity` | Standaardgevoeligheid van de antwoorden |
| `stale_after_days` | Na zoveel dagen zonder antwoord is het domein verouderd en komt het terug |
| `optional` | Wordt aangeboden, nooit aangedrongen (bv. gezondheid) |
| `purpose` | Waarom agents dit moeten weten |
| `[[facts]]` | De minimumfeiten (`id`, `ask`): het domein is gedekt als elk een antwoord heeft |
| `[deepen]` | `guidance`: hoe dieper gaan; `saturated_when`: wanneer het domein verzadigd is |

`peerctx bank list` toont de 23 domeinen in interviewvolgorde, `peerctx bank show <domein>` één kaart.

| Groep | Domeinen |
| --- | --- |
| Who I am | `identity`, `family-home`, `values`, `personality`, `decisions` |
| What I do | `career`, `expertise`, `goals`, `learning` |
| How I live | `hobbies`, `health-sport` (optioneel), `rhythm` |
| My environment | `devices-tools`, `self-hosting` (optioneel), `knowledge` |
| Working with agents | `communication`, `autonomy`, `git-workflow`, `quality`, `boundaries` |
| Code | `code-style`, `architecture`, `testing` |

## Werkwijze van de skill

| Regel | Inhoud |
| --- | --- |
| Breedte eerst | Elk domein eerst tot diepte 1 (de minimumfeiten), daarna verdiepen |
| Eén vraag tegelijk | Kort en concreet, voortbouwend op het vorige antwoord |
| Draden volgen | Een hobby, een vorige job, een tool: doorvragen zolang er nieuwe takken komen; anders als open draad noteren |
| Keuzes met voorbeelden | Bij voorkeuren (toon, lengte, codestijl) opties met een kort voorbeeld, daarna "waarom?" |
| Niets aannemen | Enkel opslaan wat de persoon zei |
| Controle | Om de acht antwoorden en per domein een samenvatting: "klopt dit?" |
| Einde | Samenvatting, `peerctx coverage`, en pas na akkoord een commit en push in de content-repo (zie [Opslaan en delen](#opslaan-en-delen)) |

## In de content-repo

| Bestand | Inhoud |
| --- | --- |
| `answers/<domein>.toml` | Elk antwoord: `id`, optioneel `fact` en `thread`, `question`, `answer`, `sensitivity`, `date` |
| `interview/state.toml` | Per domein: `status` (`not-started`, `in-progress`, `saturated`, `skipped`), `depth` (0–3), `open` (draden), `note` |

| Diepte | Betekenis |
| --- | --- |
| 0 | Nog niets |
| 1 | Alle minimumfeiten gekend |
| 2 | Verdiept: de belangrijkste draden verkend |
| 3 | Verzadigd: `saturated_when` klopt |

Antwoorden zijn ruwe bron. Agents laden ze nooit rechtstreeks; het distilleren (fase 4) maakt er profiel en context van.

## Opslaan en delen

De antwoorden komen in de lokale clone van de content-repo terecht. Pas na een commit en een push bereiken ze de andere machines.

| Stap | Wie | Hoe |
| --- | --- | --- |
| Tijdens de sessie | De CLI | `answer add` en `interview set` schrijven in `answers/` en `interview/`, nog zonder commit |
| Einde van de sessie | De skill, na jouw akkoord | Toont wat veranderde, commit enkel `answers/` en `interview/`, doet `git pull --rebase` en `git push` |
| Een push lukt niet | De skill | Stopt en zegt waarom. Nooit force-pushen, nooit zelf een conflict in je antwoorden oplossen |
| Op de andere machines | `peerctx sync` (of een timer) | Na een `git pull` van de content-repo |

De machine waarop je het interview doet, moet dus naar de content-repo mogen pushen: met je eigen git-rechten, of met een deploy key met schrijfrechten.

Let op: wie naar de content-repo kan pushen, bepaalt de context van al je agents. Een machine met schrijfrechten geeft die macht ook aan elke agent die er draait. Beperk schrijfrechten tot machines waar je het interview echt doet, en lees de diff voor je akkoord geeft.

Doe het interview niet op twee machines tegelijk: twee sessies die hetzelfde domein bijwerken, geven een conflict bij de push.

## Coverage

`peerctx coverage` toont per domein de gedekte minimumfeiten, de diepte, het aantal antwoorden, de laatste datum en de status. Daaronder de gaten in begonnen domeinen (ontbrekende feiten, open draden) en het volgende domein. `--json` geeft hetzelfde voor de skill.

Het volgende domein is het minst diepe onafgewerkte (of verouderde) domein, verplichte voor optionele, in interviewvolgorde.
