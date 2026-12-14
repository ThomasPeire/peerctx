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
engagements/<naam>/context.md       optioneel: context voor elke scope van de opdracht
scopes/<naam>/scope.toml            een map met repo's of één repo
scopes/<naam>/context.md            optioneel: de context van die scope
stacks/<naam>/stack.toml            een taal of toolset
stacks/<naam>/principles.md         optioneel: principes met voorbeelden
stacks/<naam>/choices.toml          keuzes uit de stijlbank, met de gegenereerde .editorconfig
machines/<naam>.toml                opdrachten, agents en mappen van een machine
machines/<naam>.md                  optioneel: notities enkel voor die machine
skills/<naam>/SKILL.md              skills voor elke agent
answers/<domein>.toml               antwoorden uit het interview
interview/state.toml                voortgang van het interview
interview/gaps.toml                 gaten: wat agents moesten gokken
```

| Bestand | Velden |
| --- | --- |
| `peerctx.toml` | `schema` (nu `1`), `language` (optioneel: de taal van het interview) |
| `context/*.md` | Frontmatter `sensitivity` (verplicht), `description` en `sources` (`<domein>#<id>, …`). De tekst komt in de volgorde van de bestandsnaam in het globale bestand |
| `profile/*.md` | Dezelfde frontmatter. `description` komt in de index van het globale bestand. Zie [Distilleren](distilleren.md) |
| `engagement.toml` | `disclosure`: het gevoeligste niveau dat de opdracht mag zien |
| `engagements/<naam>/context.md` | Gewone Markdown zonder frontmatter. Komt in elke scope van de opdracht, niet in het globale bestand |
| `scope.toml` | `kind`, `engagement`, `parent`, `remotes`, `stacks`. Zie [Scopes](scopes.md) |
| `stack.toml` | `title`, `files`. Zie [Codestijl](codestijl.md) |
| `scopes/<naam>/context.md` | Gewone Markdown zonder frontmatter. De opdracht bepaalt wie het ziet |
| `machines/<naam>.toml` | `engagements` (minstens één), `agents` (`claude`, `codex`, `antigravity`), optioneel `repo_roots` (mappen waaronder peerctx repo's zoekt) en `[folders]` (map-scope = pad op deze machine) |
| `skills/<naam>/SKILL.md` | Frontmatter `name` gelijk aan de mapnaam. Vervangt een ingebouwde skill met dezelfde naam |
| `answers/`, `interview/` | Geschreven door de interviewcommando's, zie [Interview](interview.md) |

Onbekende velden geven een fout, zodat een tikfout niet stil genegeerd wordt.

## Het globale bestand

Het bestand begint met een commentaarregel die zegt dat het gegenereerd is. Daarna volgen de contextbestanden tot het niveau van de machine, dan `machines/<naam>.md`, de index van het profiel, en als laatste een korte vaste sectie *Learning about me*: hoe een agent een gok noteert (`peerctx gap add`) en wanneer hij `peerctx-learn` voorstelt. Houd het onder 150 regels: alles wordt in elke sessie geladen. `status` toont de lengte en `doctor` waarschuwt erboven.
