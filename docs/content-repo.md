---
title: Content-repo
description: De mappen en bestanden in een content-repo die peerctx leest.
lastUpdated: 2026-12-14
---

De content-repo is privé en bevat de invulling voor één persoon.

```text
peerctx.toml                        schema = 1, optioneel language = "nl"
context/<nn>-<onderwerp>.md         altijd geladen, met frontmatter `sensitivity`
profile/<naam>.md                   volledig profiel, op aanvraag gelezen
engagements/<naam>/engagement.toml  disclosure = "private" | "professional" | "public"
machines/<naam>.toml                opdrachten en agents van een machine
machines/<naam>.md                  optioneel: notities enkel voor die machine
skills/<naam>/SKILL.md              skills voor elke agent
answers/<domein>.toml               antwoorden uit het interview
interview/state.toml                voortgang van het interview
```

| Bestand | Velden |
| --- | --- |
| `peerctx.toml` | `schema` (nu `1`), `language` (optioneel: de taal van het interview) |
| `context/*.md` | Frontmatter `sensitivity` (verplicht), `description` en `sources` (`<domein>#<id>, …`). De tekst komt in de volgorde van de bestandsnaam in het globale bestand |
| `profile/*.md` | Dezelfde frontmatter. `description` komt in de index van het globale bestand. Zie [Distilleren](distilleren.md) |
| `engagement.toml` | `disclosure`: het gevoeligste niveau dat de opdracht mag zien |
| `machines/<naam>.toml` | `engagements` (minstens één), `agents` (`claude`, `codex`, `antigravity`) |
| `skills/<naam>/SKILL.md` | Frontmatter `name` gelijk aan de mapnaam. Vervangt een ingebouwde skill met dezelfde naam |
| `answers/`, `interview/` | Geschreven door de interviewcommando's, zie [Interview](interview.md) |

Onbekende velden geven een fout, zodat een tikfout niet stil genegeerd wordt.

## Het globale bestand

Het bestand begint met een commentaarregel die zegt dat het gegenereerd is. Daarna volgen de contextbestanden tot het niveau van de machine, en als laatste `machines/<naam>.md`. Houd het onder 150 regels: alles wordt in elke sessie geladen. `status` toont de lengte en `doctor` waarschuwt erboven.
