# Chapter 9: Pinned lists.
param([string]$Installer, [string]$OutputDirectory = "artifacts\film")
. "$PSScriptRoot\stage.ps1" -Installer $Installer -OutputDirectory $OutputDirectory
[void](New-Item -ItemType Directory -Force -Path "$samples\Photos", "$samples\Programs")
foreach ($name in "Carport.jpg", "Garden shed.jpg") { $b = New-Object Drawing.Bitmap 900, 600; $g = [Drawing.Graphics]::FromImage($b); $g.Clear([Drawing.Color]::SteelBlue); $g.Dispose(); $b.Save("$samples\Photos\$name", [Drawing.Imaging.ImageFormat]::Jpeg); $b.Dispose() }
foreach ($entry in @(@("Calculator", "calc.exe"), @("Notepad", "notepad.exe"))) { $link = (New-Object -ComObject WScript.Shell).CreateShortcut("$samples\Programs\$($entry[0]).lnk"); $link.TargetPath = "$env:WINDIR\System32\$($entry[1])"; $link.Save() }
Start-Program @(, (New-Panel "Quotes" 60 640 480 300)); Show-Main 680 120 1060 780
Scene "9_01" {
    Mark "button" (Get-Item $main 201); Tap (Get-Item $main 201) 900
    $dialog = Get-Dialog "New pinned list"; Show-Controls "9_01" $dialog; Mark "dialog" $dialog
    $edit = [Guide]::Children($dialog) | Where-Object Class -eq "Edit" | Select-Object -First 1
    Write-Field $edit.Handle "Today" 90; Pause-Step 400; Tap (Get-Item $dialog 1) 500; Pause-Step 2500
}
Write-Host "Scene windows: $(([Guide]::Windows() | Where-Object Text | ForEach-Object { "$($_.Class)=$($_.Text)" }) -join '; ')"
Start-Program @((New-Panel "Drawings" 60 50 500 215), (New-Panel "Invoices" 60 285 500 215), (New-Panel "Photos" 60 520 500 215), (New-Panel "Programs" 60 755 500 215), @{ PanelTitle = "Today"; PanelType = "List"; PinnedItems = @(); ViewMode = "details"; Left = 900; Top = 260; Width = 640; Height = 360 }); Hide-Main
$today = Get-Panel "Today"
Save-Screen "today"
Scene "9_02" {
    Mark "panel" $today; $t = [Guide]::Bounds($today); $n = 0
    foreach ($entry in @(@("Drawings", 2), @("Invoices", 2), @("Photos", 2), @("Programs", 1))) {
        $r = Get-Bounds (Row (Get-Panel $entry[0]) $entry[1]); Pull ($r.Left + 4) ($r.Top + 4) ($t.Left + 220 + 60 * $n) ($t.Top + 200) 900; $n++; Pause-Step 700
    }
    Pause-Step 2500
}
Save-Screen "after-9_02"
Scene "9_03" { Mark "panel" $today; Mark "source" (Get-Panel "Invoices"); Point (Row $today 1) 600; Pause-Step 1500; Point (Row (Get-Panel "Invoices") 2) 900; Pause-Step 2500 }
Scene "9_04" { Mark "panel" $today; Tap (Row $today 2) 700; Pause-Step 600; Send-Key 0x2E; Write-Event "deleted"; Pause-Step 3500 }
Save-Screen "after-9_04"
