# Chapter 12: Panel settings, General and View.
param([string]$Installer, [string]$OutputDirectory = "artifacts\film")
. "$PSScriptRoot\stage.ps1" -Installer $Installer -OutputDirectory $OutputDirectory
[void](New-Item -ItemType Directory -Force -Path "$samples\Quotes\Archive 2026")
[IO.File]::WriteAllText("$samples\Quotes\old price list.txt", "x" * 900); [IO.File]::SetAttributes("$samples\Quotes\old price list.txt", "Hidden")
function New-Photo([string]$Name, [string]$From, [string]$To) {
    $b = New-Object Drawing.Bitmap 900, 600; $g = [Drawing.Graphics]::FromImage($b); $g.SmoothingMode = "AntiAlias"; $a = New-Object Drawing.Rectangle 0, 0, 900, 600
    $g.FillRectangle((New-Object Drawing.Drawing2D.LinearGradientBrush $a, ([Drawing.ColorTranslator]::FromHtml($From)), ([Drawing.ColorTranslator]::FromHtml($To)), 60), $a)
    $wood = New-Object Drawing.SolidBrush ([Drawing.Color]::FromArgb(150, 60, 40, 25)); $g.FillPolygon($wood, [Drawing.Point[]]@((New-Object Drawing.Point 200, 300), (New-Object Drawing.Point 450, 150), (New-Object Drawing.Point 700, 300)))
    $g.FillRectangle($wood, 250, 300, 400, 200); $g.FillEllipse([Drawing.Brushes]::White, 720, 60, 90, 90); $g.Dispose(); $b.Save("$samples\Photos\$Name", [Drawing.Imaging.ImageFormat]::Jpeg); $b.Dispose()
}
[void](New-Item -ItemType Directory -Force -Path "$samples\Photos")
New-Photo "Garden shed 1.jpg" "#F6B65C" "#C4483C"; New-Photo "Garden shed 2.jpg" "#7FD1E0" "#1F5F8B"; New-Photo "Garden shed 3.jpg" "#A8D97F" "#2F6B45"; New-Photo "Carport.jpg" "#D7B3F0" "#5B3E96"
Start-Program @(, (New-Panel "Quotes" 1020 170 660 420)); Hide-Main
$panel = Get-Panel "Quotes"
Scene "12_02" {
    Mark "panel" $panel; Right-Tap (Free-Spot $panel) 700; Pick 218 700; $d = Get-Dialog "Panel settings"; [void][Guide]::SetWindowPos($d, [IntPtr]::Zero, 60, 110, 880, 860, 0x14); Pause-Step 400; Mark "dialog" $d; Write-Event "open"
    foreach ($p in "View", "Header", "Behavior", "Columns", "General") { Tap (Find-Child $d $p) 350; Write-Event "page" 0 0 $p; Pause-Step 700 }
    Pause-Step 2000; Tap (Get-Item $d 2) 400
}
Scene "12_03" { $d = Open-Left $panel; Show-Controls "general" $d; Write-Field (Get-Field $d "Panel title") "Open quotes" 70; Pause-Step 300; Write-Field (Get-Field $d "Tab name") "Quotes" 70; Close-Saved $d; Pause-Step 2500 }
$panel = Get-Panel "Open quotes"
Scene "12_04" { $d = Open-Left $panel; Mark "field" (Get-Field $d "Home folder"); Point (Get-Field $d "Home folder") 600; Pause-Step 1200; Point (Find-Child $d "Browse*") 700; Pause-Step 2500; Tap (Get-Item $d 2) 400 }
Scene "12_05" { $d = Open-Left $panel; $f = Get-Field $d "Open folders"; Mark "field" $f; Choose $f 1; Pause-Step 1200; Choose $f -1; Pause-Step 2000; Tap (Get-Item $d 2) 400 }
Scene "12_06" { $d = Open-Left $panel; $f = Get-Field $d "Open files"; Mark "field" $f; Choose $f 1; Pause-Step 1200; Choose $f -1; Pause-Step 2500; Tap (Get-Item $d 2) 400 }
Scene "12_07" { foreach ($i in 1..2) { $d = Open-Left $panel; $f = Find-Child $d "Show hidden items"; Mark "field" $f; Tap $f 500; Pause-Step 500; Close-Saved $d; Pause-Step 900 }; Pause-Step 1500 }
Save-Screen "after-12_07"
Scene "12_08" { foreach ($i in 1..2) { $d = Open-Left $panel; $f = Find-Child $d "Show file extensions"; Mark "field" $f; Tap $f 500; Pause-Step 500; Close-Saved $d; Pause-Step 900 }; Pause-Step 1500 }
Save-Screen "after-12_08"
Start-Program @(, (New-Panel "Photos" 1020 130 720 620)); Hide-Main; $panel = Get-Panel "Photos"
Scene "12_09" { Try-Each $panel "View" "View mode" @(-1, 2, -1); Pause-Step 2000 }
Save-Screen "after-12_09"
Scene "12_10" {
    Mark "panel" $panel; Right-Tap (Free-Spot $panel) 700; $menu = Show-Menu "view"; Pause-Step 800; Save-Screen "menu-view"; Send-Key 0x1B; Pause-Step 400
    Point $panel 500; [Guide]::keybd_event(0x11, 0, 0, [IntPtr]::Zero); Write-Event "ctrl"
    foreach ($i in 1..4) { [Guide]::mouse_event(0x800, 0, 0, 120, [IntPtr]::Zero); Pause-Step 260 }; Pause-Step 900; foreach ($i in 1..4) { [Guide]::mouse_event(0x800, 0, 0, -120, [IntPtr]::Zero); Pause-Step 260 }
    [Guide]::keybd_event(0x11, 0, 2, [IntPtr]::Zero); Write-Event "ctrlup"; Pause-Step 2500
}
Start-Program @(, (New-Panel "Orders" 1020 170 760 560)); Hide-Main; $panel = Get-Panel "Orders"
Scene "12_11" { $d = Open-Left $panel "View"; Show-Controls "view" $d; Tap (Find-Child $d "Fit width to contents") 600; Write-Event "width"; Pause-Step 1800; $d = Open-Left $panel "View"; Tap (Find-Child $d "Fit height to contents") 500; Write-Event "height"; Pause-Step 2500 }
Scene "12_12" { $d = Open-Left $panel "View"; $f = Get-Field $d "Appearance preset"; Mark "field" $f; Tap $f 600; Pause-Step 1500; Send-Key 0x1B; Pause-Step 400; Mark "button" (Find-Child $d "Panel appearance*"); Point (Find-Child $d "Panel appearance*") 700; Pause-Step 3000; Tap (Get-Item $d 2) 400 }
Scene "12_13" { $d = Open-Left $panel; Mark "save" (Get-Item $d 1); Mark "cancel" (Get-Item $d 2); Point (Get-Item $d 1) 700; Pause-Step 1500; Point (Get-Item $d 2) 400; Pause-Step 1200; Press; Pause-Step 1500 }
