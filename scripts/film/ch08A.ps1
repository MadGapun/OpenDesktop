# Chapter 8A: Arrange panels.
param([string]$Installer, [string]$OutputDirectory = "artifacts\film")
. "$PSScriptRoot\stage.ps1" -Installer $Installer -OutputDirectory $OutputDirectory
$more = @{ "Photos" = "Carport before.jpg", "Carport after.jpg"; "Suppliers" = "Price list timber.pdf", "Price list screws.pdf"; "Letters" = "Reminder.docx", "Thank you.docx"; "Ideas" = "Tree house.txt", "Bench.txt" }
foreach ($folder in $more.Keys) { [void](New-Item -ItemType Directory -Force -Path "$samples\$folder"); foreach ($name in $more[$folder]) { [IO.File]::WriteAllBytes("$samples\$folder\$name", (New-Object byte[] 61000)) } }
Start-Program @((New-Panel "Quotes" 1010 60 430 260), (New-Panel "Orders" 1390 250 480 230), (New-Panel "Invoices" 60 50 400 330), (New-Panel "Drawings" 520 130 520 220), (New-Panel "Photos" 1120 560 380 300), (New-Panel "Suppliers" 1480 620 400 220), (New-Panel "Letters" 150 480 420 210), (New-Panel "Ideas" 640 470 360 330)); Hide-Main
Glide 960 940 50
Scene "8A_01" { Pause-Step 800; Glide 400 300 1300; Glide 1300 700 1500; Glide 1000 420 1200; Pause-Step 3000 }
Show-Main 60 70 1040 930
Scene "8A_02" { Mark "button" (Get-Item $main 255); Point (Get-Item $main 255) 1100; Pause-Step 900; Press; Pause-Step 2500 }
$page = Get-Item $main 1155; Show-Controls "8A" $page
Scene "8A_03" {
    foreach ($name in "Gap*", "Panel width*", "Number of columns", "Starting corner") { $f = Get-Field $page $name; Mark ($name -replace '\W', '') $f; Point $f 550; Write-Event "at" 0 0 $name; Pause-Step 600 }
    Pause-Step 800; Point (Get-Item $page 1) 900; Pause-Step 2500
}
Scene "8A_04" { Mark "button" (Get-Item $page 1); Pause-Step 600; Press; Pause-Step 4000 }
Save-Screen "after-8A_04"
Scene "8A_06" {
    Choose (Get-Field $page "Number of columns") 2; Tap (Get-Item $page 1) 500; Pause-Step 1500
    Choose (Get-Field $page "Starting corner") 2; Tap (Get-Item $page 1) 500; Pause-Step 1500
    Write-Field (Get-Field $page "Gap*") "24" 120; Tap (Get-Item $page 1) 500; Pause-Step 2500
}
Save-Screen "after-8A_06"
Scene "8A_07" {
    Mark "keep" (Find-Child $page "Keep the grid"); Point (Find-Child $page "Keep the grid") 600; Pause-Step 1300
    $invoices = Get-Panel "Invoices"; $ideas = Get-Panel "Ideas"; $r = [Guide]::Bounds($invoices); $t = [Guide]::Bounds($ideas); Mark "from" $invoices; Mark "to" $ideas
    Pull ($r.Left + 90) ($r.Top + 24) ($t.Left + 90) ($t.Top + 30) 1500; Pause-Step 3000
}
Save-Screen "after-8A_07"
Scene "8A_08" { Tap (Find-Child $page "Bring back the places from before") 700; Pause-Step 3500 }
Save-Screen "after-8A_08"
Hide-Main
Scene "8A_09" {
    Glide ($screen.Right - 200) ($screen.Bottom - 49) 800; Pause-Step 300
    [void][Guide]::PostMessage($main, 0x8001, [IntPtr]::Zero, [IntPtr]0x205)
    $menu = Get-Menu; Pause-Step 900
    $entry = foreach ($id in 256, 255) { try { [Guide]::MenuItem($menu, $id); break } catch { } }
    Tap $entry 700; Pause-Step 3500
}
Save-Screen "after-8A_09"
