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

function Update-LineResult($entry) {
    $text = New-Object Text.StringBuilder
    $eol = if ($entry.file.local.Contains("`r`n")) { "`r`n" } else { "`n" }
    $separated = $true
    foreach ($row in $entry.rows) {
        if ($row.IsChecked -eq $false) { continue }
        if (!$separated) { [void]$text.Append($eol) }
        [void]$text.Append([string]$row.Tag)
        $separated = $row.Tag.EndsWith("`n")
    }
    $entry.lineResult = $text.ToString()
    $entry.result.Text = $entry.lineResult
}

function Show-Lines($entry) {
    if (!$entry.rows.Count) {
        foreach ($line in $entry.file.lines) {
            $shared = $null -ne $line.local -and $null -ne $line.upstream
            $shown = $line.text.TrimEnd([char[]]"`r`n")
            if (!$line.text.EndsWith("`n")) { $shown += '  [no final newline]' }
            $caption = '{0,6}  {1,8}  {2}' -f $line.local, $line.upstream, $shown
            if ($shared) {
                $row = New-Object Windows.Controls.Label
                $row.Content = $caption
                $row.Padding = '18,0,0,0'
            } else {
                $row = New-Object Windows.Controls.CheckBox
                $row.Content = $caption
                $row.IsChecked = $null -ne $line.local
                if ($row.IsChecked) {
                    $row.Background = '#FBE8E6'
                    $row.Foreground = '#562521'
                } else {
                    $row.Background = '#DEF3E7'
                    $row.Foreground = '#17432C'
                }
                $changed = { param($sender, $eventArgs)
                    Update-LineResult $sender.Parent.Tag
                }
                $row.add_Checked($changed)
                $row.add_Unchecked($changed)
            }
            $row.FontFamily = 'Consolas'
            $row.Tag = $line.text
            [void]$entry.rows.Add($row)
            [void]$entry.linePanel.Children.Add($row)
        }
    }
    Update-LineResult $entry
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
    $comparison = New-Object Windows.Controls.Grid
    $comparison.Height = $versions.Height
    [void]$comparison.Children.Add($versions)
    $lineView = New-Object Windows.Controls.DockPanel
    $lineView.Visibility = 'Collapsed'
    Dock $lineView (Label 'Include changed lines     Device #     Upstream #') 'Top'
    $scroll = New-Object Windows.Controls.ScrollViewer
    $scroll.HorizontalScrollBarVisibility = 'Auto'
    $scroll.VerticalScrollBarVisibility = 'Auto'
    $linePanel = New-Object Windows.Controls.StackPanel
    $scroll.Content = $linePanel
    [void]$lineView.Children.Add($scroll)
    [void]$comparison.Children.Add($lineView)
    Dock $panel $comparison 'Top'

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
    $entry.versions = $versions
    $entry.lineView = $lineView
    $entry.linePanel = $linePanel
    $entry.rows = New-Object Collections.ArrayList
    $linePanel.Tag = $entry
    $choice.Tag = $entry
    $choice.add_SelectionChanged({
        param($sender, $eventArgs)
        $item = $sender.Tag
        $item.result.IsReadOnly = $sender.SelectedIndex -ne 3
        $byLine = $sender.SelectedItem -eq 'Select lines'
        $item.lineView.Visibility = if ($byLine) { 'Visible' } else { 'Collapsed' }
        $item.versions.Visibility = if ($byLine) { 'Collapsed' } else { 'Visible' }
        if ($byLine) { Show-Lines $item; return }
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
    [void]$choice.Items.Add('Select lines')
    $entries += $entry
    [void]$tabs.Items.Add($tab)
}
if ($entries.Count) { $tabs.SelectedIndex = 1 }
$save.add_Click({
    $results = @()
    foreach ($entry in $entries) {
        if ($entry.choice.SelectedItem -eq 'Select lines') {
            $results += [string]$entry.lineResult
            continue
        }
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
