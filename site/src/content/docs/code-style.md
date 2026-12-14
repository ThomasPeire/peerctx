---
title: Code style
description: Code style in three layers, style banks with choice questions, and where the .editorconfig and principles end up.
---

Code style is more than formatting. An `.editorconfig` catches braces and `var`, but not clean code or when to abstract. peerctx treats code style in three layers.

| Layer | Examples | Form | Where |
| --- | --- | --- | --- |
| Enforceable | Braces, `var`, namespaces, naming rules | A generated `.editorconfig` | `stacks/<stack>/choices.toml` and `.editorconfig` |
| Principles | Function size, error handling, when to abstract, tests | Prose with a wrong and a right example | `stacks/<stack>/principles.md`; language-neutral ones in `context/` |
| Way of working | A clean-up pass before a merge, small commits | A short rule or a skill | `context/` or `skills/` |

What a tool can enforce goes into the tool, not into prose. Every principle gets an example: agents follow an example better than a rule.

## The style interview

Ask your agent: "set up my code style for .NET" (`/peerctx-style`).

1. **Choices.** For each choice in the style bank, the agent shows the options as code samples and records your pick with `peerctx stack choose`. peerctx regenerates the `.editorconfig` after every pick.
2. **Principles.** Scenario questions: two versions of the same code, or a situation ("this method is 60 lines; what do you do?"). Your choice, your reason and your example become a rule in `principles.md`.

```console
$ peerctx stack choices dotnet
.NET (C#) (3 of 21 picked)
  indent                   [spaces-4]  spaces-2  tabs
  braces                   [new-line]  same-line
  var                      always  [when-apparent]  never
  ...
```

## Style banks

| Stack | Choices |
| --- | --- |
| `dotnet` | Indentation, line endings, severity, braces, braces around one line, `var`, target-typed `new()`, collection expressions, namespaces, `using` placement and order, `this.`, keywords or framework names, access modifiers, expression bodies, primary constructors, `using` declarations, switch expressions, null checks, private field names, the `I` prefix, the `Async` suffix |

TypeScript/React, Rust and infrastructure follow.

The `severity` choice decides how strict the code-style options are: `warning` shows them in the build (with `EnforceCodeStyleInBuild`), `suggestion` only in the editor.

## Where it ends up

A scope uses a stack with `stacks = ["dotnet"]` in its `scope.toml`.

| What | Where |
| --- | --- |
| `principles.md` | In the context of every scope that uses the stack |
| `.editorconfig` | In every mapped folder whose scope uses the stack, with `root = true`. A repo's own `.editorconfig` still wins for the keys it sets |
| One repo | `peerctx stack copy dotnet` copies the files into the repo, to commit there as the repo's own |

`peerctx doctor` warns when a generated file no longer matches the picks, for example after an update of peerctx; `peerctx stack build` regenerates it.
