$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName PresentationFramework
$data = [IO.File]::ReadAllText($env:PEERCTX_REVIEW) | ConvertFrom-Json
$window = New-Object Windows.Window
$window.Title = 'Review shared context - peerctx'
$window.Width = [Math]::Min(1100, [Windows.SystemParameters]::WorkArea.Width)
$window.Height = [Math]::Min(760, [Windows.SystemParameters]::WorkArea.Height)
$window.WindowStartupLocation = 'CenterScreen'
$layout = New-Object Windows.Controls.DockPanel
$layout.Margin = '12'
$window.Content = $layout

function Dock($panel, $child, $side) {
    [Windows.Controls.DockPanel]::SetDock($child, $side)
    [void]$panel.Children.Add($child)
}
function Label($text) {
    $label = New-Object Windows.Controls.TextBlock
    $label.Text = $text
    $label.Margin = '3'
    $label
}
function TextBox($text, $readOnly) {
    $box = New-Object Windows.Controls.TextBox
    $box.Text = [string]$text
    $box.IsReadOnly = $readOnly
    $box.AcceptsReturn = $true
    $box.AcceptsTab = $true
    $box.FontFamily = 'Consolas'
    $box.HorizontalScrollBarVisibility = 'Auto'
    $box.VerticalScrollBarVisibility = 'Auto'
    $box.Margin = '3'
    $box
}
function Button($title) {
    $button = New-Object Windows.Controls.Button
    $button.Content = $title
    $button.Margin = '3'
    $button.Padding = '10,5'
    $button
}

Dock $layout (Label ("Publishing to " + $data.target)) 'Top'
$actions = New-Object Windows.Controls.StackPanel
$actions.Orientation = 'Horizontal'
$actions.HorizontalAlignment = 'Right'
Dock $layout $actions 'Bottom'
$cancel = Button 'Close'
$save = Button 'Save and publish'
[void]$actions.Children.Add($cancel)
[void]$actions.Children.Add($save)
$cancel.add_Click({ $window.Close() })
$tabs = New-Object Windows.Controls.TabControl
[void]$layout.Children.Add($tabs)
$overview = New-Object Windows.Controls.TabItem
$overview.Header = 'Changes to publish'
$overview.Content = TextBox ("Outgoing local commits:`r`n" + $data.outgoing + "`r`n`r`nChanges relative to upstream (before conflict choices):`r`n" + $data.diff) $true
[void]$tabs.Items.Add($overview)
$entries = @()
foreach ($file in $data.files) {
    $tab = New-Object Windows.Controls.TabItem
    $tab.Header = $file.path
    $panel = New-Object Windows.Controls.DockPanel
    $tab.Content = $panel
    $versions = New-Object Windows.Controls.Primitives.UniformGrid
    $versions.Rows = 1
    $versions.Height = $window.Height * 0.32
    foreach ($side in @('base','local','remote')) {
        $column = New-Object Windows.Controls.DockPanel
        $heading = @{base='Common base';local='This device';remote='Upstream'}[$side]
        if ($null -eq $file.$side) { $heading += ' (file absent)' }
        Dock $column (Label $heading) 'Top'
        [void]$column.Children.Add((TextBox $file.$side $true))
        [void]$versions.Children.Add($column)
    }
    Dock $panel $versions 'Top'
    $choice = New-Object Windows.Controls.ComboBox
    $choice.Margin = '3,8'
    foreach ($option in @('Choose a resolution','Keep this device','Keep upstream','Edit result')) {
        [void]$choice.Items.Add($option)
    }
    Dock $panel $choice 'Top'
    Dock $panel (Label 'Result to save') 'Top'
    $result = TextBox '' $true
    [void]$panel.Children.Add($result)
    $entry = @{ file=$file; choice=$choice; result=$result }
    $choice.Tag = $entry
    $choice.add_SelectionChanged({
        param($sender, $eventArgs)
        $item = $sender.Tag
        $item.result.IsReadOnly = $sender.SelectedIndex -ne 3
        switch ($sender.SelectedIndex) {
            0 { $item.result.Text = '' }
            1 { $item.result.Text = $item.file.local }
            2 { $item.result.Text = $item.file.remote }
            3 { if ($eventArgs.RemovedItems -contains 'Choose a resolution') { $item.result.Text = $item.file.local } }
            4 { $item.result.Text = $item.file.combined }
        }
    })
    $choice.SelectedIndex = 0
    if ($null -ne $file.combined) {
        [void]$choice.Items.Add('Combine appended rules')
        $choice.SelectedIndex = 4
    }
    $entries += $entry
    [void]$tabs.Items.Add($tab)
}
if ($entries.Count) { $tabs.SelectedIndex = 1 }
$save.add_Click({
    $results = @()
    foreach ($entry in $entries) {
        $value = switch ($entry.choice.SelectedIndex) {
            1 { $entry.file.local }
            2 { $entry.file.remote }
            3 {
                $text = $entry.result.Text.Replace("`r`n", "`n")
                if ($entry.file.local.Contains("`r`n")) { $text = $text.Replace("`n", "`r`n") }
                $text
            }
            4 { $entry.file.combined }
            default {
                [void][Windows.MessageBox]::Show($window, "Choose a resolution for $($entry.file.path).", 'peerctx')
                return
            }
        }
        if ($entry.choice.SelectedIndex -lt 1) { return }
        $results += [string]$value
    }
    $json = ConvertTo-Json -InputObject $results -Compress
    [IO.File]::WriteAllText($env:PEERCTX_APPROVED, $json)
    $window.Close()
})
[void]$window.ShowDialog()
