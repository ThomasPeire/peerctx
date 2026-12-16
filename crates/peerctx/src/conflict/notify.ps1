# The scheduled task exits immediately. Only this notification owns a message loop.
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName PresentationFramework
$window = New-Object Windows.Window
$window.Title = 'Shared context needs review - peerctx'
$window.WindowStartupLocation = 'CenterScreen'
$window.SizeToContent = 'WidthAndHeight'
$window.ResizeMode = 'CanMinimize'
$window.Topmost = $true
$panel = New-Object Windows.Controls.StackPanel
$panel.Margin = '18'
$window.Content = $panel
$text = New-Object Windows.Controls.TextBlock
$text.Text = 'This device and the shared repository both have new commits.'
[void]$panel.Children.Add($text)
$buttons = New-Object Windows.Controls.StackPanel
$buttons.Orientation = 'Horizontal'
$buttons.HorizontalAlignment = 'Right'
$buttons.Margin = '0,14,0,0'
[void]$panel.Children.Add($buttons)
foreach ($label in @('Later', 'View conflict')) {
    $button = New-Object Windows.Controls.Button
    $button.Content = $label
    $button.Padding = '10,4'
    $button.Margin = '4,0,0,0'
    $button.add_Click({
        param($sender, $eventArgs)
        $script:requested = $sender.Content -eq 'View conflict'
        $window.Close()
    })
    [void]$buttons.Children.Add($button)
}

# Confirm the first render before autosync records the notification as shown.
$window.add_ContentRendered({
    $window.Topmost = $false
    [IO.File]::WriteAllText($env:PEERCTX_RENDERED, 'shown')
})
$timer = New-Object Windows.Threading.DispatcherTimer
$timer.Interval = [TimeSpan]::FromSeconds(2)
$timer.add_Tick({
    if (![IO.File]::Exists($env:PEERCTX_NOTICE) -and ![IO.Directory]::Exists($env:PEERCTX_STARTING)) {
        $window.Close()
    }
})
$timer.Start()
try { [void]$window.ShowDialog() } finally { $timer.Stop() }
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
        [void][Windows.MessageBox]::Show($err.Result, 'peerctx')
    } elseif ($out.Result.Trim()) {
        [void][Windows.MessageBox]::Show('Published and applied the reviewed resolution.', 'peerctx')
    }
    $process.Dispose()
}
