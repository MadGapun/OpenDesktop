# Chapter 5: A quick tour.
param([string]$Installer, [string]$OutputDirectory = "artifacts\film")
. "$PSScriptRoot\stage.ps1" -Installer $Installer -OutputDirectory $OutputDirectory
Start-Program @((New-Panel "Quotes" 1180 90 620 280), (New-Panel "Orders" 1180 390 620 240), (New-Panel "Invoices" 1180 650 620 240))
Show-Main 60 110 1060 780
$ids = 244, 202, 226, 228, 227, 203, 229, 245, 253, 232
Glide 900 820 50
Scene "5_01" {
    foreach ($id in $ids) { Mark "n$id" (Nav $id) }
    Point (Nav 244) 800; Pause-Step 500; Point (Nav 232) 3200; Pause-Step 2500
}
Scene "5_02" {
    Tap (Nav 244) 700; Pause-Step 1400; Tap (Nav 202) 500; Pause-Step 1500; Press; Pause-Step 2000
}
Scene "5_03" { foreach ($id in 226, 228, 227) { Mark "n$id" (Nav $id); Point (Nav $id) 450; Write-Event "at" 0 0 "n$id"; Pause-Step 900 }; Pause-Step 2500 }
Scene "5_04" { foreach ($id in 203, 229, 245) { Mark "n$id" (Nav $id); Tap (Nav $id) 450; Write-Event "at" 0 0 "n$id"; Pause-Step 1300 }; Pause-Step 2500 }
Scene "5_05" { foreach ($id in 253, 232) { Mark "n$id" (Nav $id); Tap (Nav $id) 450; Write-Event "at" 0 0 "n$id"; Pause-Step 2200 }; Pause-Step 2500 }
Scene "5_06" {
    Tap (Nav 244) 500; Pause-Step 900
    $list = [Guide]::Bounds((Get-Item $main 100)); Mark "list" (Get-Item $main 100); Mark "folder" (Get-Item $main 200); Mark "pinned" (Get-Item $main 201)
    Glide ($list.Left + 330) ($list.Top + 70) 700; Pause-Step 1300
    Glide ($list.Right - 120) ($list.Top + 70) 700; Pause-Step 1300
    Point (Get-Item $main 200) 800; Pause-Step 900; Point (Get-Item $main 201) 500; Pause-Step 2500
}
