# Chapter 13: Panel settings, Header.
param([string]$Installer, [string]$OutputDirectory = "artifacts\film")
. "$PSScriptRoot\stage.ps1" -Installer $Installer -OutputDirectory $OutputDirectory
$tabs = "Quotes", "Orders", "Invoices" | ForEach-Object { @{ TabName = $_; FolderPath = "$samples\$_"; DefaultFolderPath = "$samples\$_"; ViewMode = "details" } }
Start-Program @((New-Panel "Workshop" 1000 200 800 400 @{ Tabs = @($tabs) })); Hide-Main
$panel = ([Guide]::Windows() | Where-Object { $_.Class -eq "DesktopPlus.Rust.Window" } | Select-Object -First 1).Handle
Scene "13_01" { $d = Open-Left $panel "Header"; Show-Controls "header" $d; $f = Get-Field $d "Panel bar style"; Mark "field" $f; Tap $f 600; Pause-Step 2500; Send-Key 0x1B; Pause-Step 1500; Tap (Get-Item $d 2) 400 }
Scene "13_02" { Try-Each $panel "Header" "Panel bar style" @(1, 1, 1, 1, 1) { Pause-Step 900 } }
Scene "13_03" { Try-Each $panel "Header" "Panel bar style" @(, -5); Pause-Step 2000 }
Scene "13_04" { Try-Each $panel "Header" "Title and tab alignment" @(1, 1, 1) { Pause-Step 500 }; Pause-Step 1200 }
Scene "13_05" { Try-Each $panel "Header" "Search in the header" @(1, 1, -1) { Pause-Step 500 }; Pause-Step 1200 }
Scene "13_06" {
    $d = Open-Left $panel "Header"; $f = Find-Child $d "Search only when expanded"; Mark "field" $f; Tap $f 500; Pause-Step 400; Close-Saved $d
    Tap (Get-Part $panel "fold") 700; Pause-Step 1500; Press; Pause-Step 1500
    $d = Open-Left $panel "Header"; Tap (Find-Child $d "Search only when expanded") 500; Pause-Step 400; Close-Saved $d
    Tap (Get-Part $panel "fold") 700; Pause-Step 1500; Press; Pause-Step 2000
}
Save-Screen "after-13_06"
Scene "13_07" { Try-Each $panel "Header" "Settings button" @(-2, 1, 1) { Pause-Step 600 }; Pause-Step 1200 }
Try-Each $panel "Header" "Settings button" @(, -2)
[void][Guide]::SetWindowPos($panel, [IntPtr]::Zero, 700, 240, 360, 360, 0x14); Pause-Step 800
Scene "13_08" { Mark "panel" $panel; $r = [Guide]::Bounds($panel); Pull ($r.Right - 8) ($r.Bottom - 8) ($r.Right + 420) ($r.Bottom + 20) 2200; Pause-Step 2500; Mark "wide" $panel }
Save-Screen "after-13_08"
[void][Guide]::SetWindowPos($panel, [IntPtr]::Zero, 1000, 200, 800, 400, 0x14); Pause-Step 600
Scene "13_09" { foreach ($i in 1..2) { $d = Open-Left $panel "Header"; $f = Find-Child $d "Show close button"; Mark "field" $f; Tap $f 500; Pause-Step 400; Close-Saved $d; Pause-Step 900 }; Pause-Step 1200 }
Scene "13_10" { foreach ($i in 1..2) { $d = Open-Left $panel "Header"; $f = Find-Child $d "Show clear button"; Mark "field" $f; Tap $f 500; Pause-Step 400; Close-Saved $d; Pause-Step 900 }; Pause-Step 1200 }
Save-Screen "after-13_10"
