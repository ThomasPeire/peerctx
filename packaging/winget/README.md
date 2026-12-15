# Publishing peerctx to WinGet

The Release workflow runs the WinGet job after the release archives have been uploaded. For stable tags it downloads the public Windows x64 ZIP, checks its SHA-256 against the published checksum and generates the three catalog manifests. A Windows runner validates them, installs the package and checks the version through the installed `peerctx` command.

1. Download the `winget-vX.Y.Z` artifact from the successful workflow run and extract it to a directory. To regenerate it for an existing release, run the **WinGet** workflow manually with the release tag.
2. Check [existing package PRs](https://github.com/microsoft/winget-pkgs/pulls?q=is%3Apr+ThomasPeire.peerctx) for the version. Submit the extracted directory with [Microsoft's WinGetCreate](https://github.com/microsoft/winget-create) on Windows. The tool prompts for GitHub sign-in if needed.

   ```powershell
   wingetcreate submit .\winget-vX.Y.Z
   ```

3. Follow the Microsoft PR through validation and review. Once it merges, run the **WinGet** workflow with the same tag and **Test installation from the public WinGet catalog** enabled. Catalog indexing can take time after merge.
