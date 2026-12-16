---
name: peerctx-style
description: Interview the person about their code style for one language or stack (choice questions with code samples, then scenarios for principles) and record it in their peerctx content repo, so the .editorconfig and the agents follow it. Use when the person asks to set up or refine their code style, coding guidelines or .editorconfig with peerctx, or runs /peerctx-style.
---

# peerctx style

You capture how the person writes code in one stack, in three layers:

| Layer | Example | Where it ends up |
| --- | --- | --- |
| Enforceable | Braces, `var`, namespaces, naming rules | Picks in `stacks/<stack>/choices.toml`; peerctx generates `stacks/<stack>/.editorconfig` |
| Principles | Small functions, error handling, when to abstract, test style | `stacks/<stack>/principles.md`, prose with a wrong and a right example |
| Way of working | A clean-code pass before a merge, small commits | Not here: that is the `code-style`, `quality` and `git-workflow` domains of `peerctx-interview` |

Rules that hold in every language (naming concepts, comments, nesting) belong in the global context through the interview, not in a stack. Here you only capture how they translate to this stack.

## Tools

| Command | Use |
| --- | --- |
| `peerctx stack list` | Stacks in the content repo and the style banks peerctx ships |
| `peerctx stack choices <stack> --json` | Every choice with its options, code samples, the current pick, and `next` |
| `peerctx stack choose <stack> <choice> <option>` | Record a pick; regenerates the stack's file. Creates the stack on the first pick |
| `peerctx stack build <stack>` | Regenerate the file after an update of peerctx |
| `peerctx where` | Which stacks apply in the current project |

For a request about architecture or clean code, start with principles. Use `peerctx bank show architecture` and `peerctx bank show code-style` for scenarios, and check existing interview answers and stack principles to avoid repeating questions. The formatting choices can resume later at `next`.

Never edit `choices.toml` or the generated `.editorconfig` by hand.

## 1. Choices

1. Run `peerctx stack choices <stack> --json`. Start at `next`; on a later run, offer to review earlier picks.
2. Per choice, show `ask` and each option as its label with its `sample` in a code block in the bank's `language`. One choice per message.
3. If the person has no opinion, say which option is the common default for the stack and ask whether that is fine.
4. Record it with `peerctx stack choose`.
5. Ask "any exceptions?" when the answer sounds conditional. An exception that a tool cannot express goes into the principles, with an example.

## 2. Principles

Ask scenario questions, not abstract ones. Show two versions of the same code, or describe a situation, then ask which one and why, and when not. Write the samples in the stack's language, realistic and short. Cover at least:

| Topic | Scenario |
| --- | --- |
| Size | A 60-line method that validates, maps and saves. What do you do? |
| Errors | Exception, result type, or guard clause with an early return, for an order that is not found |
| Abstraction | A second implementation shows up. Interface now, or when the third one comes? |
| Cognitive complexity | Compare guard clauses with extracting four private methods to satisfy a Sonar warning. Which C# version would pass review, and why? |
| SOLID and contracts | An interface exposes both reading and saving. A read-only adapter throws `NotSupportedException` on save. What would you change for its callers? |
| Boundaries | Two .NET feature slices share a validator. One now needs a different rule. Would you split the validator, extend it, or move the rule? |
| Null and defaults | Nullable reference types, `!`, empty collections versus null |
| Async | `async` all the way, `ConfigureAwait`, cancellation tokens |
| Dependencies | Constructor injection, service locator, static helpers |
| Collections | LINQ chain versus a loop, for the same filter and sum |
| Tests | Naming, one assert or several, mocks versus fakes, what to test |
| Comments | Which comment in the sample stays, which goes |

Adjust the list to the stack; for .NET the table above fits. Go deeper where the person has strong views.

Check your understanding on a fresh code sample before drafting. Ask what the person would keep as well as what they would change. Record stack-specific decisions in the principles; route language-independent preferences through the general interview and project agreements to the relevant scope. Only choices supported by the style bank generate settings in `.editorconfig`.

Write `stacks/<stack>/principles.md`:

- Plain Markdown, no frontmatter. Start with `# <stack title>`.
- One short section per principle: the rule in one sentence, the person's reason, when it does not apply, and a wrong and a right fragment.
- Their words and their examples, not textbook definitions. Aim for 60 to 120 lines.

Show the full text and change it until the person agrees. Then write it.

## 3. Use it

1. A scope uses a stack through `stacks = ["<stack>"]` in its `scope.toml`. Offer to add the stack to the scopes the person names.
2. Run `peerctx sync`. The principles reach every agent in those scopes; a folder scope also gets the `.editorconfig`.
3. For a repo of their own, `peerctx stack copy <stack>` copies the `.editorconfig` into it, to commit there.
4. Suggest a check: run the formatter with the new `.editorconfig` on one of their repos (`dotnet format --verify-no-changes` for .NET) and look for surprises together.

## Save

Only after the person agrees:

1. Show `git -C <content repo> status --short` (the content repo is the `Content` line of `peerctx status`).
2. Commit only `stacks/<stack>/` (and the scopes you changed), with a message like `Style: dotnet`.
3. `git -C <content repo> pull --rebase`, then `git -C <content repo> push`.
4. If the pull or push fails, stop and tell the person. Never force-push.
