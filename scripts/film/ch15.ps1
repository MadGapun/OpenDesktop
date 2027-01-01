# Chapter 15: Panel settings, Columns.
param([string]$Installer, [string]$OutputDirectory = "artifacts\film")
. "$PSScriptRoot\stage.ps1" -Installer $Installer -OutputDirectory $OutputDirectory
Start-Program @(, (New-Panel "Quotes" 980 180 900 400)); Hide-Main; $panel = Get-Panel "Quotes"
Scene "15_01" { $d = Open-Left $panel "Columns"; Show-Controls "columns" $d; Pause-Step 3000; Tap (Get-Item $d 2) 400 }
Scene "15_02" { $d = Open-Left $panel "Columns"; foreach ($n in "Type", "Size", "Modified") { Point (Find-Child $d $n) 400; Pause-Step 500 }; foreach ($n in "Created", "Dimensions") { Tap (Find-Child $d $n) 450; Pause-Step 600 }; Close-Saved $d; Pause-Step 2500 }
Save-Screen "after-15_02"
Scene "15_03" { $d = Open-Left $panel "Columns"; foreach ($n in "Authors", "Categories", "Tags", "Title") { $f = Find-Child $d $n; Mark $n $f; Point $f 450; Pause-Step 700 }; Pause-Step 2500; Tap (Get-Item $d 2) 400 }
Start-Program @(, (New-Panel "Quotes" 560 220 900 400)); Hide-Main; $panel = Get-Panel "Quotes"; $r = [Guide]::Bounds($panel)
Scene "15_04" {
    Mark "panel" $panel; Right-Tap (New-Rect ($r.Left + 250) ($r.Top + 72) ($r.Left + 260) ($r.Top + 80)) 700; Pause-Step 1500; Save-Screen "columns"
    $d = Find-Window "Detail columns*" | Select-Object -First 1; if (-not $d) { $d = [Guide]::Windows() | Where-Object { $_.Class -eq "#32770" } | Select-Object -First 1 }; if ($d) { Write-Host "Scene controls: $($d.Text)"; Mark "dialog" $d.Handle; Pause-Step 800; Tap (Get-Item $d.Handle 2) 500 } else { Send-Key 0x1B }
    Pause-Step 500; $size = New-Rect ($r.Left + 360) ($r.Top + 72) ($r.Left + 366) ($r.Top + 80); Tap $size 700; Pause-Step 1500; Press; Pause-Step 2500
}
Save-Screen "after-15_04"
Scene "15_05" {
    Mark "panel" $panel; Pull ($r.Left + 250) ($r.Top + 76) ($r.Left + 380) ($r.Top + 76) 1200; Pause-Step 1500
    Pull ($r.Left + 229) ($r.Top + 76) ($r.Left + 380) ($r.Top + 76) 1200; Pause-Step 2500
}
Save-Screen "after-15_05"
$tabs = @(@{ TabName = "Quotes"; FolderPath = "$samples\Quotes"; DefaultFolderPath = "$samples\Quotes"; ViewMode = "details" }, @{ TabName = "Drawings"; FolderPath = "$samples\Drawings"; DefaultFolderPath = "$samples\Drawings"; ViewMode = "icons" })
Start-Program @((New-Panel "Workshop" 560 220 760 400 @{ Tabs = @($tabs) })); Hide-Main
$panel = ([Guide]::Windows() | Where-Object { $_.Class -eq "DesktopPlus.Rust.Window" } | Select-Object -First 1).Handle
Scene "15_06" { Mark "panel" $panel; $r = [Guide]::Bounds($panel); $c = [int](($r.Left + $r.Right) / 2); foreach ($x in 70, -60, 70) { Glide ($c + $x) ($r.Top + 24) 600; Pause-Step 200; Press; Pause-Step 1500 }; Pause-Step 1500 }
Save-Screen "after-15_06"
