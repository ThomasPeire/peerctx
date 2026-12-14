---
title: Plan
description: De fasen van peerctx, van een minimale sync tot een diep interview en de uitrol op elk toestel.
lastUpdated: 2026-12-14
---

## Doel

Elke agent (Claude Code, Codex, Antigravity) heeft altijd een basiscontext: wie je bent, hoe hij zich gedraagt en je codestijl. Die context:

- staat op één plek, in een privé content-repo, met overzicht over wat gedekt is;
- werkt globaal over toestellen heen, specifieker per machine, per opdracht en per project of map;
- wordt gevuld door een grondig interview, niet met de hand geschreven;
- hangt van geen enkele werkgever of klant af.

## Twee repo's

| Repo | Inhoud | Zichtbaarheid |
| --- | --- | --- |
| `peerctx` | CLI (Rust), schema, interview- en distill-skills, vragenbanken | Publiek, MIT |
| Content-repo | Antwoorden, profiel, context, stacks, opdrachten, machines, skills | Privé |

## Van antwoord tot agentbestand

```text
interview (skill) → answers/*.yaml → distill (skill) → profile/*.md + context/*.md → peerctx sync → agentbestanden
```

| Niveau | Wat | Wanneer de agent het ziet |
| --- | --- | --- |
| Antwoorden | Ruwe feiten, met vraag, datum en gevoeligheid | Nooit rechtstreeks |
| Profiel | Volledige Markdown per domein | Op aanvraag, via een index in de context |
| Context | Korte samenvatting, minder dan 150 regels | Altijd |

Het interview en het distilleren gebruiken een LLM; je reviewt de diff voor er iets gecommit wordt. De CLI doet enkel het voorspelbare werk.

## Opdrachten (engagements)

Een opdracht is een context waarin je werkt: jezelf (`self`), je eigen bedrijf, elke klant. Ze bepaalt:

1. Wat ze van jou mag zien: `disclosure` = `public`, `professional` of `private`.
2. Wat bij haar hoort: eigen regels, stackafwijkingen en skills, eventueel uit een eigen repo (`source`) als ze vertrouwelijk zijn.

Welke opdracht actief is, volgt uit het pad en de git-remote, zodat één toestel meerdere klanten kan bedienen. Het globale bestand volgt de strengste opdracht van de machine; de laag van een opdracht komt in de repo zelf (via `.git/info/exclude`). Codex en Antigravity zoeken immers maar tot de root van de repo. Een map zonder match op een toestel met meerdere opdrachten krijgt enkel `public`.

## Fasen

| Fase | Oplevering | Klaar als |
| --- | --- | --- |
| **0. Skelet** | Twee repo's, Rust-CLI met `init`, `sync`, `status`, `doctor`, CI en releases. Schema met `engagements/` en gevoeligheid. Handgeschreven startcontext | Op de devbox ziet een nieuwe sessie de globale context, en `status` toont van welke laag elk deel komt |
| **1. Devbox in code** | De Ansible-rol `devbox` (homelab-v2) installeert peerctx, kloont de content-repo en draait `sync` | Een nieuwe devbox heeft dezelfde context zonder handwerk |
| **2. Interview-engine** | Schema voor dekkingskaarten (domein, minimale feiten, triggers voor verdieping, verzadiging, gevoeligheid). Skill `peerctx-interview` met hervatten en samenvattingen per blok. `peerctx coverage` | Stoppen na 20 minuten en een dag later verdergaan werkt, zonder dubbele vragen |
| **3. Breed interview** | Dekkingskaarten voor alle domeinen (zie hieronder); het interview zelf, over meerdere sessies | Elk domein is verzadigd of bewust overgeslagen |
| **4. Distilleren** | Skill `peerctx-distill`: `profile/` en `context/`, gefilterd op gevoeligheid per machine | De context blijft onder het budget, en een werkmachine krijgt geen privéfeiten |
| **5. Codestijl** | Stijlbanken met keuzevragen en codefragmenten, daarna "waarom?" en "uitzonderingen?". Uitvoer: `.editorconfig` (of een lintconfig) en `style.md` voor wat niet afdwingbaar is. Eerst .NET, dan TypeScript/React, Rust en infra | `dotnet format` met die `.editorconfig` geeft geen verrassingen |
| **6. Opdracht + project** | Matchen op pad en remote, `peerctx project link` (stacks, opdrachtregels, `projects/<repo>.md`), `post-checkout`-hook voor worktrees, waarschuwing zonder match | Een nieuwe worktree heeft meteen de juiste stack en opdracht |
| **7. Feedbacklus** | Skill `peerctx-learn`: feedback die over projecten heen gaat, wordt een voorstel aan de content-repo; gaten uit gebruik gaan naar `coverage`. `interview --refresh`. Peerhub als kanaal op de gsm voor vragen zonder code | Projectmemory met algemene regels is verhuisd |
| **8. Uitrol** | Alle toestellen (ook Windows), agent-containers, skills uit `dotfiles` verhuisd | Elk toestel geeft bij `doctor` groen |

## Domeinen van het interview

| Groep | Domeinen |
| --- | --- |
| Wie ik ben | Identiteit en achtergrond, gezin en thuis, waarden en principes, persoonlijkheid, hoe ik beslis |
| Wat ik doe | Rol en loopbaan, expertise, doelen (kort en lang), leren |
| Hoe ik leef | Hobby's en interesses, sport en gezondheid (optioneel), dagritme |
| Mijn omgeving | Toestellen en OS, tools en editors, homelab, second brain |
| Samenwerken met agents | Taal en toon, lengte, autonomie, wanneer vragen, git- en PR-gedrag, testen, documentatie, wat nooit mag |
| Code | Stijl per taal, architectuur, testaanpak, naamgeving, foutafhandeling, logging, afhankelijkheden |

Een dekkingskaart zegt per domein wat we minimaal moeten weten, niet welke vragen gesteld worden. Het interview gaat dieper zolang een draad iets oplevert; lengte is geen probleem.

## Overzicht van de dekking

`peerctx coverage` toont per domein en per opdracht: minimumfeiten gedekt, diepte, laatste update, open draden en status. Gaten komen uit drie bronnen: ontbrekende minimumfeiten, verouderde feiten (termijn per domein) en vragen of gokken van agents tijdens het werk. De volgende interviewsessie begint bij de grootste gaten.

## Stand

| Fase | Stand |
| --- | --- |
| 0 | Bezig |
| 1–8 | Gepland |
