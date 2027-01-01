# Chapter 8: Moving and folding.
param([string]$Installer, [string]$OutputDirectory = "artifacts\film")
. "$PSScriptRoot\stage.ps1" -Installer $Installer -OutputDirectory $OutputDirectory
Start-Program @(, (New-Panel "Orders" 640 240 360 560)); Hide-Main
$orders = Get-Panel "Orders"
Scene "8_01" {
    Mark "panel" $orders; Point (Get-Part $orders "corner") 700; Pause-Step 400; Double-Press; Pause-Step 1500; Mark "wide" $orders
    Point (Get-Part $orders "corner") 500; Pause-Step 300; Double-Press; Pause-Step 2500; Mark "high" $orders
}
Save-Screen "after-8_01"
Start-Program @((New-Panel "Quotes" 520 130 480 300), (New-Panel "Invoices" 760 560 480 300)); Hide-Main
$quotes = Get-Panel "Quotes"; $invoices = Get-Panel "Invoices"
Scene "8_02a" {
    $r = [Guide]::Bounds($quotes); Pull ($r.Left + 130) ($r.Top + 24) 142 46 1200; Pause-Step 500; Mark "first" $quotes
    $t = [Guide]::Bounds($quotes); $r = [Guide]::Bounds($invoices); Pull ($r.Left + 130) ($r.Top + 24) ($t.Left + 139) ($t.Bottom + 33) 1300; Pause-Step 2500; Mark "second" $invoices
}
Scene "8_02b" {
    $t = [Guide]::Bounds($quotes); $r = [Guide]::Bounds($invoices)
    Glide ($r.Left + 130) ($r.Top + 24) 500; Pause-Step 200; Hold-Button; Pause-Step 150; [Guide]::keybd_event(0x12, 0, 0, [IntPtr]::Zero); Write-Event "alt"
    Glide ($r.Left + 190) ($r.Top + 50) 900; Pause-Step 300; Glide ($t.Left + 148) ($t.Bottom + 38) 900; Pause-Step 300
    Free-Button; Pause-Step 150; [Guide]::keybd_event(0x12, 0, 2, [IntPtr]::Zero); Write-Event "altup"; Pause-Step 2500; Mark "second" $invoices
}
Save-Screen "after-8_02"
Start-Program @((New-Panel "Quotes" 700 120 520 300 @{ IsCollapsed = $true }), (New-Panel "Orders" 700 168 520 260 @{ IsCollapsed = $true }), (New-Panel "Invoices" 700 216 520 260 @{ IsCollapsed = $true }), (New-Panel "Drawings" 700 264 520 260 @{ IsCollapsed = $true })); Hide-Main
Save-Screen "stack"
$quotes = Get-Panel "Quotes"
Scene "8_03" {
    Mark "panel" $quotes; Point (Get-Part $quotes "bar") 700; Pause-Step 300; Double-Press; Pause-Step 2200; Double-Press; Pause-Step 1500; Double-Press; Pause-Step 2500
}
Scene "8_04" {
    $dialog = Open-Settings $quotes "Behavior"; Mark "dialog" $dialog; Show-Controls "8_04" $dialog
    $field = Get-Field $dialog "Move panel"; Mark "field" $field
    Choose $field 2; Pause-Step 900; Tap (Get-Item $dialog 1) 500; Pause-Step 900
    $r = [Guide]::Bounds($quotes); Pull ($r.Left + 130) ($r.Top + 24) ($r.Left + 330) ($r.Top + 120) 900; Pause-Step 2000
}
Start-Program @((New-Panel "Quotes" 1180 90 620 280), (New-Panel "Orders" 1180 390 620 240), (New-Panel "Invoices" 1180 650 620 240)); Show-Main 60 110 1060 780
$orders = Get-Panel "Orders"
Scene "8_05" {
    Mark "panel" $orders; Tap (Get-Part $orders "hide") 800; Pause-Step 1400
    $list = [Guide]::Bounds((Get-Item $main 100)); Glide ($list.Left + 60) ($list.Top + 118) 800; Press; Pause-Step 500
    Tap (Get-Item $main 248) 600; Pause-Step 2500
}
Hide-Main
function Send-Shortcut([byte]$Key) { foreach ($k in 0x11, 0x12, $Key) { [Guide]::keybd_event($k, 0, 0, [IntPtr]::Zero); Start-Sleep -Milliseconds 40 }; Write-Event "keys"; Start-Sleep -Milliseconds 120; foreach ($k in $Key, 0x12, 0x11) { [Guide]::keybd_event($k, 0, 2, [IntPtr]::Zero) } }
Scene "8_07" { Pause-Step 900; Send-Shortcut 0x48; Pause-Step 2000; Send-Shortcut 0x48; Pause-Step 2500 }
Start-Program @(, (New-Panel "Quotes" 560 180 480 320)); Show-Main 60 110 1060 780
# The menu of the overview offers the Recycle Bin panel.
[void][Guide]::PostMessage($main, 0x111, [IntPtr]235, [IntPtr]::Zero); Pause-Step 2500; Hide-Main
Write-Host "Scene windows: $(([Guide]::Windows() | Where-Object Text | ForEach-Object { "$($_.Class)=$($_.Text)" }) -join '; ')"
Scene "8_09" {
    $quotes = Get-Panel "Quotes"; $bin = (Wait-For { [Guide]::Windows() | Where-Object { $_.Class -eq "DesktopPlus.Rust.Window" -and $_.Text -like "Recycle*" } | Select-Object -First 1 } "bin").Handle
    [void][Guide]::SetWindowPos($bin, [IntPtr]::Zero, 1140, 180, 520, 320, 0x14); Pause-Step 500; Mark "bin" $bin; Mark "panel" $quotes
    $r = [Guide]::Bounds($quotes); $b = [Guide]::Bounds($bin); Pause-Step 600
    Pull ($r.Left + 110) ($r.Top + 224) ($b.Left + 260) ($b.Top + 210) 1400; Pause-Step 3500
}
Save-Screen "after-8_09"
Start-Program @((New-Panel "Quotes" 1180 90 620 280), (New-Panel "Orders" 1180 390 620 240), (New-Panel "Invoices" 1180 650 620 240)); Show-Main 60 110 1060 780
Scene "8_10" {
    $list = [Guide]::Bounds((Get-Item $main 100)); Glide ($list.Left + 60) ($list.Top + 118) 800; Pause-Step 200; Right-Press; Pick 230 700; Pause-Step 3500
}
Save-Screen "after-8_10"
