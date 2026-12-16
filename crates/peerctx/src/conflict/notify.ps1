# The scheduled task exits immediately. Only this notification owns a message loop.
$ErrorActionPreference = 'Stop'
try {
    Add-Type -AssemblyName System.Windows.Forms, System.Drawing
    $icon = New-Object Windows.Forms.NotifyIcon
    $icon.Icon = [Drawing.SystemIcons]::Information
    $icon.Text = 'peerctx - shared context needs review'
    $icon.Visible = $true
    $context = New-Object Windows.Forms.ApplicationContext
    $open = {
        $script:requested = $true
        $context.ExitThread()
    }
    $icon.add_BalloonTipClicked($open)
    $icon.add_MouseClick({ param($sender, $eventArgs)
        if ($eventArgs.Button -eq [Windows.Forms.MouseButtons]::Left) { & $open }
    })
    $menu = New-Object Windows.Forms.ContextMenuStrip
    [void]$menu.Items.Add('View conflict', $null, $open)
    $icon.ContextMenuStrip = $menu
    $icon.ShowBalloonTip(15000, 'peerctx needs your review', 'Local and shared commits have diverged. Click to view the conflict.', [Windows.Forms.ToolTipIcon]::Info)
    $until = [DateTime]::UtcNow.AddMinutes(2)
    $timer = New-Object Windows.Forms.Timer
    $timer.Interval = 1000
    $timer.add_Tick({
        if ([DateTime]::UtcNow -ge $until -or ![IO.File]::Exists($env:PEERCTX_NOTICE)) { $context.ExitThread() }
    })
    $timer.Start()
    [Windows.Forms.Application]::Run($context)
} catch {
    # Give the next run another opportunity if the desktop was unavailable.
    [IO.File]::Delete($env:PEERCTX_NOTICE)
    throw
} finally {
    if ($timer) { $timer.Dispose() }
    if ($icon) { $icon.Dispose() }
    if ($menu) { $menu.Dispose() }
}
if ($script:requested) {
    $start = New-Object Diagnostics.ProcessStartInfo
    $start.FileName = $env:PEERCTX_RESOLVER_EXE
    $start.Arguments = 'resolve'
    $start.UseShellExecute = $false
    $start.CreateNoWindow = $true
    $start.RedirectStandardOutput = $true
    $start.RedirectStandardError = $true
    $process = [Diagnostics.Process]::Start($start)
    $out = $process.StandardOutput.ReadToEndAsync()
    $err = $process.StandardError.ReadToEndAsync()
    $process.WaitForExit()
    if ($process.ExitCode -ne 0) {
        [void][Windows.Forms.MessageBox]::Show($err.Result, 'peerctx')
    } elseif ($out.Result.Trim()) {
        [void][Windows.Forms.MessageBox]::Show('Published and applied the reviewed resolution.', 'peerctx')
    }
    $process.Dispose()
}
