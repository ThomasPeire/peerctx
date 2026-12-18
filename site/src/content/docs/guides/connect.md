---
title: Connect a computer or an agent
description: Connect a second computer to your content repo, review conflicts and apply the shared rules.
---

In this example, your desktop already uses peerctx and you want to connect your laptop to the same private content repo. Use your own machine names in the commands and file paths below. For an employer's computer, [choose what may reach the device](/guides/work-laptop/) before cloning anything.

Git brings the source files to your laptop. peerctx uses its machine entry to generate the instructions and install skills in the right folders. [See the paths on Windows, Linux and macOS](/where-files-go/).

<span id="guided-setup-on-machine-02"></span>

## Guided setup on the new computer

With peerctx v0.9.0 or later, run the setup wizard on your **laptop**.

```sh
peerctx connect
```

Choose an existing checkout or enter the Git URL and a folder for a new clone. Select the existing entry for this computer or enter a unique name such as `laptop`.

### Choose engagements for a new machine

An **engagement** tells peerctx who you use this computer for. The wizard lists the engagements defined in your content checkout. With the starter repo you will see:

```text
  self: private
Engagements choices: self
Engagements [self]:
```

**On your personal laptop, press Enter to select `self`.** The name in brackets is the default. Here, `self` means your own work and `private` is its disclosure level. It allows public, professional and private context and profile files to reach your agents.

**Development builds after v0.13.1** also offer `+` when registering a new machine. Type `+` for a new engagement or `self,+` to keep both. Enter the new name and disclosure level. Review the selected sources before saving. Registration saves, commits or publishes the engagement and machine files together. Choose `cancel` to create neither. [Manage engagements later](/guides/consultant/#manage-engagements-from-the-cli).

For a work laptop, you can define an engagement named `work` in your content repo. Create `engagements/work/engagement.toml` with this setting and make sure the file is in the receiving checkout before running the wizard:

```toml
disclosure = "professional"
```

With both names listed, type `work` for a work-only laptop or `self, work` for a laptop used for both. The strictest selected disclosure applies to global context and profile files. Here, selecting `work` caps the generated output at `professional`, even when you also select `self`. The Git clone still contains the private source files. [Disclosure levels and examples](/concepts/#sensitivity-and-engagements).

### Choose agents and review the first sync

At the agents prompt, press Enter to accept the detected agents shown in brackets, or type the desired names from the list, separated by commas. In v0.9.0, confirm saving `machines/<name>.toml` locally, then commit and push that file from the checkout when you want to share it.

In v0.10.0 and later, the registration prompt shows the new file and its destination. Press Enter to **publish** to the configured upstream, or type **commit**, **save** or **cancel**. Publishing commits the machine file and leaves unrelated staged changes in place. If earlier commits would also be pushed, the wizard lists them and asks for confirmation. A rejected push keeps the local commit. Review the outgoing commits and upstream, retry the push, then rerun `peerctx connect` using the existing checkout to finish setup. The first sync still has its own preview.

Review the configured agents, disclosure level and file changes. Confirm the first sync to apply them. A file marked `conflict` keeps its current contents. For example, your handwritten Claude instructions stay in place while Codex receives the shared rule. Run `peerctx status` to see the result. A partial sync appears as an apply conflict until you resolve the file. Declining the first sync leaves the local link and agent files untouched. A requested clone or a machine entry you already saved stays on disk.

To skip the checkout and machine prompts, use `peerctx connect --content ./my-context --machine laptop`. Add `--clone <URL>` to clone into that folder. The preview and confirmation still run. For v0.8.0 and earlier, follow the manual steps below.

<span id="on-machine-01-register-machine-02"></span>

## Manual setup on the existing computer

Skip both manual setup sections if you used `peerctx connect`. Otherwise, open the content repo on your **desktop** and register the agents you want to use on your laptop. With peerctx v0.7.0 or later, repeat `--agent` for each one.

```sh
peerctx machine add laptop --engagement self --agent claude --agent codex
```

This creates `machines/laptop.toml`. For just Codex, use only `--agent codex`. To include Antigravity, add `--agent antigravity`. Use the existing work engagement instead of `self` on a work computer.

<details>
<summary>Using v0.6.0? Create the same entry by hand.</summary>

Create `machines/laptop.toml` with these contents:

```toml
engagements = ["self"]
agents = ["claude", "codex"]
```

</details>

Publish the new entry from your desktop.

```sh
git add -- machines/laptop.toml
git commit -m "Register laptop" -- machines/laptop.toml
git push
```

<span id="on-machine-02-link-the-clone"></span>

## Manual setup on the new computer

On your **laptop**, [install peerctx](/install/), Git and the selected assistants. Clone your private repo. Replace the URL with the one from your repo's **Code** menu. If you already cloned it, open that folder and run `git pull --ff-only` instead of cloning again.

```sh
git clone https://github.com/YOUR-ACCOUNT/my-context.git
cd my-context
peerctx init --content . --machine laptop
peerctx sync --dry-run
```

If the preview shows a conflict, [keep your existing instructions](/troubleshooting/#sync-reports-a-conflict) first. Then apply and check.

```sh
peerctx sync
peerctx doctor
```

Open the generated instructions for Claude (`~/.claude/CLAUDE.md`) or Codex (`~/.codex/AGENTS.md`) on your laptop. Look for the rule you verified on your desktop, such as `Lead code reviews with the highest-risk finding`. Start a new chat. [All agent paths](/reference/agents/).

## Add an agent later

On a computer already linked to peerctx, run `peerctx agent --help` to check availability. The commands below are in development builds after v0.13.1. For older releases, [edit the machine file](#manual-agent-setup).

### On this computer

Suppose you use Claude Code and want to enable Codex too. Install Codex separately. Then run the following commands on that computer.

```sh
peerctx agent list
peerctx agent add codex --dry-run
peerctx agent add codex
```

`list` shows which agents are configured and which commands peerctx detects on your PATH. An editor can still be installed if its command is missing. To choose interactively, omit the agent name. The supported names are `claude`, `codex` and `antigravity`.

Review the **full local sync** before confirming. It includes any pending changes. After confirmation peerctx updates the `agents` list in your machine file and runs sync. In this example, check `~/.codex/AGENTS.md` and `~/.agents/skills/`. [All agent paths](/reference/agents/).

If you see `conflict`, you can decline and [bring your own instructions into peerctx](/getting-started/#i-already-have-instructions) first. If you confirm, peerctx saves the setting, skips conflicting files, applies the other changes and reports an incomplete sync. Run `peerctx status` to check the result. Commit and push the machine file to share the setting.

### On another registered computer

```sh
peerctx agent list --machine laptop
peerctx agent add codex --machine laptop
```

This updates only `machines/laptop.toml` in your local checkout. The preview shows expected destinations. Only the laptop can check its installed commands and file conflicts. Commit and push the file. On the laptop, run `peerctx autosync run` or wait for [scheduled receiving](/guides/autosync/).

### Stop managing an agent

```sh
peerctx agent remove codex --dry-run
peerctx agent remove codex
```

The application stays installed. In the preview, `remove` deletes an unchanged file managed by peerctx. `release` keeps the file on disk and stops managing it. Files shared with another enabled agent stay in use. For example, Antigravity still uses workspace skills under `.agents/skills/` after you remove Codex.

Removing the last agent leaves the computer registered. You can enable an agent again later. Repeating an add or remove command leaves an already correct configuration alone.

### Manual agent setup

To enable another agent on your laptop, edit `machines/laptop.toml` in the content repo on your desktop. For example, to keep Claude and Codex and add Antigravity:

```toml
agents = ["claude", "codex", "antigravity"]
```

Commit and push the change from your desktop. On your **laptop**, install the new agent. If it already has an instructions file, [import your rules first](/getting-started/#i-already-have-instructions) when the sync preview reports a conflict. Run these commands inside the private repo.

```sh
git pull --ff-only
peerctx sync --dry-run
peerctx sync
peerctx doctor
```

For subsequent changes, you can [schedule the pull and sync](/guides/autosync/) on your laptop.
