# Chapter 4: Your first panel.
param([string]$Installer, [string]$OutputDirectory = "artifacts\film")
. "$PSScriptRoot\stage.ps1" -Installer $Installer -OutputDirectory $OutputDirectory

Start-Program
Show-Main 90 120 1040 740
Glide 1250 900 50

Scene "4_01" {
    Mark "window" $main
    Pause-Step 700
    Tap (Find-Child $main "Another folder*") 900
    $dialog = (Wait-For { [Guide]::Windows() | Where-Object { $_.Class -eq "#32770" } | Select-Object -First 1 } "folder dialog").Handle
    Pause-Step 900
    Write-Host "Dialog: $(([Guide]::Children($dialog) | Where-Object { $_.Text -or $_.Class -eq 'Edit' } | ForEach-Object { "$($_.Id)/$($_.Class)=$($_.Text)" }) -join '; ')"
    Mark "dialog" $dialog
    $edit = [Guide]::Children($dialog) | Where-Object { $_.Class -eq "Edit" } | Select-Object -Last 1
    Tap $edit.Handle 500; [Windows.Forms.SendKeys]::SendWait("^a"); Type-Text "$samples\Quotes" 40
    Pause-Step 500
    Tap (Find-Child $dialog "Select Folder") 500
    $script:quotes = Get-Panel "Quotes"
    Pause-Step 1800
}
Mark "x" $quotes
Write-Host "Panel: $([Guide]::Bounds($quotes) | Out-String)"
Save-Screen "after-4_01"

Scene "4_02" {
    Mark "panel" $quotes
    Pause-Step 400; Point $quotes 900; Pause-Step 2600
}
Scene "4_03" {
    $r = [Guide]::Bounds($quotes)
    Pull ($r.Left + 150) ($r.Top + 24) ($r.Left + 260) ($r.Top + 110) 1300
    Pause-Step 500; Mark "moved" $quotes
    $r = [Guide]::Bounds($quotes)
    Pull ($r.Right - 8) ($r.Bottom - 8) ($r.Right + 150) ($r.Bottom + 120) 1300
    Pause-Step 1200; Mark "sized" $quotes
}
Scene "4_04" {
    foreach ($part in "up", "fold", "hide") { Mark $part (Get-Part $quotes $part) }
    Point (Get-Part $quotes "up") 600; Pause-Step 1500
    Tap (Get-Part $quotes "fold") 700; Pause-Step 900; Press; Pause-Step 700
    Point (Get-Part $quotes "hide") 400; Pause-Step 2200
}
Tap (Find-Child $main "Next") 100; Pause-Step 900
Scene "4_05" {
    Mark "startup" (Find-Child $main "Start with Windows")
    Mark "finish" (Find-Child $main "Go to overview")
    Pause-Step 500; Tap (Find-Child $main "Start with Windows") 800
    Pause-Step 1300; Tap (Find-Child $main "Go to overview") 800; Pause-Step 2000
}
Hide-Main
[void][Guide]::SetWindowPos($quotes, [IntPtr]::Zero, 1130, 190, 620, 420, 0x14)
Start-Process explorer.exe "$samples\Quotes"
$explorer = (Wait-For { [Guide]::Windows() | Where-Object Class -eq "CabinetWClass" | Select-Object -First 1 } "Explorer" 30).Handle
Pause-Step 2500
[void][Guide]::SetWindowPos($explorer, [IntPtr]::Zero, 90, 190, 980, 560, 0x40); [void][Guide]::SetForegroundWindow($explorer); Pause-Step 1500
Save-Screen "before-4_06"
Scene "4_06" {
    Mark "explorer" $explorer; Mark "panel" $quotes
    Glide 640 640 300
    [Windows.Forms.SendKeys]::SendWait("Quote new.pdf"); Pause-Step 700
    [Windows.Forms.SendKeys]::SendWait("{F2}"); Pause-Step 500
    Type-Text "Quote kitchen" 60; Pause-Step 300; [Windows.Forms.SendKeys]::SendWait("{ENTER}"); Write-Event "renamed"; Pause-Step 1600
    # The other way round: delete in the panel, and it is gone in Explorer. Not the garden shed, she needs that one.
    $r = [Guide]::Bounds($quotes)
    Glide ($r.Left + 110) ($r.Top + 261) 800; Pause-Step 200; Press; Pause-Step 500
    [Windows.Forms.SendKeys]::SendWait("{DEL}"); Write-Event "deleted"; Pause-Step 1500
    Write-Host "Scene windows: $(([Guide]::Windows() | Where-Object Text | ForEach-Object { "$($_.Class)=$($_.Text)" }) -join '; ')"
    Save-Screen "delete-4_06"
    Pause-Step 2500
}
Save-Screen "after-4_06"
