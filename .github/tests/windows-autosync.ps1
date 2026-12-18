# Exercise the real Task Scheduler and a portable WinGet alias on a disposable runner.
$ErrorActionPreference = 'Stop'
if ($env:RUNNER_ENVIRONMENT -ne 'github-hosted' -or $env:RUNNER_OS -ne 'Windows') {
    throw 'This smoke test requires a disposable GitHub-hosted Windows runner.'
}
$root = Join-Path $env:RUNNER_TEMP ([guid]::NewGuid().ToString())
$alias = Join-Path $env:LOCALAPPDATA 'Microsoft\WinGet\Links\peerctx.exe'
$package = Join-Path $root 'Portable package\peerctx.exe'
$remote = Join-Path $root 'shared.git'
$first = Join-Path $root 'machine-01'
$second = Join-Path $root 'machine-02'
$task = 'peerctx-autosync-' + [Security.Principal.WindowsIdentity]::GetCurrent().User.Value

function Run($exe, [string[]]$argv) {
    $result = & $exe @argv
    if ($LASTEXITCODE -ne 0) { throw "$exe $argv exited with $LASTEXITCODE" }
    $result
}
function Wait-ForStatus($pattern) {
    $deadline = (Get-Date).AddSeconds(90)
    do {
        $summary = (Run $alias @('status')) -join "`n"
        if ($summary -match $pattern) { return $summary }
        Start-Sleep -Seconds 2
    } while ((Get-Date) -lt $deadline)
    $info = Get-ScheduledTaskInfo -TaskName $task
    throw "Timed out waiting for '$pattern'. Task result: $($info.LastTaskResult). Status: $summary"
}

function Assert-TaskResult([int]$expected) {
    $deadline = (Get-Date).AddSeconds(30)
    while ((Get-ScheduledTask -TaskName $task).State -eq 'Running' -and (Get-Date) -lt $deadline) {
        Start-Sleep -Milliseconds 200
    }
    $actual = (Get-ScheduledTaskInfo -TaskName $task).LastTaskResult
    if ($actual -ne $expected) { throw "Expected task result $expected, got $actual" }
}

Run cargo @('build', '--locked')
New-Item -ItemType Directory -Force (Split-Path $package), (Split-Path $alias) | Out-Null
Copy-Item target/debug/peerctx.exe $package
New-Item -ItemType SymbolicLink -Path $alias -Target $package | Out-Null
Run $alias @('new', $first, '--machine', 'machine-01')
Run $alias @('machine', 'add', 'machine-02', '--content', $first, '--agent', 'codex', '--engagement', 'self')
Run git @('-C', $first, 'config', 'user.name', 'Test')
Run git @('-C', $first, 'config', 'user.email', 'test@example.com')
Run git @('-C', $first, 'add', '.')
Run git @('-C', $first, 'commit', '-m', 'Initial rules')
Run git @('clone', '--bare', $first, $remote)
'yes' | & $alias connect --clone $remote --content $second --machine machine-02
if ($LASTEXITCODE -ne 0) { throw 'Guided connection failed' }
try {
    Run $alias @('autosync', 'enable')
    # Recreate the action used by v0.9.0; enabling again must update this task in place.
    $legacy = New-ScheduledTaskAction -Execute $alias -Argument 'autosync run'
    Set-ScheduledTask -TaskName $task -Action $legacy | Out-Null
    Run $alias @('autosync', 'enable')
    $registration = Get-ScheduledTask -TaskName $task
    $launcher = Join-Path $env:LOCALAPPDATA 'peerctx\autosync-launch.js'
    $expectedArgs = '//B //NoLogo //E:JScript "{0}" "{1}"' -f $launcher, $alias
    if ($registration.Actions.Execute -ne (Join-Path ([Environment]::SystemDirectory) 'wscript.exe') -or $registration.Actions.Arguments -ne $expectedArgs) {
        throw "Unexpected action: $($registration.Actions | Out-String)"
    }
    # Use a console probe with the registered launcher to check window visibility and exit codes.
    $probeDir = New-Item -ItemType Directory -Path (Join-Path $root 'Probe with spaces')
    $probe = Join-Path $probeDir.FullName 'console.exe'
    $cs = Join-Path $probeDir.FullName 'probe.cs'
    @'
using System;
using System.Runtime.InteropServices;
using System.Threading;
class Probe {
    [DllImport("kernel32.dll")] static extern IntPtr GetConsoleWindow();
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr hwnd);
    static int Main(string[] args) {
        if (args.Length != 2 || args[0] != "autosync" || args[1] != "run") return 2;
        for (int i = 0; i < 10; i++) {
            if (IsWindowVisible(GetConsoleWindow())) return 3;
            Thread.Sleep(20);
        }
        return 23;
    }
}
'@ | Set-Content -LiteralPath $cs
    Run (Join-Path $env:WINDIR 'Microsoft.NET\Framework64\v4.0.30319\csc.exe') @('/nologo', '/target:exe', "/out:$probe", $cs)
    $probeRun = Start-Process -FilePath $registration.Actions.Execute -ArgumentList $expectedArgs.Replace($alias, $probe) -Wait -PassThru
    if ($probeRun.ExitCode -ne 23) { throw "Windowless launch probe returned $($probeRun.ExitCode)" }

    Run $alias @('autosync', 'status')
    Add-Content (Join-Path $first 'context/10-about-me.md') 'Check every Windows release.'
    Run git @('-C', $first, 'commit', '-am', 'Verify the Windows release')
    Run git @('-C', $first, 'push', $remote, 'HEAD')
    $sha = Run git @('-C', $first, 'rev-parse', 'HEAD')
    Start-ScheduledTask -TaskName $task
    $good = Wait-ForStatus "Last successful full apply: .*Z  $sha Verify the Windows release"
    if (-not (Select-String -Quiet -SimpleMatch 'Check every Windows release.' -Path (Join-Path $env:USERPROFILE '.codex\AGENTS.md'))) {
        throw 'Generated instructions are missing the published rule.'
    }
    Assert-TaskResult 0
    Move-Item $remote ($remote + '.offline')
    Start-ScheduledTask -TaskName $task
    $failed = Wait-ForStatus 'Latest attempt: .*pull: git pull'
    foreach ($line in ($good -split "`n" | Where-Object { $_ -like 'Last successful*' })) {
        if (-not $failed.Contains($line)) { throw "Lost success: $line" }
    }
    if ($failed -notmatch 'Next: .*peerctx autosync run') { throw "Missing recovery: $failed" }
    Assert-TaskResult 1
    Run $alias @('machine', 'report')
    $report = Get-Content -Raw (Join-Path $second 'machines/machine-02.sync.json') | ConvertFrom-Json
    if ($report.revision -notlike "$sha *") { throw 'Report lost the last successful revision' }
    Run $alias @('machine', 'list')
    'yes' | & $alias rule add 'Use the laptop test suite.' --target machine
    if ($LASTEXITCODE -ne 0) { throw 'Adding a machine rule failed' }
    Run $alias @('sync')
    if (-not (Select-String -Quiet -SimpleMatch 'Use the laptop test suite.' -Path (Join-Path $env:USERPROFILE '.codex\AGENTS.md'))) {
        throw 'Machine rule was not applied'
    }
    Move-Item ($remote + '.offline') $remote
    Run git @('-C', $second, 'config', 'user.name', 'Test')
    Run git @('-C', $second, 'config', 'user.email', 'test@example.com')
    'auto' | & $alias rule add 'PEERCTX-LAPTOP-01' --target global --sensitivity public
    if ($LASTEXITCODE -ne 0) { throw 'Publishing the approved rule failed' }
    Run git @('-C', $first, 'pull', '--ff-only', $remote, 'HEAD')
    if (-not (Select-String -Quiet -SimpleMatch 'PEERCTX-LAPTOP-01' -Path (Join-Path $first 'context/90-rules-public.md'))) {
        throw 'The other checkout did not receive the approved rule'
    }

    $skillSource = New-Item -ItemType Directory -Path (Join-Path $root 'skill source')
    @('---', 'name: windows-check', '---', 'Review the Windows tests.') | Set-Content -Encoding utf8NoBOM -LiteralPath (Join-Path $skillSource.FullName 'SKILL.md')
    'auto' | & $alias skill add $skillSource.FullName --target machine
    if ($LASTEXITCODE -ne 0) { throw 'Publishing the approved skill failed' }
    $listing = (Run $alias @('skill', 'list', '--here')) -join "`n"
    if ($listing -notmatch 'windows-check.*machine:machine-02' -or
        !(Test-Path -LiteralPath (Join-Path $env:USERPROFILE '.agents\skills\windows-check\SKILL.md'))) {
        throw 'Machine skill was not installed or listed'
    }
    $changes = (Run $alias @('changes')) -join "`n"
    if ($changes -notmatch 'added skill windows-check') { throw "Missing skill change: $changes" }
    Run git @('-C', $first, 'pull', '--ff-only', $remote, 'HEAD')
    if (!(Test-Path -LiteralPath (Join-Path $first 'skill-packages/windows-check/files/SKILL.md'))) {
        throw 'Published skill did not reach the other checkout'
    }

    # Start with a clean clone because the reporting example left pending local files.
    $review = Join-Path $root 'review'
    Run git @('clone', $remote, $review)
    Run git @('-C', $review, 'config', 'user.name', 'Test')
    Run git @('-C', $review, 'config', 'user.email', 'test@example.com')
    Run $alias @('init', '--force', '--machine', 'machine-02', '--content', $review)
    Run $alias @('autosync', 'run')
    $historyFile = Join-Path $env:LOCALAPPDATA 'peerctx/sync-history.json'
    $linked = Get-Content -Raw -LiteralPath $historyFile | ConvertFrom-Json
    $rulePath = 'context/90-rules-public.md'
    Add-Content (Join-Path $first $rulePath) 'Revision on the devbox.'
    Run git @('-C', $first, 'commit', '-am', 'Devbox revision')
    Run git @('-C', $first, 'push', $remote, 'HEAD')
    Add-Content (Join-Path $review $rulePath) 'Revision on the laptop.'
    Run git @('-C', $review, 'commit', '-am', 'Laptop revision')
    # A v0.12.0 window marker must not suppress the first native toast.
    $notice = Join-Path $env:LOCALAPPDATA 'peerctx/conflict-notification.json'
    $legacy = @{content=$linked.content; machine=$linked.machine; branch=(Run git @('-C', $review, 'symbolic-ref', 'HEAD'))}
    [IO.File]::WriteAllText($notice, (ConvertTo-Json -InputObject $legacy))
    $localCommit = Run git @('-C', $review, 'rev-parse', 'HEAD')
    Start-ScheduledTask -TaskName $task
    $failure = Wait-ForStatus 'Latest attempt: .*pull: local and upstream commits diverged'
    Assert-TaskResult 1
    if (!$failure.Contains('peerctx resolve')) { throw 'Status is missing the resolver command' }
    $shown = Get-Content -Raw -LiteralPath $notice | ConvertFrom-Json
    if ($shown.channel -ne 'windows-toast' -or $shown.content -cne $linked.content) { throw "No native notification was submitted. $failure" }
    $stamp = (Get-Item -LiteralPath $notice).LastWriteTimeUtc
    Start-ScheduledTask -TaskName $task
    Start-Sleep -Seconds 2
    Assert-TaskResult 1
    if ((Get-Item -LiteralPath $notice).LastWriteTimeUtc -ne $stamp) { throw 'Repeated conflict notification' }

    $drive = Join-Path $PSScriptRoot 'windows-conflict-window.ps1'
    Run powershell.exe @('-NoProfile', '-STA', '-File', $drive, '-Cli', $alias, '-FromNotice')
    if ((Run git @('-C', $review, 'rev-parse', 'HEAD')) -ne $localCommit) { throw 'Closing changed the local branch' }
    Run powershell.exe @('-NoProfile', '-STA', '-File', $drive, '-Cli', $alias, '-Publish')
    if (Test-Path -LiteralPath $notice) { throw 'Successful receiving did not clear the notification' }
    $resolved = Run git @('-C', $review, 'rev-parse', 'HEAD')
    if ($resolved -ne (Run git @('-C', $remote, 'rev-parse', 'HEAD'))) { throw 'Resolution did not reach the shared branch' }
    $instructions = Get-Content -Raw (Join-Path $env:USERPROFILE '.codex/AGENTS.md')
    if (!$instructions.Contains('Revision on the devbox.') -or !$instructions.Contains('Revision on the laptop.')) {
        throw 'Generated context does not match the choice in the conflict window'
    }
} finally {
    Run $alias @('autosync', 'disable')
}
if (Get-ScheduledTask -TaskName $task -ErrorAction SilentlyContinue) { throw 'Task was not removed' }
if (Test-Path -LiteralPath $launcher) { throw 'Managed launcher was not removed' }

if (Test-Path -LiteralPath 'HKCU:\Software\Classes\peerctx-resolve') { throw 'Review protocol was not removed' }
if (Test-Path -LiteralPath (Join-Path ([Environment]::GetFolderPath('Programs')) 'peerctx conflict review.lnk')) {
    throw 'Review shortcut was not removed'
}
if (Test-Path -LiteralPath 'HKCU:\Software\Classes\AppUserModelId\ThomasPeire.peerctx') { throw 'Notification identity was not removed' }
if (Test-Path -LiteralPath (Join-Path $env:LOCALAPPDATA 'peerctx/notification-pear.png')) { throw 'Notification icon was not removed' }

# Manage a second agent through the same WinGet alias without touching Codex.
$codexFile = Join-Path $env:USERPROFILE '.codex\AGENTS.md'
$before = (Get-FileHash -LiteralPath $codexFile).Hash
$addedFile = Join-Path $env:USERPROFILE '.gemini\AGENTS.md'
Run $alias @('agent', 'list')
Run $alias @('agent', 'add', 'antigravity', '--dry-run')
if (Test-Path -LiteralPath $addedFile) { throw 'Preview wrote Antigravity instructions' }
'yes' | & $alias agent add antigravity
if ($LASTEXITCODE -ne 0 -or !(Test-Path -LiteralPath $addedFile)) { throw 'Adding Antigravity failed' }
Run $alias @('agent', 'add', 'antigravity')
'yes' | & $alias agent remove antigravity
if ($LASTEXITCODE -ne 0 -or (Test-Path -LiteralPath $addedFile)) { throw 'Removing Antigravity failed' }
if ((Get-FileHash -LiteralPath $codexFile).Hash -ne $before) { throw 'Agent management changed Codex instructions' }
