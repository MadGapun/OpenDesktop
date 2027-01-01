# Chapter 9: Pinned lists.
param([string]$Installer, [string]$OutputDirectory = "artifacts\film")
. "$PSScriptRoot\stage.ps1" -Installer $Installer -OutputDirectory $OutputDirectory
Start-Program @((New-Panel "Drawings" 60 90 460 230), (New-Panel "Invoices" 60 350 460 230), (New-Panel "Quotes" 60 610 460 300)); Show-Main 680 120 1060 780
Scene "9_01" {
    Mark "button" (Get-Item $main 201); Tap (Get-Item $main 201) 900
    $dialog = Get-Dialog "New pinned list"; Show-Controls "9_01" $dialog; Mark "dialog" $dialog
    $edit = [Guide]::Children($dialog) | Where-Object Class -eq "Edit" | Select-Object -First 1
    Write-Field $edit.Handle "Today" 90; Pause-Step 400; Tap (Get-Item $dialog 1) 500; Pause-Step 2500
}
Write-Host "Scene windows: $(([Guide]::Windows() | Where-Object Text | ForEach-Object { "$($_.Class)=$($_.Text)" }) -join '; ')"
Hide-Main
$today = Get-Panel "Today"; [void][Guide]::SetWindowPos($today, [IntPtr]::Zero, 900, 260, 640, 360, 0x14); Pause-Step 800
Save-Screen "today"
Scene "9_02" {
    Mark "panel" $today; $t = [Guide]::Bounds($today); $n = 0
    foreach ($entry in @(@("Drawings", 2), @("Invoices", 2), @("Quotes", 3))) {
        $r = Get-Bounds (Row (Get-Panel $entry[0]) $entry[1]); Pull ($r.Left + 4) ($r.Top + 4) ($t.Left + 220 + 60 * $n) ($t.Top + 200) 900; $n++; Pause-Step 700
    }
    Pause-Step 2500
}
Save-Screen "after-9_02"
Scene "9_03" { Mark "panel" $today; Mark "source" (Get-Panel "Quotes"); Point (Row $today 1) 600; Pause-Step 1500; Point (Get-Panel "Quotes") 900; Pause-Step 2500 }
Scene "9_04" { Mark "panel" $today; Tap (Row $today 2) 700; Pause-Step 600; Send-Key 0x2E; Write-Event "deleted"; Pause-Step 3500 }
Save-Screen "after-9_04"
