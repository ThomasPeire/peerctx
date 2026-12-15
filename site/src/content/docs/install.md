---
title: Install peerctx
description: Install the release for your computer and check which version your terminal uses.
---

Install peerctx on each computer where you want it to write instructions. You also need Git and a supported assistant such as Claude Code or Codex.

## Linux and macOS

Download the `.tar.gz` for your computer and its matching `.sha256` file from [GitHub Releases](https://github.com/ThomasPeire/peerctx/releases/latest). Open a terminal in the download folder. These examples use release **v0.7.0**. Set `version` to the tag you downloaded.

```sh
version=v0.7.0
```

Choose the line that matches your computer (`uname -sm` shows the OS and processor).

| Computer | Run in the terminal |
| --- | --- |
| Linux x86_64 | `target=x86_64-unknown-linux-gnu` |
| Mac with Apple silicon (arm64) | `target=aarch64-apple-darwin` |
| Mac with Intel (x86_64) | `target=x86_64-apple-darwin` |

```sh
archive="peerctx-${version}-${target}.tar.gz"
```

On Linux run `sha256sum -c "$archive.sha256"`. On macOS run `shasum -a 256 -c "$archive.sha256"`. Continue when it reports `OK`.

```sh
mkdir -p "$HOME/.local/bin"
tar -xzf "$archive" -C "$HOME/.local/bin" peerctx
export PATH="$HOME/.local/bin:$PATH"
peerctx --version
```

Add the same `export PATH` line to your shell startup file (usually `~/.bashrc` for Bash or `~/.zshrc` for Zsh) so new terminals also find peerctx.

## Windows x64

Download the Windows `.zip` and its matching `.sha256` file from [GitHub Releases](https://github.com/ThomasPeire/peerctx/releases/latest). In PowerShell, open the download folder and run the following. Adjust the archive name if you downloaded a newer release.

```powershell
$archive = 'peerctx-v0.7.0-x86_64-pc-windows-msvc.zip'
$expected = ((Get-Content "$archive.sha256") -split '\s+')[0]
if ((Get-FileHash $archive -Algorithm SHA256).Hash -ne $expected) { throw 'Checksum mismatch' }
$unpack = Join-Path $env:TEMP ([guid]::NewGuid().ToString())
Expand-Archive $archive $unpack
$bin = Join-Path $env:LOCALAPPDATA 'Programs\peerctx'
New-Item -ItemType Directory -Force $bin | Out-Null
Copy-Item (Join-Path $unpack 'peerctx.exe') $bin -Force
$userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
if (($userPath -split ';') -notcontains $bin) {
    [Environment]::SetEnvironmentVariable('Path', "$userPath;$bin", 'User')
}
$env:Path += ";$bin"
peerctx --version
```

Track the first WinGet release in the [catalog submission](https://github.com/microsoft/winget-pkgs/pull/506867). Once `winget show --id ThomasPeire.peerctx --exact --source winget` lists the package, install it with the following command. For later versions, see [Update peerctx](/peerctx/guides/update/#installed-with-winget).

```powershell
winget install --id ThomasPeire.peerctx --exact --source winget
```

## Build from source

With Rust installed, clone the source checkout. To build the documented release, check out its tag first.

```sh
git clone https://github.com/ThomasPeire/peerctx.git
cd peerctx
git switch --detach v0.7.0
cargo install --locked --path crates/peerctx
peerctx --version
```

Continue with [your first content repo](/peerctx/getting-started/#create-a-content-repo) or [connect an existing repo](/peerctx/guides/connect/). For a later release, see [Update peerctx](/peerctx/guides/update/).
