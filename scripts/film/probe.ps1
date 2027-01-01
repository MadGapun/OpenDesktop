# Films the published program on a disposable GitHub runner. Trial: can it record smoothly?
# Changes the desktop, AppData and installed programs, so it only runs there.
param([string]$Installer, [string]$OutputDirectory = "artifacts\film")
$ErrorActionPreference = "Stop"
if ($env:GITHUB_ACTIONS -ne "true") { throw "This script changes user data and only runs on GitHub runners." }
Add-Type -AssemblyName System.Drawing, System.Windows.Forms
$output = (New-Item -ItemType Directory -Force -Path $OutputDirectory).FullName
# The helpers of the guide pictures: find windows and controls, click, type.
$source = [IO.File]::ReadAllText((Join-Path $PSScriptRoot "..\make-guide-screenshots.ps1"))
$from = $source.IndexOf("Add-Type -TypeDefinition"); $to = $source.IndexOf("# Saves an area of the screen")
$library = Join-Path $env:TEMP "film-library.ps1"
[IO.File]::WriteAllText($library, $source.Substring($from, $to - $from), (New-Object Text.UTF8Encoding $true))
. $library

function Glide([int]$X, [int]$Y, [int]$Milliseconds = 650) {
    $start = [Windows.Forms.Cursor]::Position; $timer = [Diagnostics.Stopwatch]::StartNew()
    while ($timer.ElapsedMilliseconds -lt $Milliseconds) {
        $t = $timer.ElapsedMilliseconds / $Milliseconds; $s = $t * $t * (3 - 2 * $t)
        Move-Pointer ([int]($start.X + ($X - $start.X) * $s)) ([int]($start.Y + ($Y - $start.Y) * $s)); Start-Sleep -Milliseconds 8
    }
    Move-Pointer $X $Y
}
function Press { [Guide]::mouse_event(2, 0, 0, 0, [IntPtr]::Zero); Start-Sleep -Milliseconds 70; [Guide]::mouse_event(4, 0, 0, 0, [IntPtr]::Zero) }
function Point($Target) { $r = Get-Bounds $Target; Glide ([int](($r.Left + $r.Right) / 2)) ([int](($r.Top + $r.Bottom) / 2)) }
function Tap($Target) { Point $Target; Start-Sleep -Milliseconds 250; Press }
function Pull([int]$X, [int]$Y, [int]$ToX, [int]$ToY) {
    Glide $X $Y; Start-Sleep -Milliseconds 250; [Guide]::mouse_event(2, 0, 0, 0, [IntPtr]::Zero); Start-Sleep -Milliseconds 150
    Glide $ToX $ToY 1100; Start-Sleep -Milliseconds 150; [Guide]::mouse_event(4, 0, 0, 0, [IntPtr]::Zero)
}
function Start-Film([string]$Name) {
    $info = New-Object Diagnostics.ProcessStartInfo "ffmpeg", "-y -hide_banner -f gdigrab -framerate 30 -draw_mouse 1 -video_size 1920x1080 -i desktop -c:v libx264 -preset ultrafast -crf 14 -pix_fmt yuv420p `"$output\$Name.mp4`""
    $info.UseShellExecute = $false; $info.RedirectStandardInput = $true
    $script:film = [Diagnostics.Process]::Start($info); Start-Sleep -Milliseconds 2500
}
function Stop-Film { Start-Sleep -Milliseconds 800; $script:film.StandardInput.Write("q"); if (-not $script:film.WaitForExit(30000)) { $script:film.Kill() } }

Get-ChildItem -LiteralPath ([Environment]::GetFolderPath("Desktop")), "$env:PUBLIC\Desktop" -Force -ErrorAction SilentlyContinue | Where-Object Name -ne "desktop.ini" | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue
$wallpaper = Join-Path $env:TEMP "film-wallpaper.png"
$bitmap = New-Object Drawing.Bitmap 1920, 1080; $graphics = [Drawing.Graphics]::FromImage($bitmap)
$brush = New-Object Drawing.Drawing2D.LinearGradientBrush $screen, ([Drawing.ColorTranslator]::FromHtml("#3C6E8F")), ([Drawing.ColorTranslator]::FromHtml("#1B2440")), 55
$graphics.FillRectangle($brush, $screen); $graphics.Dispose(); $bitmap.Save($wallpaper, [Drawing.Imaging.ImageFormat]::Png); $bitmap.Dispose()
[void][Guide]::Wallpaper($wallpaper)

$samples = "C:\Example\Workshop"
$files = [ordered]@{
    "Quotes" = "Quote new.pdf", "Quote new new.pdf", "Quote final 2.pdf", "Quote garden shed.pdf", "Quote carport.pdf"
    "Orders" = "Order 2027-001 garden shed.docx", "Order 2027-002 kitchen.docx", "Material list.xlsx"
    "Invoices" = "Invoice 2027-001.pdf", "Invoice 2027-002.pdf", "Invoice 2026-118.pdf"
    "Drawings" = "Garden shed drawing.pdf", "Carport sketch.pdf", "Stairs.dxf"
}
$size = 18000
foreach ($folder in $files.Keys) {
    [void](New-Item -ItemType Directory -Force -Path "$samples\$folder")
    foreach ($name in $files[$folder]) { $size = [int]($size * 1.4); [IO.File]::WriteAllBytes("$samples\$folder\$name", (New-Object byte[] $size)) }
}
Start-Process -FilePath (Resolve-Path $Installer).Path -ArgumentList "/VERYSILENT", "/SUPPRESSMSGBOXES", "/CURRENTUSER", "/LANG=english" -Wait
$program = "$env:LOCALAPPDATA\Programs\DesktopPlus\DesktopPlus.exe"
function New-Panel([string]$Title, [int]$Left, [int]$Top, [int]$Width, [int]$Height) { @{ PanelTitle = $Title; FolderPath = "$samples\$Title"; DefaultFolderPath = "$samples\$Title"; Left = $Left; Top = $Top; Width = $Width; Height = $Height } }
$settings = @{ Language = "en"; CloseBehavior = "Minimize"; Windows = @((New-Panel "Quotes" 90 70 430 320), (New-Panel "Orders" 610 190 560 290), (New-Panel "Invoices" 1290 60 380 350), (New-Panel "Drawings" 230 560 500 300)) }
$file = "$env:APPDATA\DesktopPlus\Native\settings.json"
[void](New-Item -ItemType Directory -Force -Path (Split-Path $file))
[IO.File]::WriteAllText($file, ($settings | ConvertTo-Json -Depth 10))
(New-Object -ComObject Shell.Application).MinimizeAll(); Start-Sleep 1
[void](Start-Process -FilePath $program)
$main = (Wait-For { Find-Window "DesktopPlus M" "DesktopPlus.Rust.Window" } "main window" 30).Handle
Pause-Step 1500

# Scene A: real mouse movement on a panel.
[void][Guide]::ShowWindow($main, 0); Glide 960 980
$quotes = (Wait-For { Find-Window "Quotes" "DesktopPlus.Rust.Window" } "panel Quotes").Handle
Start-Film "A-move-panel"
$r = [Guide]::Bounds($quotes); Pull ($r.Left + 200) ($r.Top + 22) ($r.Left + 320) ($r.Top + 92)
Pause-Step 900
Stop-Film

# Scene B: one click, and everything lines up.
[void][Guide]::ShowWindow($main, 5); [void][Guide]::SetWindowPos($main, [IntPtr]::Zero, 760, 300, 1100, 740, 0x40); [void][Guide]::SetForegroundWindow($main); Pause-Step 900
Start-Film "B-arrange"
Tap (Find-Child $main "Arrange panels"); Pause-Step 1500
Write-Host "Page: $(([Guide]::Children($main) | Where-Object Text | ForEach-Object { "$($_.Id)=$($_.Text)" }) -join '; ')"
$button = [Guide]::Children($main) | Where-Object { $_.Text.Replace("&", "") -eq "Arrange" } | Select-Object -First 1
Tap $button.Handle; Pause-Step 2500
Stop-Film
foreach ($video in Get-ChildItem $output -Filter *.mp4) {
    Write-Host "== $($video.Name) $($video.Length)"
    ffprobe -v error -count_frames -select_streams v -show_entries stream=nb_read_frames,avg_frame_rate,duration -of csv=p=0 $video.FullName
    ffmpeg -v info -i $video.FullName -vf mpdecimate -an -f null - 2>&1 | Select-String "frame=" | Select-Object -Last 1
}
