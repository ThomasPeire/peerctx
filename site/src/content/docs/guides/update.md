---
title: Update peerctx
description: Upgrade the peerctx CLI on each computer and refresh the instructions and skills it writes for your assistants.
sidebar:
  order: 1
---

Update peerctx on **machine-01**, then repeat on **machine-02**. Each computer has its own copy of the CLI. If you [scheduled autosync](/peerctx/guides/autosync/), that job pulls your private content repo and applies its instructions. The CLI itself is updated through the method you used to install it.

Run `peerctx --version` on the computer you are updating. Compare it with the [latest release](https://github.com/ThomasPeire/peerctx/releases/latest).

## Installed from a release download

1. Download the new release archive for this computer. Choose Linux x86-64, macOS Apple silicon or Intel, or Windows x64. Extract the archive in a temporary folder.
2. Find the executable you currently run. On Linux or macOS, use `command -v peerctx`. In Windows PowerShell, use `(Get-Command peerctx.exe).Source`.
3. Replace the executable at that location with the extracted `peerctx` (or `peerctx.exe` on Windows). On Linux or macOS, if you own the destination, you can run the following command from the extracted folder.

   ```sh
   install -m 755 ./peerctx "$(command -v peerctx)"
   ```

If your machine is managed by Ansible or another deployment tool, update the release version and checksum in that configuration and apply it to the machine.

## Installed with WinGet

For a WinGet-managed installation on Windows, run this in PowerShell once the new version is listed in the WinGet catalog.

```powershell
winget upgrade --id ThomasPeire.peerctx --exact --source winget
```

## Built from source with Cargo

Open the **peerctx source checkout** on the computer you are updating. To install the latest published release, fetch the tags, check out the tag shown on the release page (replace `VERSION` with that tag, including the `v`), then rebuild.

```sh
git fetch --tags
git switch --detach VERSION
cargo install --locked --force --path crates/peerctx
```

## Verify and apply

On the computer you just updated, check the installed version, refresh the generated instructions and bundled skills, then check the setup.

```sh
peerctx --version
peerctx sync
peerctx doctor
```

Your existing machine link and interview answers carry over. Open a new assistant chat to use the refreshed instructions.
