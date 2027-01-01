# Chapter 10: Tabs.
param([string]$Installer, [string]$OutputDirectory = "artifacts\film")
. "$PSScriptRoot\stage.ps1" -Installer $Installer -OutputDirectory $OutputDirectory
Start-Program @(, (New-Panel "Quotes" 640 200 680 400)); Hide-Main
$panel = Get-Panel "Quotes"
Scene "10_01" {
    Mark "panel" $panel; Right-Tap (Free-Spot $panel) 700; $menu = Show-Menu "panel"; Pause-Step 600; Tap ([Guide]::MenuItem($menu, 216)) 600; Pause-Step 1200
    Write-Host "Scene windows: $(([Guide]::Windows() | Where-Object Text | ForEach-Object { "$($_.Class)=$($_.Text)" }) -join '; ')"
    $dialog = [Guide]::Windows() | Where-Object Class -eq "#32770" | Select-Object -First 1
    if ($dialog) { Show-Controls "10_01" $dialog.Handle; $edit = [Guide]::Children($dialog.Handle) | Where-Object { $_.Class -eq "Edit" } | Select-Object -Last 1; Write-Field $edit.Handle "$samples\Orders" 30; Tap (Find-Child $dialog.Handle "Select Folder") 400 }
    Pause-Step 3000
}
Save-Screen "after-10_01"
$tabs = "Quotes", "Orders", "Invoices" | ForEach-Object { @{ TabName = $_; FolderPath = "$samples\$_"; DefaultFolderPath = "$samples\$_"; ViewMode = "details" } }
Start-Program @((New-Panel "Workshop" 560 200 760 400 @{ Tabs = @($tabs) })); Hide-Main
$panel = ([Guide]::Windows() | Where-Object { $_.Class -eq "DesktopPlus.Rust.Window" } | Select-Object -First 1).Handle
$bar = [Guide]::Bounds((Get-Item $panel 101)); Write-Host "Scene controls bar: $($bar.Left) $($bar.Top) $($bar.Right) $($bar.Bottom)"; Show-Controls "10" $panel
Save-Screen "tabs"
function Tab([int]$Index) { $r = [Guide]::Bounds($panel); $c = ($r.Left + $r.Right) / 2; $x = [int]($c + ($Index - 1) * 130); New-Rect ($x - 4) ($r.Top + 20) ($x + 4) ($r.Top + 28) }
Scene "10_02" { Mark "panel" $panel; foreach ($i in 0, 1, 2, 0) { Tap (Tab $i) 500; Write-Event "tab" $i; Pause-Step 1100 }; Pause-Step 2000 }
Scene "10_03" {
    Mark "panel" $panel; Tap (Tab 1) 600; Pause-Step 500; Right-Tap (Tab 1) 200; $menu = Show-Menu "tab"; Pause-Step 900; Tap ([Guide]::MenuItem($menu, 223)) 600; Pause-Step 1800
    Right-Tap (Tab 0) 600; Pick 221 600
    $dialog = Get-Dialog "Rename tab"; $edit = [Guide]::Children($dialog) | Where-Object Class -eq "Edit" | Select-Object -First 1; Write-Field $edit.Handle "Orders 2027" 60; Tap (Get-Item $dialog 1) 400; Pause-Step 2500
}
Save-Screen "after-10_03"
Scene "10_04" {
    Mark "panel" $panel; Tap (Tab 2) 600; Pause-Step 600; Right-Tap (Tab 2) 200; Pick 222 600; Pause-Step 1800
    $new = [Guide]::Windows() | Where-Object { $_.Class -eq "DesktopPlus.Rust.Window" -and $_.Handle -ne $panel } | Select-Object -First 1
    [void][Guide]::SetWindowPos($new.Handle, [IntPtr]::Zero, 1180, 620, 560, 380, 0x14); Mark "new" $new.Handle; Write-Event "moved"; Pause-Step 1200
    Right-Tap (Free-Spot $new.Handle) 700; $menu = Show-Menu "merge"; Pause-Step 600; Tap ([Guide]::MenuItem($menu, 234)) 600; Pause-Step 1500
    Write-Host "Scene windows: $(([Guide]::Windows() | ForEach-Object { "$($_.Class)=$($_.Text)" }) -join '; ')"; Save-Screen "merge"
    $menu = Get-Menu; Tap $menu 500; Write-Event "merged"
    Pause-Step 2500
}
Save-Screen "after-10_04"
Scene "10_05" {
    [void][Guide]::PostMessage($panel, 0x111, [IntPtr]250, [IntPtr]::Zero); $dialog = Get-Dialog "Manage tabs"; Mark "dialog" $dialog; Show-Controls "10_05" $dialog; Save-Screen "manage"
    Pause-Step 2500; Tap (Get-Item $dialog 2) 500; Pause-Step 800
    Right-Tap (Tab 0) 600; Pick 220 600; Pause-Step 2500
}
Save-Screen "after-10_05"
