# Chapter 7: Your work folders.
param([string]$Installer, [string]$OutputDirectory = "artifacts\film")
. "$PSScriptRoot\stage.ps1" -Installer $Installer -OutputDirectory $OutputDirectory
[void](New-Item -ItemType Directory -Force -Path "$samples\Orders\Archive 2026", "C:\Example\Stick")
foreach ($name in "Order 2026-041 fence.docx", "Order 2026-057 terrace.docx") { [IO.File]::WriteAllBytes("$samples\Orders\Archive 2026\$name", (New-Object byte[] 88000)) }
foreach ($name in "Customer photos.zip", "Measurements.xlsx", "Plan from the architect.pdf") { [IO.File]::WriteAllBytes("C:\Example\Stick\$name", (New-Object byte[] 240000)) }
Start-Program @(, (New-Panel "Quotes" 60 620 540 300))
Hide-Main
Start-Process explorer.exe $samples
$explorer = (Wait-For { [Guide]::Windows() | Where-Object Class -eq "CabinetWClass" | Select-Object -First 1 } "Explorer" 30).Handle
Pause-Step 2500; [void][Guide]::SetWindowPos($explorer, [IntPtr]::Zero, 760, 160, 1000, 560, 0x40); [void][Guide]::SetForegroundWindow($explorer); Pause-Step 1000
Scene "7_01" {
    Mark "explorer" $explorer; $r = [Guide]::Bounds($explorer)
    Glide ($r.Left + 290) ($r.Top + 180) 600
    foreach ($y in 180, 208, 236, 264) { Glide ($r.Left + 290) ($r.Top + $y) 450; Pause-Step 700 }
    Pause-Step 2500
}
[void][Guide]::PostMessage($explorer, 0x10, [IntPtr]::Zero, [IntPtr]::Zero)
Show-Main 680 120 1060 780
Scene "7_02" {
    Tap (Get-Item $main 200) 800
    $dialog = (Wait-For { [Guide]::Windows() | Where-Object { $_.Class -eq "#32770" } | Select-Object -First 1 } "folder dialog").Handle
    Pause-Step 900; $edit = [Guide]::Children($dialog) | Where-Object { $_.Class -eq "Edit" } | Select-Object -Last 1
    Write-Field $edit.Handle "$samples\Orders" 35; Pause-Step 400; Tap (Find-Child $dialog "Select Folder") 500; Pause-Step 2500
    $script:orders = Get-Panel "Orders"; Mark "panel" $orders; Pause-Step 1500
}
Start-Program @(, (New-Panel "Orders" 1040 200 640 400)); Hide-Main
$orders = Get-Panel "Orders"
Save-Screen "orders"
Scene "7_03" {
    Mark "panel" $orders; $r = [Guide]::Bounds($orders); Glide ($r.Left + 330) ($r.Bottom - 70) 700; Right-Press; Pick 218
    $dialog = Get-Dialog "Panel settings"; [void][Guide]::SetWindowPos($dialog, [IntPtr]::Zero, 90, 180, 0, 0, 0x15); Mark "dialog" $dialog; Show-Controls "7_03" $dialog
    Write-Field (Get-Field $dialog "Home folder") "$samples\Invoices" 35; Pause-Step 400
    Tap (Get-Item $dialog 1) 600; Pause-Step 3000
}
subst.exe U: C:\Example\Stick
Start-Program @(, @{ PanelTitle = "USB stick"; FolderPath = "U:\"; DefaultFolderPath = "U:\"; Left = 640; Top = 200; Width = 640; Height = 380 })
Hide-Main
$stick = Get-Panel "USB stick"
Scene "7_04" {
    Mark "panel" $stick; Point $stick 600; Pause-Step 1500
    subst.exe U: /d; Write-Event "out"; Pause-Step 6000
    subst.exe U: C:\Example\Stick; Write-Event "in"; Pause-Step 7000
}
Save-Screen "after-7_04"
Start-Program @(, (New-Panel "Orders" 640 200 640 380)); Hide-Main
$orders = Get-Panel "Orders"
Scene "7_05" {
    Mark "panel" $orders; $r = [Guide]::Bounds($orders)
    Glide ($r.Left + 130) ($r.Top + 113) 700; Pause-Step 300; Double-Press; Pause-Step 2000
    Send-Key 0x08; Write-Event "back"; Pause-Step 2500
}
Scene "7_06" {
    $dialog = Open-Settings $orders; [void][Guide]::SetWindowPos($dialog, [IntPtr]::Zero, 420, 120, 0, 0, 0x15); Pause-Step 400; Mark "dialog" $dialog
    $folders = Get-Field $dialog "Open folders"; $clicks = Get-Field $dialog "Open files"; Mark "folders" $folders; Mark "clicks" $clicks
    Tap $folders 600; Pause-Step 1300; Send-Key 0x1B; Pause-Step 300; Tap $clicks 500; Pause-Step 1300; Send-Key 0x1B; Pause-Step 2500
    Tap (Get-Item $dialog 2) 500; Pause-Step 800
}
Start-Process explorer.exe $samples
$explorer = (Wait-For { [Guide]::Windows() | Where-Object Class -eq "CabinetWClass" | Select-Object -First 1 } "Explorer" 30).Handle
Pause-Step 2500; [void][Guide]::SetWindowPos($explorer, [IntPtr]::Zero, 40, 560, 740, 430, 0x40)
[void][Guide]::SetWindowPos($orders, [IntPtr]::Zero, 80, 130, 640, 380, 0x14); Pause-Step 800
Scene "7_07" {
    Mark "panel" $orders; Mark "explorer" $explorer
    $dialog = Open-Settings $orders; [void][Guide]::SetWindowPos($dialog, [IntPtr]::Zero, 840, 150, 0, 0, 0x15); Pause-Step 400; Mark "dialog" $dialog
    Write-Field (Get-Field $dialog "Panel title") "Orders 2027" 60; Pause-Step 400; Tap (Get-Item $dialog 1) 600; Pause-Step 3500
}
Save-Screen "after-7_07"
