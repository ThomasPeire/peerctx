# Drive the shipped CLI and its WPF window on the disposable Windows runner.
param([string]$Cli, [switch]$Publish, [switch]$FromNotice)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
$ui = [System.Windows.Automation.AutomationElement]
function Named($parent, $scope, $name) {
    $condition = [Windows.Automation.PropertyCondition]::new($ui::NameProperty, $name)
    $parent.FindFirst($scope, $condition)
}
$start = New-Object Diagnostics.ProcessStartInfo
$start.FileName = $Cli
$start.Arguments = 'resolve'
$start.UseShellExecute = $false
$start.CreateNoWindow = $true
$start.RedirectStandardError = $true
$process = $null
if ($FromNotice) {
    $notice = Named $ui::RootElement Children 'Shared context needs review - peerctx'
    if (!$notice -or $notice.Current.IsOffscreen) { throw 'Scheduled conflict notice is not visible.' }
    (Named $notice Descendants 'View conflict').GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke()
} else {
    $process = [Diagnostics.Process]::Start($start)
    $errors = $process.StandardError.ReadToEndAsync()
}
try {
    $deadline = (Get-Date).AddSeconds(45)
    do {
        if ($process -and $process.HasExited) { throw "Resolver exited early: $($errors.Result)" }
        $window = Named $ui::RootElement Children 'Review shared context - peerctx'
        if ($window) { break }
        Start-Sleep -Milliseconds 250
    } while ((Get-Date) -lt $deadline)
    if (!$window) { throw 'Conflict window did not appear.' }
    $button = 'Close'
    if ($Publish) {
        $condition = [Windows.Automation.PropertyCondition]::new($ui::ControlTypeProperty, [Windows.Automation.ControlType]::ComboBox)
        $choice = $window.FindFirst('Descendants', $condition)
        $choice.GetCurrentPattern([Windows.Automation.ExpandCollapsePattern]::Pattern).Expand()
        $lines = Named $choice Descendants 'Select lines'
        $lines.GetCurrentPattern([Windows.Automation.SelectionItemPattern]::Pattern).Select()
        $boxes = [Windows.Automation.PropertyCondition]::new($ui::ControlTypeProperty, [Windows.Automation.ControlType]::CheckBox)
        $rows = $window.FindAll('Descendants', $boxes)
        $shared = @($rows | Where-Object { $_.Current.Name -match 'Revision on the devbox' })
        if ($shared.Count -ne 1) { throw 'Missing numbered upstream line' }
        $shared[0].GetCurrentPattern([Windows.Automation.TogglePattern]::Pattern).Toggle()
        $button = 'Save and publish'
    }
    (Named $window Descendants $button).GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke()
    if ($FromNotice) {
        $deadline = (Get-Date).AddSeconds(30)
        while ((Get-Date) -lt $deadline) {
            if (!(Named $ui::RootElement Children 'Review shared context - peerctx')) { return }
            Start-Sleep -Milliseconds 250
        }
        throw 'Resolver stayed open after Close.'
    }
    if (!$process.WaitForExit(30000)) { throw 'Resolver stayed open.' }
    if ($process.ExitCode -ne 0) { throw "Resolver failed: $($errors.Result)" }
} finally {
    if ($process) {
        if (!$process.HasExited) { taskkill.exe /PID $process.Id /T /F | Out-Null }
        $process.Dispose()
    }
}
