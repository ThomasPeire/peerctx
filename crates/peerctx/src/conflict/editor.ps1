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

function Show-Spans($box, $spans, $color) {
    $box.Document.Blocks.Clear()
    $paragraph = New-Object Windows.Documents.Paragraph
    $paragraph.Margin = '0'
    foreach ($span in $spans) {
        $run = New-Object Windows.Documents.Run
        $run.Text = $span.text
        if ($span.highlight) { $run.Background = $color }
        [void]$paragraph.Inlines.Add($run)
    }
    [void]$box.Document.Blocks.Add($paragraph)
}

function Refresh-Region($view) {
    $view.loading = $true
    $region = $view.blocks[$view.at]
    Show-Spans $view.left $region.left '#F5C4BE'
    Show-Spans $view.right $region.right '#B6E9C9'
    $view.base.Text = [string]$region.base
    $text = $view.values[$view.at]
    if ($null -eq $text) { $text = $region.base }
    $view.middle.Text = [string]$text
    $view.previous.IsEnabled = $view.at -gt 0
    $view.next.IsEnabled = $view.at -lt ($view.blocks.Count - 1)
    $view.loading = $false
    Update-Progress $view
}

function Update-Progress($view) {
    $remaining = @($view.blocks | Where-Object { !$_.reviewed }).Count
    $state = if ($view.blocks[$view.at].reviewed) { 'Reviewed' } else { 'Needs review' }
    $view.progress.Text = "Change $($view.at + 1) of $($view.blocks.Count)    |    $state    |    $remaining remaining"
}

function Merge-View($file) {
    $panel = New-Object Windows.Controls.DockPanel
    $bar = New-Object Windows.Controls.WrapPanel
    Dock $panel $bar 'Top'
    $view = @{panel=$panel; blocks=@($file.regions); at=0; values=@{}; loading=$false}
    foreach ($b in $view.blocks) { $b | Add-Member -NotePropertyName reviewed -NotePropertyValue ($null -ne $b.result) }
    $view.blocks = @($view.blocks | Where-Object { $_.changed })
    for ($i=0; $i -lt $view.blocks.Count; $i++) { $view.values[$i] = $view.blocks[$i].result }
    $view.previous = Button 'Previous change'
    $view.next = Button 'Next change'
    $both = Button 'Use both'
    $both.Tag = $view
    $both.add_Click({
        param($sender,$eventArgs)
        $v = $sender.Tag
        $b = $v.blocks[$v.at]
        $separator = ''
        if ($b.local -and $b.upstream -and !$b.local.EndsWith("`n")) {
            $separator = if (($b.local + $b.base).Contains("`r`n")) { "`r`n" } else { "`n" }
        }
        $v.values[$v.at] = $b.local + $separator + $b.upstream
        $b.reviewed = $true
        Refresh-Region $v
    })
    $view.progress = Label ''
    foreach ($item in @($view.previous,$view.next,$both,$view.progress)) {
        $item.Tag = $view
        [void]$bar.Children.Add($item)
    }
    $view.previous.add_Click({ param($s,$e) $s.Tag.at--; Refresh-Region $s.Tag })
    $view.next.add_Click({ param($s,$e) $s.Tag.at++; Refresh-Region $s.Tag })
    $original = New-Object Windows.Controls.Expander
    $original.Header = 'Common ancestor of this change'
    $view.base = TextBox '' $true
    $view.base.MaxHeight = 120
    $original.Content = $view.base
    Dock $panel $original 'Bottom'
    $grid = New-Object Windows.Controls.Primitives.UniformGrid
    $grid.Rows = 1
    [void]$panel.Children.Add($grid)
    foreach ($part in @('left','middle','right')) {
        $col = New-Object Windows.Controls.DockPanel
        $heading = @{left='This device';middle='Merge result';right='Upstream'}[$part]
        Dock $col (Label $heading) 'Top'
        $title = @{left='Use device';middle='Accept result';right='Use upstream'}[$part]
        $button = Button $title
        $button.Tag = $view
        Dock $col $button 'Top'
        $button.add_Click({
            param($sender,$eventArgs)
            $v = $sender.Tag
            $b = $v.blocks[$v.at]
            switch ($sender.Content) {
                'Use device' { $v.values[$v.at] = $b.local }
                'Use upstream' { $v.values[$v.at] = $b.upstream }
                'Accept result' { if ($null -eq $v.values[$v.at]) { $v.values[$v.at] = [string]$b.base } }
            }
            $b.reviewed = $true
            Refresh-Region $v
        })
        if ($part -eq 'middle') {
            $box = TextBox '' $false
        } else {
            $box = New-Object Windows.Controls.RichTextBox
            $box.IsReadOnly = $true
            $box.FontFamily = 'Consolas'
            $box.Margin = '3'
            $box.VerticalScrollBarVisibility = 'Auto'
        }
        $box.Background = 'White'
        $box.Foreground = '#162020'
        $view[$part] = $box
        [void]$col.Children.Add($box)
        [void]$grid.Children.Add($col)
    }
    [Windows.Automation.AutomationProperties]::SetName($view.middle, 'Merge result text')
    $view.middle.Tag = $view
    $view.middle.add_TextChanged({
        param($sender,$eventArgs)
        $v = $sender.Tag
        if ($v.loading) { return }
        $b = $v.blocks[$v.at]
        $text = $sender.Text.Replace("`r`n", "`n")
        if (($b.local + $b.base).Contains("`r`n")) { $text = $text.Replace("`n", "`r`n") }
        $v.values[$v.at] = $text
        $b.reviewed = $false
        Update-Progress $v
    })
    for ($i=0; $i -lt $view.blocks.Count; $i++) {
        if (!$view.blocks[$i].reviewed) { $view.at = $i; break }
    }
    Refresh-Region $view
    $view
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
    $classic = New-Object Windows.Controls.DockPanel
    Dock $classic $comparison 'Top'

    $choice = New-Object Windows.Controls.ComboBox
    $choice.Margin = '3,8'
    foreach ($option in @('Choose a resolution','Keep this device','Keep upstream','Edit result')) {
        [void]$choice.Items.Add($option)
    }
    Dock $panel $choice 'Top'
    Dock $classic (Label 'Result to save') 'Top'
    $result = TextBox '' $true
    [void]$classic.Children.Add($result)
    $stack = New-Object Windows.Controls.Grid
    [void]$panel.Children.Add($stack)
    [void]$stack.Children.Add($classic)
    $merge = Merge-View $file
    [void]$stack.Children.Add($merge.panel)
    $entry = @{ file=$file; choice=$choice; result=$result; merge=$merge; classic=$classic }
    $entry.versions = $versions
    $entry.lineView = $lineView
    $entry.linePanel = $linePanel
    $entry.rows = New-Object Collections.ArrayList
    $linePanel.Tag = $entry
    $choice.Tag = $entry
    $choice.add_SelectionChanged({
        param($sender, $eventArgs)
        $item = $sender.Tag
        $three = $sender.SelectedItem -eq 'Three-way merge'
        $item.merge.panel.Visibility = if ($three) { 'Visible' } else { 'Collapsed' }
        $item.classic.Visibility = if ($three) { 'Collapsed' } else { 'Visible' }
        if ($three) { return }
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
    [void]$choice.Items.Add('Three-way merge')
    if ($null -eq $file.combined) { $choice.SelectedItem = 'Three-way merge' }
    $entries += $entry
    [void]$tabs.Items.Add($tab)
}
if ($entries.Count) { $tabs.SelectedIndex = 1 }
$save.add_Click({
    $results = @()
    foreach ($entry in $entries) {
        if ($entry.choice.SelectedItem -eq 'Three-way merge') {
            $view = $entry.merge
            $text = New-Object Text.StringBuilder
            $i = 0
            foreach ($b in $entry.file.regions) {
                if (!$b.changed) {
                    [void]$text.Append($b.result)
                    continue
                }
                if (!$b.reviewed) {
                    $tabs.SelectedIndex = 1 + [Array]::IndexOf($entries, $entry)
                    $view.at = $i
                    Refresh-Region $view
                    [void][Windows.MessageBox]::Show($window, 'Review this change before publishing.', 'peerctx')
                    return
                }
                [void]$text.Append([string]$view.values[$i])
                $i++
            }
            $results += $text.ToString()
            continue
        }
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
