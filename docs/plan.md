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
interview (skill) → answers/*.toml → distill (skill) → profile/*.md + context/*.md → peerctx sync → agentbestanden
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

Welke opdracht actief is, volgt uit de scope van de map of repo (zie [Scopes](scopes.md)), zodat één toestel meerdere klanten kan bedienen. Het globale bestand volgt de strengste opdracht van de machine; de laag van een opdracht komt in de repo zelf (via `.git/info/exclude`). Codex en Antigravity zoeken immers maar tot de root van de repo. Een map zonder match op een toestel met meerdere opdrachten krijgt enkel `public`.

## Fasen

| Fase | Oplevering | Klaar als |
| --- | --- | --- |
| **0. Skelet** | Twee repo's, Rust-CLI met `init`, `sync`, `status`, `doctor`, CI en releases. Schema met `engagements/` en gevoeligheid. Handgeschreven startcontext | Op de devbox ziet een nieuwe sessie de globale context, en `status` toont van welke laag elk deel komt |
| **1. Devbox in code** | De Ansible-rol `devbox` (homelab-v2) installeert peerctx, kloont de content-repo en draait `sync` | Een nieuwe devbox heeft dezelfde context zonder handwerk |
| **2. Interview-engine** | Schema voor dekkingskaarten (domein, minimale feiten, triggers voor verdieping, verzadiging, gevoeligheid). Skill `peerctx-interview` met hervatten en samenvattingen per blok. `peerctx coverage` | Stoppen na 20 minuten en een dag later verdergaan werkt, zonder dubbele vragen |
| **3. Breed interview** | Dekkingskaarten voor alle domeinen (zie hieronder); het interview zelf, over meerdere sessies | Elk domein is verzadigd of bewust overgeslagen |
| **4. Distilleren** | Skill `peerctx-distill`: `profile/` en `context/`, gefilterd op gevoeligheid per machine | De context blijft onder het budget, en een werkmachine krijgt geen privéfeiten |
| **5. Codestijl** | Drie lagen: afdwingbaar (`.editorconfig`, lintconfig), principes (clean code, SOLID, foutafhandeling, testaanpak … als proza met goed/fout-voorbeelden) en werkwijze (skills). Keuzevragen voor het afdwingbare, scenariovragen voor de principes. Eerst .NET, dan TypeScript/React, Rust en infra. Ontwerp: [Codestijl](codestijl.md) | `dotnet format` met die `.editorconfig` geeft geen verrassingen, en een agent volgt de principes in een refactor zonder dat je iets zegt |
| **6. Scopes** | Context per map (ook een map met meerdere repo's) en per repo: `scopes/<naam>/`, repo's matchen op remote, mappen op een pad per machine. Schrijven in de map zelf en via zijdeuren in elke repo eronder (`.claude/rules/`, `AGENTS.override.md`, `.agents/rules/`), verborgen via `.git/info/exclude`. `scope new`, `interview --scope`, `where`, `sync --here`, `export`, `post-checkout`-hook. Ontwerp: [Scopes](scopes.md) | In een map met meerdere repo's ziet elke agent de map-scope, `git status` blijft leeg, en `peerctx where` legt overal uit waar de context vandaan komt |
| **7. Feedbacklus** | Skill `peerctx-learn`: feedback die over projecten heen gaat, wordt een voorstel aan de content-repo; gaten uit gebruik gaan naar `coverage`. `interview --refresh`. Peerhub als kanaal op de gsm voor vragen zonder code | Projectmemory met algemene regels is verhuisd |
| **Site** | Doorlopend vanaf fase 1: eerst startpagina, Aan de slag, Concepten en Referentie, plus `peerctx new`; elke volgende fase voegt haar pagina toe | Iemand zonder voorkennis heeft binnen 10 minuten een eigen content-repo en een gesynchroniseerde agent |
| **8. Uitrol** | Alle toestellen (ook Windows), agent-containers, skills uit `dotfiles` verhuisd | Elk toestel geeft bij `doctor` groen |

## Publieke site

peerctx is publiek, dus het krijgt een eigen site: wat het is, waarom, en hoe je ermee begint. De site groeit mee met elke fase.

| | |
| --- | --- |
| Techniek | Astro met Starlight, gebouwd uit `docs/` (de frontmatter `title`, `description` en `lastUpdated` past al) |
| Adres | GitHub Pages: `https://peerctx.thomaspeire.be/` |
| Publicatie | Een workflow bouwt en publiceert bij elke push naar `main`; een kapotte link laat de build falen |
| Taal | Engels, zodat iedereen het kan gebruiken. De Nederlandse `docs/` blijven de as-is-documentatie in de repo. Een Nederlandse vertaling van de site volgt pas als er Nederlandstalige gebruikers zijn: elke pagina twee keer bijhouden loont nu niet |
| Bron | `site/src/content/docs/`, eigen Engelstalige pagina's. Niet gegenereerd uit `docs/`: de site is voor gebruikers, `docs/` beschrijft de werking voor wie aan peerctx werkt |

| Pagina | Inhoud |
| --- | --- |
| Startpagina | Wat peerctx is in één zin, het probleem (elke agent begint blanco, elke tool een ander bestand), de drie kernideeën (één bron, lagen met gevoeligheid, gevuld door een interview) en een terminalvoorbeeld |
| Aan de slag | Installeren (release, later Homebrew, winget en AUR), een content-repo maken met `peerctx new`, `init`, `sync`, `status` |
| Concepten | Lagen, gevoeligheid en disclosure, opdrachten, eigendom van bestanden, antwoorden → profiel → context |
| Het interview | Hoe het werkt, dekkingskaarten, hervatten, `coverage`, privacy |
| Codestijl | De drie lagen, keuze- en scenariovragen, wat in `.editorconfig` komt en wat in `principles.md` |
| Gidsen | Een consultant met meerdere klanten, een product met meerdere repo's, een werklaptop zonder privécontext, agent-containers |
| Referentie | Content-repo, commando's, agents en hun paden |
| Vergelijking | Tegenover een handgeschreven `CLAUDE.md`/`AGENTS.md`, dotfiles en CretSpec: wat elk goed doet en wanneer je wat kiest |

Daarbij komt een commando `peerctx new <map>` dat een lege content-repo opzet (`peerctx.toml`, `self`, één machine, voorbeeldcontext), zodat een nieuwe gebruiker niet van nul begint.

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
| 0 | Klaar (2026-12-14): release `v0.1.0` met binaries voor Linux en macOS; Windows volgt met de volgende release |
| 1 | Klaar (2026-12-14): rol `devbox` in `homelab-v2`, timer `peerctx-sync` elke 15 minuten |
| 2 | Klaar (2026-12-14): 23 dekkingskaarten, `answer`, `interview set`, `coverage`, skill `peerctx-interview`. Zie [Interview](interview.md) |
| 3 | Wacht op het interview zelf |
| 4 | Klaar (2026-12-14): profiel en context met bronnen, controle op gevoeligheid, index in het instructiebestand, skill `peerctx-distill`. Zie [Distilleren](distilleren.md) |
| 6 | Klaar (2026-12-14): scopes per map en repo, zijdeuren verborgen via `.git/info/exclude`, `post-checkout`-hook voor nieuwe worktrees, `where`, `sync --here`, `scope new\|list\|export`, skill `peerctx-scope`. De stacklaag volgt met fase 5. Zie [Scopes](scopes.md) |
| 5 | Klaar voor .NET (2026-12-14): stijlbank `dotnet` met 21 keuzevragen, `stack list\|choices\|choose\|build\|copy`, gegenereerde `.editorconfig`, `principles.md` als stacklaag, skill `peerctx-style`. Nog te doen: stijlbanken voor TypeScript/React, Rust en infra, en de controle met `dotnet format`. Zie [Codestijl](codestijl.md) |
| 7 | Klaar (2026-12-14): `gap add\|list\|close`, gaten eerst in `coverage`, `answer list --stale` en `answer confirm`, opfrismodus in de interviewskill, instructie onderaan het globale bestand, skill `peerctx-learn`. Het ontwerp sprak van `interview --refresh`; dat werd een modus van de skill. Zie [Interview](interview.md#feedbacklus). Nog te doen door jou: projectmemory verhuizen met `peerctx-learn` |
| Site | Gebouwd (2026-12-14): Starlight in `site/`, workflow `site.yml` bouwt bij elke PR en publiceert vanaf `main` op GitHub Pages; linkcontrole met `starlight-links-validator`. Pagina's: start, Getting started, Concepts, Interview, Code style, Scopes, drie gidsen, referentie en vergelijking. `peerctx new` zet een content-repo klaar. Agent-containers volgen met fase 8 |
| 8 | Gepland |

## Proposals after sync status and autosync

Guided setup for a second computer is available in v0.9.0. See [Connect a computer](../site/src/content/docs/guides/connect.md).

Release v0.9.0 also includes these commands.

- `peerctx rule add` previews and saves a global, machine or project rule. See [Add a rule from the terminal](../site/src/content/docs/guides/project-rule.md#add-a-rule-from-the-terminal).
- `peerctx machine list` shows configured agents, engagements and the last confirmed full apply. `peerctx machine report` lets the user share that confirmation explicitly. See [Check other machines](../site/src/content/docs/guides/autosync.md#check-other-machines).

## Publishing a new machine registration from the wizard

In v0.9.0, `peerctx connect` saves `machines/<name>.toml` locally. In v0.10.0 and later, the wizard shows the new file, remote and branch. Choosing **publish** saves the file, commits it and pushes it to that branch. The wizard also offers **commit** and **save** for local registration. The first sync is reviewed separately.

Acceptance checks for registering `laptop01`:

- With an unrelated change staged, publish the registration. A second checkout can pull `machines/laptop01.toml`, and the unrelated change stays staged on the laptop.
- If pushing would also publish other local commits, show those commits and ask whether to include them. The user can keep everything local.
- If the commit fails, keep the saved registration. If the push fails, show the local commit ID and how to retry. Retrying should reuse the existing commit and respect remote changes.

In v0.10.0 and later, `peerctx rule add` can also publish approved rules and remember the choice for each content checkout. See [automatic rule publishing](../site/src/content/docs/guides/project-rule.md#publish-approved-rules-automatically).

## Planned setup and daily sync

- Start with `peerctx connect`. Accept a pasted checkout path, including a quoted Windows path with spaces. If the path cannot be opened, explain the problem and let the user correct it in the same prompt.
- Show one setup summary with the machine, agents, registration destination, affected files and receiving schedule. Once confirmed, publish the registration, apply the context and enable scheduled receiving. Recognize an existing external scheduler such as `peerctx-sync.timer` on devbox01 and keep its existing job.
- On a temporary network failure, keep the pending operation and retry on the next scheduled run. After an interruption, resume from the completed step. Surface conflicts, missing permissions or other decisions in `peerctx status`, alongside the last successful apply and the action needed to continue.

Acceptance check: connect a Windows laptop using a quoted path and publish a rule containing `PEERCTX-LAPTOP-01` from devbox01. The laptop should receive and apply it without a manual Git or sync command. Repeat with the laptop offline during the first scheduled run. After reconnection, `peerctx status` should show the applied commit and time, with one registration, one rule commit and one receiving job.

## Planned editor and documentation improvements

- **Open source files in an editor.** Let users browse editable files in their linked content repo by scope. Show what each file controls and its path, then open the selection in their preferred editor. For example, someone changing a laptop rule should be able to pick the laptop by name, edit its source file and review the diff before syncing.
- **Show what a documentation step looks like in use.** Try a reusable Astro terminal component for CLI guides, with a copyable command and its expected output. Start with `peerctx status` after a sync so readers can recognize the applied commit and timestamp. For an LLM-driven task such as the interview, try a chat component showing the assistant's question and the user's reply. Check both examples on desktop and mobile before using the pattern across the guides.

## Planned rule visibility and history

- **What changed on this device?** `peerctx changes` compares rules and skills between the last two recorded successful full applies, grouped by workspace. It shows apply times, rule text changes, and skill revisions. Earlier installations need two new full applies to establish this history.
- **Why does this rule apply here?** A proposed `peerctx explain "tests"` command would find matching rules and show each source file, scope and reason it applies to the selected machine or project. Offer to open the matching source in the editor.
- **Where does each rule go?** Build a local matrix with rules as rows and destinations as columns. Compare machine-wide instructions on a personal device and a work device with instructions inside specific client repos, including two clients on the same laptop. Mark each cell as included, excluded or unknown. Selecting it should show the source, the applicable engagement, its disclosure level and any scope match that determined the outcome. Use the same selection logic as sync. Label the configuration preview and show the last confirmed apply separately when available. Explain that sensitivity filters generated agent instructions while the source files may still exist in the device's Git checkout.

Acceptance example for the matrix: configure a personal machine with a private engagement and a work laptop serving clients A and B at professional disclosure. A private global preference appears in the personal machine's generated instructions and is excluded from the work laptop's global instructions. A rule scoped to client A's repo appears there and is excluded from client B's repo on that same laptop. Selecting any of those cells explains why.

## Planned device disconnect and uninstall

A person retiring a laptop should be able to see what peerctx installed, disconnect that device and remove the CLI. Keep the shared context repo, its local checkout (including unpublished work) and the other devices' configuration by default.

- **Preview local cleanup.** A proposed `peerctx disconnect --dry-run` should list the scheduler job, generated agent instructions and skills, Git hooks and exclude entries, and local configuration and state. Show which items peerctx owns, which have been edited, and which an external tool manages.
- **Disconnect the device.** Stop the peerctx-managed job before cleanup. Remove generated files whose recorded hashes still match and Git integration that can be attributed to peerctx. Preserve edited or unrecognized files and report their paths. If an external scheduler such as the Ansible-managed devbox timer is still active, identify it and explain where to disable it before proceeding. Allow cleanup to be retried after interruption.
- **Remove the executable.** Document the final step for each installation method, including WinGet, Cargo, manual archives and Ansible. Check for another copy on PATH and for provisioning that would reinstall the CLI. Offer removal of the shared machine registration as a separate, reviewed change.

Acceptance check: disconnect a laptop with one hand-edited agent file and an unpushed context commit. The preview identifies both. After uninstall, the edited file and commit are recoverable, the laptop's managed job is gone, and the other machine still syncs.

## Planned agent management on registered computers

Today, adding an agent after registration requires [editing the machine file](../site/src/content/docs/guides/connect.md#add-an-agent-later). Let users manage that setting from the CLI.

- `peerctx agent list` shows configured agents and which ones peerctx detects locally. Installation on another computer is unknown.
- `peerctx agent add codex` enables an agent for the linked computer. Support `--machine laptop` for another registered computer and preserve existing settings. Explain how to install the agent separately if needed.
- `peerctx agent remove codex` disables the agent for that computer. Preview affected instructions, skills and conflicts before confirmation. Keep shared files needed by remaining agents and protect manual edits.

Acceptance check: add Codex to a laptop already using Claude Code, repeat the command without duplicating it, then remove Codex. Claude's files and other computers stay unchanged. A pre-existing Codex instructions file survives all three steps.
