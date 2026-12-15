$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [System.Text.UTF8Encoding]::new($false)
$identity = [Security.Principal.WindowsIdentity]::GetCurrent()
$name = 'peerctx-autosync-' + $identity.User.Value
$marker = 'Managed by peerctx autosync enable'
$operation = $env:PEERCTX_TASK_OPERATION
$tasks = @(Get-ScheduledTask)
$own = $tasks | Where-Object { $_.TaskPath -eq '\' -and $_.TaskName -eq $name -and $_.Description -eq $marker }
$external = $tasks | Where-Object {
    ($_ -ne $own) -and (
        $_.TaskName -like '*peerctx*' -or
        ($_.Actions.Execute -join ' ') -like '*peerctx*' -or
        ($_.Actions.Arguments -join ' ') -like '*peerctx*'
    )
}
if ($external) {
    $labels = ($external | ForEach-Object { $_.TaskPath + $_.TaskName }) -join ', '
    Write-Output "Externally managed: $labels. Ask its owner to run 'peerctx autosync run'."
    if ($operation -eq 'enable') { throw "Another peerctx schedule already exists: $labels" }
}
switch ($operation) {
    'status' {
        if ($own) {
            $info = Get-ScheduledTaskInfo -InputObject $own
            Write-Output "Managed task: $($own.State), next: $($info.NextRunTime), last result: $($info.LastTaskResult)"
        } else { Write-Output 'Managed task: absent' }
    }
    'enable' {
        $action = New-ScheduledTaskAction -Execute $env:PEERCTX_TASK_EXECUTABLE -Argument 'autosync run'
        $trigger = New-ScheduledTaskTrigger -Once -At (Get-Date).AddMinutes(1) -RepetitionInterval (New-TimeSpan -Minutes 15)
        $principal = New-ScheduledTaskPrincipal -UserId $identity.Name -LogonType Interactive -RunLevel Limited
        $settings = New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -StartWhenAvailable -MultipleInstances IgnoreNew
        $params = @{ TaskName = $name; Description = $marker; Action = $action; Trigger = $trigger; Principal = $principal; Settings = $settings }
        if ($own) { $params.Force = $true }
        Register-ScheduledTask @params | Out-Null
        Write-Output 'Enabled managed user task (every 15 minutes while signed in).'
    }
    'disable' {
        if ($own) { Unregister-ScheduledTask -InputObject $own -Confirm:$false }
        Write-Output 'Managed task: absent'
    }
}
