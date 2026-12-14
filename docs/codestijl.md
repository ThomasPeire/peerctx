---
title: Codestijl
description: Ontwerp voor codestijl in drie lagen (afdwingbaar, principes, werkwijze) en hoe het interview ze vult. Gepland voor fase 5.
lastUpdated: 2026-12-14
---

Stand: **gepland** (fase 5 in het [plan](plan.md)). Deze pagina is het ontwerp dat de ontwikkeling volgt.

Codestijl is meer dan opmaak. Een `.editorconfig` vangt accolades en `var`, maar geen clean code, geen SOLID en geen "wanneer abstraheer je". Daarom heeft codestijl drie lagen, elk met een eigen vorm.

## Drie lagen

| Laag | Voorbeelden | Vorm | Plaats in de content-repo |
| --- | --- | --- | --- |
| Afdwingbaar | Accolades, `var`, file-scoped namespaces, naamregels, importvolgorde | `.editorconfig`, analyzerregels, linterconfig | `stacks/<taal>/.editorconfig` (of de lintconfig van die taal) |
| Principes | Clean code, SOLID, kleine functies, wanneer commentaar, foutafhandeling, testaanpak, naamgeving van concepten, wanneer abstraheren, afhankelijkheden | Proza met goed/fout-voorbeelden | Taalneutraal: `context/` (globaal). Taalspecifiek: `stacks/<taal>/principles.md` |
| Werkwijze | Clean-code-pass voor de merge, reviewchecklist, eerst refactoren of erna, kleine commits | Een skill (procedure) of een korte regel | `skills/<naam>/`, of `context/` voor een regel van één zin |

Vuistregels:

- Wat een tool kan afdwingen, komt in de tool en niet in proza. Agents en de build volgen een linter betrouwbaarder dan een zin.
- Een principe krijgt altijd een voorbeeld: een fout fragment en het goede. Agents volgen een voorbeeld beter dan een regel.
- Een principe dat in elke taal geldt (clean code, naamgeving van concepten), staat één keer globaal. Alleen de vertaling naar een taal staat in de stack.
- Een procedure met stappen is een skill, geen regel.

## Hoe het interview ze vult

| Laag | Soort vraag | Voorbeeld |
| --- | --- | --- |
| Afdwingbaar | Keuzevraag met twee of drie codefragmenten, dan "uitzonderingen?" | "Accolades op een nieuwe regel of op dezelfde regel?" |
| Principes | Scenariovraag: twee versies van dezelfde code, of een situatie. Dan "waarom?" en "wanneer niet?" | "Hier zijn twee refactors van dezelfde methode. Welke kies je, en waarom?" of "Deze functie is 60 regels. Wat doe je?" |
| Werkwijze | Open vraag over het verloop, dan de stappen afchecken | "Wat doe je met je diff voor je een PR opent?" |

Het antwoord, de motivatie en jouw gekozen voorbeeld worden samen de regel. Zo staat in `principles.md` niet "schrijf kleine functies", maar jouw grens, je reden en een fragment dat je zelf koos.

## Uitvoer per stack

```text
stacks/dotnet/
  .editorconfig        afdwingbaar
  principles.md        principes, vertaald naar C#, met voorbeelden
  stack.toml           naam, talen, welke bestanden waar komen
```

Volgorde van de stacks: eerst .NET, dan TypeScript/React, Rust en infra (Ansible, OpenTofu).

## Klaar als

- `dotnet format` met de gegenereerde `.editorconfig` geeft geen verrassingen op een eigen repo.
- Een agent die een refactor doet zonder dat je iets zegt, volgt de principes. Je controleert dat op een diff na het interview.
