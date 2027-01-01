# Chapter 14: Panel settings, Behavior.
param([string]$Installer, [string]$OutputDirectory = "artifacts\film")
. "$PSScriptRoot\stage.ps1" -Installer $Installer -OutputDirectory $OutputDirectory
Start-Program @(, (New-Panel "Quotes" 1020 200 640 380)); Hide-Main; $panel = Get-Panel "Quotes"
Scene "14_01" { $d = Open-Left $panel "Behavior"; $f = Get-Field $d "Move panel"; Mark "field" $f; Choose $f 1; Pause-Step 900; Choose $f 1; Pause-Step 900; Choose $f -2; Pause-Step 2000; Tap (Get-Item $d 2) 400 }
Scene "14_02" { $d = Open-Left $panel "Behavior"; $f = Get-Field $d "Collapse panel"; Mark "field" $f; Choose $f 1; Pause-Step 900; Choose $f 1; Pause-Step 900; Choose $f -2; Pause-Step 2000; Tap (Get-Item $d 2) 400 }
[void][Guide]::SetWindowPos($panel, [IntPtr]::Zero, 1020, 200, 640, 380, 0x14); Tap (Get-Part $panel "fold") 50; Pause-Step 900
Scene "14_03" {
    $d = Open-Left $panel "Behavior"; $f = Find-Child $d "Expand on mouse hover"; Mark "field" $f; Tap $f 500; Pause-Step 500; Close-Saved $d
    Point (Get-Part $panel "bar") 800; Pause-Step 1600; Glide 700 850 700; Pause-Step 1600; Point (Get-Part $panel "bar") 700; Pause-Step 1200; Glide 700 850 700; Pause-Step 2000
}
$file = [Environment]::GetFolderPath("Desktop") + "\Sketch carport.pdf"; [IO.File]::WriteAllBytes($file, (New-Object byte[] 52000))
function Stack { Start-Program @((New-Panel "Quotes" 700 120 560 300 @{ IsCollapsed = $true }), (New-Panel "Orders" 700 168 560 260 @{ IsCollapsed = $true }), (New-Panel "Invoices" 700 216 560 260 @{ IsCollapsed = $true })); Hide-Main }
Stack
foreach ($name in "Quotes", "Orders", "Invoices") { $p = Get-Panel $name; $d = Open-Left $p "Behavior"; Tap (Find-Child $d "Expand on mouse hover") 50; Tap (Get-Item $d 1) 50; Pause-Step 700 }
Glide 500 800 100; Pause-Step 1500; Save-Screen "stack"
$quotes = Get-Panel "Quotes"; $orders = Get-Panel "Orders"
Scene "14_05" { Mark "panel" $quotes; Point (Get-Part $quotes "bar") 700; Pause-Step 900; Press; Write-Event "click"; Pause-Step 700; Glide 420 800 700; Pause-Step 1800; Point (Get-Part $quotes "bar") 700; Pause-Step 300; Press; Write-Event "click"; Pause-Step 500; Glide 420 800 600; Pause-Step 2200 }
Scene "14_06" {
    Tap (Get-Part $quotes "bar") 600; Pause-Step 1000; Tap (Get-Part $orders "bar") 700; Write-Event "second"; Pause-Step 1500
    [Guide]::keybd_event(0x11, 0, 0, [IntPtr]::Zero); Write-Event "ctrl"; Tap (Get-Part $quotes "bar") 700; Pause-Step 400; [Guide]::keybd_event(0x11, 0, 2, [IntPtr]::Zero); Write-Event "ctrlup"; Glide 420 800 700; Pause-Step 2500
}
Save-Screen "after-14_06"
Scene "14_07" { Glide 420 700 500; Pause-Step 600; Double-Press; Write-Event "double"; Pause-Step 3500 }
Save-Screen "after-14_07"
Scene "14_08" {
    Mark "panel" $quotes; Glide 38 140 800; Pause-Step 300; Hold-Button; Pause-Step 200; $b = Get-Bounds (Get-Part $quotes "bar"); Glide ($b.Left + 60) ($b.Top + 14) 1400; Pause-Step 1600; Glide ($b.Left + 90) ($b.Top + 150) 600; Pause-Step 700; Save-Screen "over"; Free-Button; Pause-Step 3000
}
Save-Screen "after-14_08"
Scene "14_09" { $d = Open-Left $quotes "Behavior"; $f = Get-Field $d "Snapped panels below"; Mark "field" $f; Choose $f 1; Pause-Step 1200; Choose $f -1; Pause-Step 2000; Tap (Get-Item $d 2) 400 }
Start-Program @(, (New-Panel "Quotes" 1020 200 640 380)); Hide-Main; $panel = Get-Panel "Quotes"
Scene "14_10" { Try-Each $panel "Behavior" "Parent folder navigation" @(1, 1, -2) { Pause-Step 600 }; Pause-Step 1200 }
Save-Screen "after-14_10"
