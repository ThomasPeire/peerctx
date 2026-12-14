---
title: Scopes
description: Context per map en per repo, ook voor een map met meerdere repo's, en hoe peerctx bepaalt waar iets terechtkomt.
lastUpdated: 2026-12-14
---

Stand: **gebouwd** (fase 6 in het [plan](plan.md)). De stacklaag komt uit [Codestijl](codestijl.md).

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
| `stacks` | Stacks die hier gelden (zie [Codestijl](codestijl.md)). Hun `principles.md` komt in de scopebestanden, hun bestanden (zoals `.editorconfig`) in de gemapte map |

`context.md` is gewone Markdown zonder frontmatter. Een scope zonder `context.md` matcht wel, maar schrijft niets.

Een opdracht kan ook een `engagements/<naam>/context.md` hebben. Die tekst komt in elke scope van de opdracht, en niet in het globale bestand.

Een scope geldt enkel op een machine die de opdracht ervan heeft. Een map mappen van een opdracht die de machine niet heeft, geeft een fout.

## Matchen, ook op andere toestellen

| Soort | Matcht op | Waarom |
| --- | --- | --- |
| Repo | De git-remote | Die is op elk toestel dezelfde, ook als het pad verschilt |
| Map | Een pad per machine | Een map heeft geen remote, en het pad verschilt per toestel |

Het pad van een map staat in de machine:

```toml
# machines/work-laptop.toml
repo_roots = ["~/repos"]

[folders]
shop = "~/repos/acme/shop"
```

| Veld | Betekenis |
| --- | --- |
| `[folders]` | Map-scope = pad op deze machine. `~/` is de thuismap, andere paden moeten absoluut zijn |
| `repo_roots` | Mappen waaronder `sync` repo's zoekt, tot 3 niveaus diep. Verborgen mappen en de inhoud van een repo slaat het over |

`sync` kijkt naar:

1. de gemapte mappen en de repo's eronder;
2. de repo's onder `repo_roots`;
3. de repo's waar peerctx al een zijdeur schreef. Zo blijft een worktree buiten die mappen (via `sync --here`) bij elke `sync` behouden.

Een repo matcht als een patroon van een repo-scope past op een van zijn remotes (`*` is eender welke tekens, `/` inbegrepen; `?` is één teken). Past er geen, maar ligt de repo in een gemapte map, dan krijgt hij de lagen van die map.

## Waar peerctx schrijft

De agents zoeken op een andere manier naar boven:

| Agent | Leest een `AGENTS.md` in een bovenliggende map? |
| --- | --- |
| Claude Code | Ja, alle mappen vanaf de werkmap naar boven |
| Codex | Nee, enkel van de repo-root naar beneden |
| Antigravity | Nee, enkel tot de repo-root |

Daarom schrijft peerctx de laag van een map-scope op twee plaatsen:

1. **In de map zelf**: `<map>/AGENTS.md` (en `<map>/CLAUDE.md` met `@AGENTS.md` als Claude op de machine staat). Dit geldt voor werk over de services heen, en voor Claude in elke map eronder.
2. **In elke repo eronder, via een zijdeur.** De gecommitte bestanden van het team blijven onaangeroerd, en `git status` blijft leeg:

| Agent | Zijdeur in de repo | Verborgen via |
| --- | --- | --- |
| Claude Code | `.claude/rules/peerctx.md` | `.git/info/exclude` |
| Codex | `AGENTS.override.md`: de map- en repolaag plus de eigen `AGENTS.md` van de repo, samengevoegd | `.git/info/exclude` |
| Antigravity | `.agents/rules/peerctx.md` | `.git/info/exclude` |

| Agent | Wat in de zijdeur staat |
| --- | --- |
| Claude Code | Enkel wat Claude nog niet via de `CLAUDE.md` van de map erboven leest. Zonder eigen repo-scope schrijft peerctx dus niets |
| Codex | Alle lagen, met de `AGENTS.md` van de repo bovenaan |
| Antigravity | Alle lagen, met frontmatter `trigger: always_on`: zonder geldige trigger negeert Antigravity de regel |

Aandachtspunten:

- Codex leest `AGENTS.override.md` in plaats van `AGENTS.md` in dezelfde map. peerctx moet het bestand dus opnieuw genereren als de `AGENTS.md` van de repo verandert (`sync`, plus de hook hieronder).
- `.git/info/exclude` geldt voor alle worktrees van een repo.
- Verdwijnt een scope, dan verwijdert `sync` de zijdeuren. De regels in `.git/info/exclude` blijven staan; ze kunnen geen kwaad.
- Lege mappen ruimt peerctx enkel op onder een verborgen map (`.claude/rules`), nooit een gewone map zoals een map-scope.
- Eigendom werkt zoals bij de globale laag: een bestand dat peerctx niet schreef, wordt nooit overschreven.

## Nieuwe worktrees

`sync` zet in elke repo met zijdeuren een `post-checkout`-hook (`.git/hooks/post-checkout`). Die draait `peerctx sync --here` na elke branch-checkout, ook bij `git worktree add`. Zo krijgt een nieuwe worktree (T3, Paperclip) de zijdeuren meteen. De hooks staan in de gedeelde `.git`-map, dus één hook geldt voor alle worktrees.

| Situatie | Wat peerctx doet |
| --- | --- |
| Geen hook | Schrijft de hook |
| Een oudere hook van peerctx | Schrijft de nieuwe versie |
| Een eigen `post-checkout` van de repo | Laat die staan |
| `core.hooksPath` is gezet (husky en dergelijke) | Laat het staan |

De hook faalt nooit een checkout: staat `peerctx` niet op het `PATH`, of loopt de sync mis, dan gaat git gewoon verder. `peerctx where` toont de stand van de hook. Verdwijnt de scope, dan blijft de hook staan; hij doet dan niets meer.

## Volgorde

Van specifiek naar algemeen. Wat hoger staat, wint:

| # | Laag | Bron |
| --- | --- | --- |
| 1 | Team | De gecommitte `AGENTS.md` van de repo |
| 2 | Repo-scope | `scopes/<repo>/` |
| 3 | Map-scope | `scopes/<map>/` |
| 4 | Stack | `stacks/<naam>/principles.md` |
| 5 | Opdracht | `engagements/<naam>/` |
| 6 | Machine | `machines/<naam>.md` |
| 7 | Globaal | `context/` |

Lagen 2 tot 5 staan in de bestanden van de scope. Lagen 6 en 7 komen uit het globale instructiebestand, dat elke agent toch al laadt.

Teamregels winnen van je persoonlijke voorkeur: in een gedeelde repo beslist het team. Het gegenereerde bestand zegt die volgorde bovenaan, zodat de agent ze ook kent.

## Persoonlijk of team

Kies per stuk context:

| Hoort bij | Waar | Wie committ |
| --- | --- | --- |
| Jou (je werkwijze, je notities over het project) | Een scope in de content-repo | peerctx, in je privérepo |
| Het team (build, tests, afspraken die iedereen volgt) | De `AGENTS.md` van de repo zelf | Jij, als gewone wijziging in de repo |

`peerctx scope export <scope>` drukt een voorstel af voor de `AGENTS.md` van een repo: de context van de scope en van zijn map-scope, zonder de context van de opdracht (die is persoonlijk). Inkorten tot wat het hele team volgt en committen doe je zelf.

## Commando's

| Commando | Stand | Doet |
| --- | --- | --- |
| `peerctx where` | Gebouwd | Toont voor de huidige map welke scopes en lagen gelden, uit welk bestand ze komen en wat peerctx hier schrijft |
| `peerctx sync` | Gebouwd | Globaal plus alle scopes die op deze machine matchen |
| `peerctx sync --here` | Gebouwd | Enkel de huidige repo of gemapte map (voor de hook) |
| `peerctx status` | Gebouwd | Toont ook de scopes op de machine en ontbrekende mappen |
| `peerctx scope new <naam> --folder <pad>` | Gebouwd | Maakt een map-scope aan en mapt de map voor deze machine in `machines/<naam>.toml` (opmaak en commentaar blijven) |
| `peerctx scope new <naam> --repo` | Gebouwd | Maakt een repo-scope voor de repo in de huidige map. Patroon `*/<laatste deel van de remote>`, zodat SSH en HTTPS allebei matchen. In een gemapte map wordt die map de `parent` |
| `peerctx scope list` | Gebouwd | Elke scope, zijn opdracht en waar hij op deze machine geldt |
| `peerctx scope export <scope>` | Gebouwd | Voorstel voor een gecommitte `AGENTS.md` |
| Skill `peerctx-scope` | Gebouwd | Interview over het project: doel, architectuur, domeintermen, afspraken, build en tests, valkuilen, beslissingen. Leest eerst de code en schrijft `scopes/<naam>/context.md` na akkoord |

`scope new` kiest de enige opdracht van de machine; heeft de machine er meer, geef dan `--engagement`. Het resultaat wordt meteen gecontroleerd; is het ongeldig, dan verandert er niets.

Het ontwerp sprak van `interview --scope` en `export`. Het projectinterview werd een eigen skill, omdat het geen dekkingskaart of antwoorden gebruikt maar rechtstreeks één bestand schrijft. `export` staat onder `scope`, bij de andere scopecommando's.

## Klaar als

- In een map met meerdere repo's ziet elke agent de map-scope, in de map zelf en in elke repo eronder.
- `git status` in die repo's blijft leeg.
- Een nieuwe worktree heeft de zijdeuren zonder handwerk.
- `peerctx where` legt in elke map uit waar de context vandaan komt.
