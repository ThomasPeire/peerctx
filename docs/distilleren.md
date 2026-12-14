---
title: Distilleren
description: Hoe de antwoorden uit het interview een profiel en een korte context worden, gefilterd op gevoeligheid.
lastUpdated: 2026-12-14
---

Distilleren maakt van de ruwe antwoorden twee soorten bestanden in de content-repo. De skill `peerctx-distill` doet het werk; de CLI controleert het resultaat.

| Soort | Plaats | Geladen | Inhoud |
| --- | --- | --- | --- |
| Profiel | `profile/<naam>.md` | Op aanvraag: de context bevat een index, en een agent leest een bestand als het relevant is | Het volledige beeld van een domein, met details en voorbeelden |
| Context | `context/<nn>-<naam>.md` | In elke sessie | Wat elke agent altijd moet weten: wie je bent en hoe hij met je werkt |

## Starten

Vraag een agent: "distilleer mijn peerctx-profiel" (of `/peerctx-distill` in Claude Code). Kies alles opnieuw of enkel de nieuwe antwoorden: `peerctx answer export` toont per antwoord of een bestand het al gebruikt (`cited`).

## Bronnen en gevoeligheid

Elk profiel- en contextbestand noemt de antwoorden waarop het steunt:

```markdown
---
sensitivity: private
description: Hobby's (duiken, schaken): niveau, materiaal, plekken, ambities.
sources: hobbies#1, hobbies#2, hobbies#3
---
```

| Regel | Gevolg |
| --- | --- |
| Een bron moet bestaan | Anders weigert peerctx de content-repo (`status`, `sync`, `doctor`) |
| Een bestand is minstens zo gevoelig als zijn gevoeligste bron | Een `professional`-bestand dat een `private`-antwoord citeert, wordt geweigerd. Zo komt een privéantwoord nooit op een machine die het niet mag zien |
| Gemengde gevoeligheid | Splits het domein, bv. `profile/career.md` (professional) en `profile/career-private.md` (private) |

Bestanden zonder `sources` zijn met de hand geschreven, zoals de startcontext. De skill vervangt ze als de gedistilleerde bestanden ze dekken, maar vraagt eerst.

## Op de machine

| Wat | Waar |
| --- | --- |
| Context | In het instructiebestand van elke agent (zie [Agents](agents.md)) |
| Profiel | `~/.peerctx/profile/<naam>.md`, enkel de bestanden tot het niveau van de machine |
| Index | Een sectie *Profile* onderaan het instructiebestand: pad en `description` van elk profielbestand |

De index telt mee voor het budget van 150 regels. Schrijf dus een `description` van één regel die zegt wat erin staat en wanneer je het leest.

## Nakijken en opslaan

De skill draait `peerctx doctor` (bronnen en gevoeligheid) en `peerctx status` (lengte, wat mee- of niet meegaat). Ze laat je nadenken over een klantmachine: alles `professional` of `public` is daar zichtbaar. Na je akkoord commit ze enkel `context/` en `profile/`, en pusht ze. Andere machines nemen het over bij hun volgende pull en sync.
