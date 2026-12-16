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
    $manager = [Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType=WindowsRuntime]
    $deadline = (Get-Date).AddSeconds(15)
    do {
        $toast = $manager::History.GetHistory('ThomasPeire.peerctx') | Where-Object { $_.Tag -eq 'context' -and $_.Group -eq 'sync' }
        if ($toast) { break }
        Start-Sleep -Milliseconds 250
    } while ((Get-Date) -lt $deadline)
    if (!$toast) { throw 'Conflict notification missing from Windows notification history.' }
    $xml = [xml]($toast.Content.GetXml())
    if ($xml.SelectSingleNode('/toast/visual/binding/text[1]').InnerText -cne 'Peerctx') {
        throw 'Expected Peerctx as the notification title.'
    }
    $sender = Get-ItemPropertyValue 'HKCU:\Software\Classes\AppUserModelId\ThomasPeire.peerctx' -Name DisplayName
    if ($sender -cne 'Peerctx') { throw 'Expected Peerctx as the registered notification sender.' }
    $logo = $xml.SelectSingleNode('/toast/visual/binding/image[@placement="appLogoOverride"]')
    $uri = [Uri]$logo.src
    $registeredIcon = Get-ItemPropertyValue 'HKCU:\Software\Classes\AppUserModelId\ThomasPeire.peerctx' -Name IconUri
    if (!$uri.IsFile -or $uri.LocalPath -ne $registeredIcon) { throw 'Expected a local peerctx notification icon.' }
    $asset = Join-Path $PSScriptRoot '../../crates/peerctx/src/conflict/notification-pear.png'
    if ((Get-FileHash -LiteralPath $uri.LocalPath).Hash -ne (Get-FileHash -LiteralPath $asset).Hash) {
        throw 'Notification does not use the bundled pear icon.'
    }
    $action = $xml.toast.actions.action
    if ($action.content -ne 'View conflict' -or $action.activationType -ne 'protocol' -or $action.arguments -ne 'peerctx-resolve:review') {
        throw 'Notification is missing its review action.'
    }
    Start-Process ([string]$action.arguments)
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
        (Named $window Descendants 'Use device').GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke()
        $edit = Named $window Descendants 'Merge result text'
        $pattern = $edit.GetCurrentPattern([Windows.Automation.ValuePattern]::Pattern)
        $pattern.SetValue($pattern.Current.Value.TrimEnd() + "`r`nRevision on the devbox.`r`n")
        (Named $window Descendants 'Accept result').GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke()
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
