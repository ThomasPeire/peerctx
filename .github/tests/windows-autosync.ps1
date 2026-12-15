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
    Run $alias @('autosync', 'enable')
    $registration = Get-ScheduledTask -TaskName $task
    if ($registration.Actions.Execute -ne $alias -or $registration.Actions.Arguments -ne 'autosync run') {
        throw "Unexpected action: $($registration.Actions | Out-String)"
    }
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
    Move-Item $remote ($remote + '.offline')
    Start-ScheduledTask -TaskName $task
    $failed = Wait-ForStatus 'Latest attempt: .*pull: git pull'
    foreach ($line in ($good -split "`n" | Where-Object { $_ -like 'Last successful*' })) {
        if (-not $failed.Contains($line)) { throw "Lost success: $line" }
    }
    if ($failed -notmatch 'Next: .*peerctx autosync run') { throw "Missing recovery: $failed" }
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
} finally {
    Run $alias @('autosync', 'disable')
}
if (Get-ScheduledTask -TaskName $task -ErrorAction SilentlyContinue) { throw 'Task was not removed' }
