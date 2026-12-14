---
title: Scopes
description: Ontwerp voor context per map en per repo, ook voor een map met meerdere repo's, en hoe peerctx bepaalt waar iets terechtkomt. Gepland voor fase 6.
lastUpdated: 2026-12-14
---

Stand: **gepland** (fase 6 in het [plan](plan.md)). Deze pagina is het ontwerp dat de ontwikkeling volgt.

Een scope is een benoemde plek met context: een map met meerdere repo's (bv. een product met meerdere services) of één repo. Elke scope hoort bij een opdracht, en die bepaalt de gevoeligheid.

## In de content-repo

```text
scopes/
  shop/
    scope.toml      kind = "folder", engagement = "acme", stacks = ["dotnet"]
    context.md      architecture, services, domain terms, conventions, pitfalls
  shop-orders/
    scope.toml      kind = "repo", parent = "shop", remotes = ["*/shop-orders*"]
    context.md
  peerhub/
    scope.toml      kind = "repo", engagement = "self", remotes = ["*/peerhub.git"]
    context.md
```

| Veld in `scope.toml` | Betekenis |
| --- | --- |
| `kind` | `folder` (een map met repo's) of `repo` |
| `engagement` | De opdracht. Een repo-scope met `parent` erft die van de ouder |
| `parent` | Optioneel: de map-scope waaronder de repo valt |
| `remotes` | Bij `repo`: glob-patronen op de git-remote |
| `stacks` | Stacks die hier gelden (zie [Codestijl](codestijl.md)) |

## Matchen, ook op andere toestellen

| Soort | Matcht op | Waarom |
| --- | --- | --- |
| Repo | De git-remote | Die is op elk toestel dezelfde, ook als het pad verschilt |
| Map | Een pad per machine | Een map heeft geen remote, en het pad verschilt per toestel |

Het pad van een map staat in de machine:

```toml
# machines/work-laptop.toml
[folders]
shop = "~/repos/acme/shop"
```

## Waar peerctx schrijft

De agents zoeken op een andere manier naar boven:

| Agent | Leest een `AGENTS.md` in een bovenliggende map? |
| --- | --- |
| Claude Code | Ja, alle mappen vanaf de werkmap naar boven |
| Codex | Nee, enkel van de repo-root naar beneden |
| Antigravity | Nee, enkel tot de repo-root |

Daarom schrijft peerctx de laag van een map-scope op twee plaatsen:

1. **In de map zelf**: `<map>/AGENTS.md` (en `<map>/CLAUDE.md` met `@AGENTS.md`). Dit geldt voor werk over de services heen, en voor Claude in elke map eronder.
2. **In elke repo eronder, via een zijdeur.** De gecommitte bestanden van het team blijven onaangeroerd, en `git status` blijft leeg:

| Agent | Zijdeur in de repo | Verborgen via |
| --- | --- | --- |
| Claude Code | `.claude/rules/peerctx.md` | `.git/info/exclude` |
| Codex | `AGENTS.override.md`: de map- en repolaag plus de eigen `AGENTS.md` van de repo, samengevoegd | `.git/info/exclude` |
| Antigravity | `.agents/rules/peerctx.md` | `.git/info/exclude` |

Aandachtspunten:

- Codex leest `AGENTS.override.md` in plaats van `AGENTS.md` in dezelfde map. peerctx moet het bestand dus opnieuw genereren als de `AGENTS.md` van de repo verandert (`sync`, plus de hook hieronder).
- Een `post-checkout`-hook draait `peerctx sync --here`, zodat een nieuwe worktree (T3, Paperclip) de zijdeuren meteen krijgt. `.git/info/exclude` geldt voor alle worktrees van een repo.
- Eigendom werkt zoals bij de globale laag: een bestand dat peerctx niet schreef, wordt nooit overschreven.

## Volgorde

Van specifiek naar algemeen. Wat hoger staat, wint:

| # | Laag | Bron |
| --- | --- | --- |
| 1 | Team | De gecommitte `AGENTS.md` van de repo |
| 2 | Repo-scope | `scopes/<repo>/` |
| 3 | Map-scope | `scopes/<map>/` |
| 4 | Stack | `stacks/<naam>/` |
| 5 | Opdracht | `engagements/<naam>/` |
| 6 | Machine | `machines/<naam>.md` |
| 7 | Globaal | `context/` |

Teamregels winnen van je persoonlijke voorkeur: in een gedeelde repo beslist het team. Het gegenereerde bestand zegt die volgorde bovenaan, zodat de agent ze ook kent.

## Persoonlijk of team

Kies per stuk context:

| Hoort bij | Waar | Wie committ |
| --- | --- | --- |
| Jou (je werkwijze, je notities over het project) | Een scope in de content-repo | peerctx, in je privérepo |
| Het team (build, tests, afspraken die iedereen volgt) | De `AGENTS.md` van de repo zelf | Jij, als gewone wijziging in de repo |

`peerctx export` kan een voorstel maken voor de `AGENTS.md` van een repo, op basis van een scope. Committen doe je zelf.

## Commando's

| Commando | Doet |
| --- | --- |
| `peerctx scope new <naam> --folder <pad>` | Maakt een map-scope aan in de content-repo en de mapping voor deze machine |
| `peerctx scope new <naam> --repo` | Maakt een repo-scope aan voor de repo in de huidige map, met de remote als patroon |
| `peerctx interview --scope <naam>` | Interview over het project: architectuur, services, domeintermen, afspraken, valkuilen. Schrijft naar `scopes/<naam>/` |
| `peerctx where` | Toont voor de huidige map welke scopes en lagen gelden, uit welk bestand ze komen en waar peerctx zou schrijven |
| `peerctx sync` | Globaal plus alle scopes die op deze machine matchen |
| `peerctx sync --here` | Enkel de scopes voor de huidige repo of map (voor de hook) |
| `peerctx export <scope>` | Voorstel voor een gecommitte `AGENTS.md` |

## Klaar als

- In een map met meerdere repo's ziet elke agent de map-scope, in de map zelf en in elke repo eronder.
- `git status` in die repo's blijft leeg.
- Een nieuwe worktree heeft de zijdeuren zonder handwerk.
- `peerctx where` legt in elke map uit waar de context vandaan komt.
