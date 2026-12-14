---
title: Codestijl
description: Codestijl in drie lagen (afdwingbaar, principes, werkwijze), stijlbanken met keuzevragen, en waar peerctx het resultaat schrijft.
lastUpdated: 2026-12-14
---

Stand: **gebouwd** voor .NET (fase 5 in het [plan](plan.md)). TypeScript/React, Rust en infra volgen als eigen stijlbank.

Codestijl is meer dan opmaak. Een `.editorconfig` vangt accolades en `var`, maar geen clean code, geen SOLID en geen "wanneer abstraheer je". Daarom heeft codestijl drie lagen, elk met een eigen vorm.

## Drie lagen

| Laag | Voorbeelden | Vorm | Plaats in de content-repo |
| --- | --- | --- | --- |
| Afdwingbaar | Accolades, `var`, file-scoped namespaces, naamregels, `using`-volgorde | Gegenereerde `.editorconfig` | `stacks/<stack>/choices.toml` (keuzes) en `stacks/<stack>/.editorconfig` |
| Principes | Kleine functies, foutafhandeling, wanneer abstraheren, async, testaanpak | Proza met fout/goed-voorbeelden | Taalneutraal: `context/` (via het interview en distilleren). Per stack: `stacks/<stack>/principles.md` |
| Werkwijze | Clean-code-pass voor de merge, kleine commits | Een korte regel of een skill | `context/` of `skills/<naam>/` |

Vuistregels:

- Wat een tool kan afdwingen, komt in de tool en niet in proza.
- Een principe krijgt altijd een fout en een goed fragment. Agents volgen een voorbeeld beter dan een regel.
- Een principe dat in elke taal geldt, staat één keer globaal. Alleen de vertaling naar een taal staat in de stack.

## Stijlbanken

Een stijlbank is ingebouwd in de binary (`banks/stacks/<stack>.toml`). Elke keuze heeft een vraag, opties met een codefragment, en de `.editorconfig`-regels die bij elke optie horen.

| Stack | Keuzes |
| --- | --- |
| `dotnet` | Inspringen, regeleinden, strengheid, accolades, accolades rond één regel, `var`, `new()`, collection expressions, namespaces, `using`, `this.`, `string` of `String`, toegangsmodifiers, `=>`-leden, primary constructors, `using`-declaraties, switch-expressies, null-checks, private velden, `I`-prefix, `Async`-suffix |

De keuze `severity` bepaalt hoe streng de codestijlopties zijn (`dotnet_style_*`, `csharp_style_*`): `warning` laat ze in de build verschijnen (met `EnforceCodeStyleInBuild`), `suggestion` enkel in de editor. Zonder die keuze is het `suggestion`. Opmaakregels en naamregels krijgen geen strengheid achteraan.

## Het interview

De skill `peerctx-style` doet het interview. Vraag een agent "stel mijn codestijl voor .NET op" (of `/peerctx-style` in Claude Code).

| Laag | Soort vraag | Vastgelegd met |
| --- | --- | --- |
| Afdwingbaar | Keuzevraag met de fragmenten uit de bank, dan "uitzonderingen?" | `peerctx stack choose` |
| Principes | Scenariovraag: twee versies van dezelfde code of een situatie, dan "waarom?" en "wanneer niet?" | `principles.md`, na akkoord |

Het antwoord, de reden en het gekozen fragment worden samen de regel. Zo staat in `principles.md` niet "schrijf kleine functies", maar jouw grens, je reden en een fragment dat je zelf koos.

## In de content-repo

```text
stacks/dotnet/
  stack.toml        title, files
  choices.toml      keuzes, geschreven door `peerctx stack choose`
  .editorconfig     gegenereerd uit de keuzes
  principles.md     principes met voorbeelden
```

| Veld in `stack.toml` | Betekenis |
| --- | --- |
| `title` | Naam voor mensen, zoals `.NET (C#)` |
| `files` | Bestanden uit de stackmap die in elke gemapte map komen waarvan de scope de stack gebruikt |

De eerste `stack choose` maakt de stack aan, met `files = [".editorconfig"]`. Een stack mag ook zonder stijlbank bestaan, met enkel `principles.md`.

## Waar het terechtkomt

Een scope gebruikt een stack met `stacks = ["dotnet"]` in `scope.toml` (zie [Scopes](scopes.md)).

| Wat | Waar |
| --- | --- |
| `principles.md` | Laag 4 in de bestanden van elke scope die de stack gebruikt: tussen de map-scope en de opdracht |
| `.editorconfig` | In elke gemapte map waarvan de scope de stack gebruikt. Met `root = true`; een `.editorconfig` in een repo eronder wint voor dezelfde sleutel |
| In één repo | `peerctx stack copy <stack>` kopieert de bestanden naar de repo. Daar is het een gewoon bestand van de repo: committen doe je zelf, peerctx beheert het niet |

Twee stacks van één scope mogen niet hetzelfde bestand schrijven.

## Commando's

| Commando | Doet |
| --- | --- |
| `peerctx stack list` | De stacks, hoeveel keuzes gemaakt zijn, of er principes zijn en welke scopes ze gebruiken. Ook de stijlbanken die nog niet begonnen zijn |
| `peerctx stack choices <stack> [--json]` | De keuzes met hun opties, de huidige keuze en de volgende open keuze |
| `peerctx stack choose <stack> <keuze> <optie>` | Legt een keuze vast en genereert het bestand opnieuw |
| `peerctx stack build <stack>` | Genereert het bestand opnieuw, bijvoorbeeld na een update van peerctx |
| `peerctx stack copy <stack> [--force]` | Kopieert de bestanden van de stack naar de huidige repo |

`peerctx doctor` waarschuwt als het gegenereerde bestand niet meer bij de keuzes past.

## Klaar als

- `dotnet format` met de gegenereerde `.editorconfig` geeft geen verrassingen op een eigen repo. Nog te controleren: er staat geen .NET op de devbox.
- Een agent die een refactor doet zonder dat je iets zegt, volgt de principes. Je controleert dat op een diff na het interview.
