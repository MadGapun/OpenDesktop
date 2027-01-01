# Common part of the film scripts: clean desktop, English sample world, calm mouse, recording.
# Changes the desktop, AppData and installed programs, so it only runs on disposable GitHub runners.
# Dot-source it from a chapter: . "$PSScriptRoot\stage.ps1" -Installer $Installer -OutputDirectory $OutputDirectory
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
Add-Type -TypeDefinition @'
using System; using System.Runtime.InteropServices;
public static class Film {
    [DllImport("user32.dll")] static extern bool SystemParametersInfo(uint action, uint value, IntPtr data, uint flags);
    [DllImport("kernel32.dll")] static extern IntPtr GetConsoleWindow();
    [DllImport("user32.dll")] static extern bool ShowWindow(IntPtr window, int command);
    // Windows Server moves only a frame by default. Viewers know moving windows.
    public static void FullDrag() { SystemParametersInfo(37, 1, IntPtr.Zero, 3); }
    public static void HideConsole() { ShowWindow(GetConsoleWindow(), 0); }
}
'@
[Film]::FullDrag(); [Film]::HideConsole()

# The runner has no mouse, so Windows shows no pointer. Every position is logged and drawn in the edit.
$script:log = $null
function Write-Event([string]$Kind, [int]$X = 0, [int]$Y = 0, [string]$Name = "") {
    if ($script:log) { $script:log.WriteLine("$([DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds());$Kind;$X;$Y;$Name") }
}
function Step-Pointer([int]$X, [int]$Y) { Move-Pointer $X $Y; Write-Event "move" $X $Y }
function Glide([int]$X, [int]$Y, [int]$Milliseconds = 650) {
    $start = [Windows.Forms.Cursor]::Position; $timer = [Diagnostics.Stopwatch]::StartNew()
    while ($timer.ElapsedMilliseconds -lt $Milliseconds) {
        $t = $timer.ElapsedMilliseconds / $Milliseconds; $s = $t * $t * (3 - 2 * $t)
        Step-Pointer ([int]($start.X + ($X - $start.X) * $s)) ([int]($start.Y + ($Y - $start.Y) * $s)); Start-Sleep -Milliseconds 8
    }
    Step-Pointer $X $Y
}
function Hold-Button { Write-Event "down"; [Guide]::mouse_event(2, 0, 0, 0, [IntPtr]::Zero) }
function Free-Button { [Guide]::mouse_event(4, 0, 0, 0, [IntPtr]::Zero); Write-Event "up" }
function Press { Hold-Button; Start-Sleep -Milliseconds 80; Free-Button }
function Point($Target, [int]$Milliseconds = 650) { $r = Get-Bounds $Target; Glide ([int](($r.Left + $r.Right) / 2)) ([int](($r.Top + $r.Bottom) / 2)) $Milliseconds }
function Tap($Target, [int]$Milliseconds = 650) { Point $Target $Milliseconds; Start-Sleep -Milliseconds 250; Press }
function Pull([int]$X, [int]$Y, [int]$ToX, [int]$ToY, [int]$Milliseconds = 1100) {
    Glide $X $Y; Start-Sleep -Milliseconds 250; Hold-Button; Start-Sleep -Milliseconds 150
    Glide $ToX $ToY $Milliseconds; Start-Sleep -Milliseconds 150; Free-Button
}
# Remembers where something is, so that the edit can label it or zoom to it.
function Mark([string]$Name, $Target) { $r = Get-Bounds $Target; Write-Event "mark" $r.Left $r.Top "$Name,$($r.Right),$($r.Bottom)" }
function Type-Text([string]$Text, [int]$Milliseconds = 45) {
    foreach ($letter in $Text.ToCharArray()) { [Windows.Forms.SendKeys]::SendWait(($letter -replace '([+^%~(){}\[\]])', '{$1}')); Start-Sleep -Milliseconds $Milliseconds }
}
function Start-Film([string]$Name) {
    $script:log = New-Object IO.StreamWriter "$output\$Name.csv"
    $info = New-Object Diagnostics.ProcessStartInfo "ffmpeg", "-y -hide_banner -nostats -f gdigrab -framerate 30 -draw_mouse 0 -video_size 1920x1080 -i desktop -c:v libx264 -preset ultrafast -crf 14 -pix_fmt yuv420p $Name.mp4"
    $info.UseShellExecute = $false; $info.RedirectStandardInput = $true; $info.WorkingDirectory = $output; $info.CreateNoWindow = $true
    # The report holds the clock time of the first picture. It joins picture and pointer log.
    $info.EnvironmentVariables["FFREPORT"] = "file=$Name.log:level=32"
    $script:film = [Diagnostics.Process]::Start($info); Start-Sleep -Milliseconds 2500
    $p = [Windows.Forms.Cursor]::Position; Step-Pointer $p.X $p.Y; Write-Event "action"
}
function Stop-Film {
    Write-Event "end"; Start-Sleep -Milliseconds 800
    $script:film.StandardInput.Write("q"); if (-not $script:film.WaitForExit(30000)) { $script:film.Kill() }
    $script:log.Dispose(); $script:log = $null
}
function Save-Screen([string]$Name) {
    $picture = New-Object Drawing.Bitmap 1920, 1080; $drawing = [Drawing.Graphics]::FromImage($picture)
    $drawing.CopyFromScreen(0, 0, 0, 0, $picture.Size); $drawing.Dispose(); $picture.Save("$output\$Name.png"); $picture.Dispose()
}
# One scene. A scene that fails leaves a picture and does not stop the others.
function Scene([string]$Name, [scriptblock]$Action) {
    Start-Film $Name
    try { & $Action; Write-Host "Scene $Name done" }
    catch { Write-Host "::warning::Scene ${Name}: $_ $($_.ScriptStackTrace -replace '\s+', ' ')"; Save-Screen "error-$Name" }
    finally { Stop-Film }
}

# Dark taskbar, empty desktop, calm background.
$theme = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"
foreach ($name in "SystemUsesLightTheme", "AppsUseLightTheme") { New-ItemProperty -Path $theme -Name $name -Value 0 -PropertyType DWord -Force | Out-Null }
$advanced = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced"
foreach ($entry in @{ IconsOnly = 0; HideFileExt = 0; ShowTaskViewButton = 0; TaskbarMn = 0 }.GetEnumerator()) { New-ItemProperty -Path $advanced -Name $entry.Key -Value $entry.Value -PropertyType DWord -Force | Out-Null }
New-ItemProperty -Path "HKCU:\Software\Microsoft\Windows\CurrentVersion\Search" -Name SearchboxTaskbarMode -Value 0 -PropertyType DWord -Force -ErrorAction SilentlyContinue | Out-Null
Get-ChildItem -LiteralPath ([Environment]::GetFolderPath("Desktop")), "$env:PUBLIC\Desktop" -Force -ErrorAction SilentlyContinue | Where-Object Name -ne "desktop.ini" | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue
Get-ChildItem -LiteralPath ([Environment]::GetFolderPath("MyDocuments")) -Directory -ErrorAction SilentlyContinue | Where-Object Name -like "Visual Studio*" | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue
$wallpaper = Join-Path $env:TEMP "film-wallpaper.png"
$bitmap = New-Object Drawing.Bitmap 1920, 1080; $graphics = [Drawing.Graphics]::FromImage($bitmap)
$brush = New-Object Drawing.Drawing2D.LinearGradientBrush $screen, ([Drawing.ColorTranslator]::FromHtml("#3C6E8F")), ([Drawing.ColorTranslator]::FromHtml("#1B2440")), 55
$graphics.FillRectangle($brush, $screen); $graphics.Dispose(); $bitmap.Save($wallpaper, [Drawing.Imaging.ImageFormat]::Png)
Stop-Process -Name explorer -Force; Start-Sleep 4
if (-not (Get-Process explorer -ErrorAction SilentlyContinue)) { Start-Process explorer; Start-Sleep 4 }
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
# Fresh runners sometimes show a message about the paging file, and closing it opens "Performance Options".
function Close-Foreign {
    foreach ($i in 1..5) {
        $own = @(Get-Process DesktopPlus -ErrorAction SilentlyContinue | ForEach-Object Id)
        $foreign = [Guide]::Windows() | Where-Object { ($_.Class -eq "#32770" -and $_.Process -notin $own) -or $_.Class -eq "CabinetWClass" }
        if (-not $foreign) { return }
        $foreign | ForEach-Object { Write-Host "Closing '$($_.Text)'"; [void][Guide]::PostMessage($_.Handle, 0x10, [IntPtr]::Zero, [IntPtr]::Zero) }
        Start-Sleep -Milliseconds 800
    }
}
Close-Foreign
(New-Object -ComObject Shell.Application).MinimizeAll(); Start-Sleep 1

# The console of the runner would show up in the taskbar.
[Guide]::Windows() | Where-Object Class -eq "CASCADIA_HOSTING_WINDOW_CLASS" | ForEach-Object { [void][Guide]::ShowWindow($_.Handle, 0) }

# The runner writes its Windows edition into the corner. The edit removes it with these two pictures.
Save-Screen "desktop"; Copy-Item -LiteralPath $wallpaper -Destination "$output\wallpaper.png"

Start-Process -FilePath (Resolve-Path $Installer).Path -ArgumentList "/VERYSILENT", "/SUPPRESSMSGBOXES", "/CURRENTUSER", "/LANG=english", "/NORESTART" -Wait
$program = "$env:LOCALAPPDATA\Programs\DesktopPlus\DesktopPlus.exe"
$settingsFile = "$env:APPDATA\DesktopPlus\Native\settings.json"
function New-Panel([string]$Title, [int]$Left, [int]$Top, [int]$Width, [int]$Height, [hashtable]$More = @{}) {
    @{ PanelTitle = $Title; FolderPath = "$samples\$Title"; DefaultFolderPath = "$samples\$Title"; Left = $Left; Top = $Top; Width = $Width; Height = $Height } + $More
}
# Starts the program with the given panels. Without panels it shows the introduction.
function Start-Program([object[]]$Panels = @(), [hashtable]$More = @{}) {
    Get-Process DesktopPlus -ErrorAction SilentlyContinue | Stop-Process -Force; Start-Sleep 1
    [void](New-Item -ItemType Directory -Force -Path (Split-Path $settingsFile))
    [IO.File]::WriteAllText($settingsFile, ((@{ Language = "en"; CloseBehavior = "Minimize"; Windows = @($Panels) } + $More) | ConvertTo-Json -Depth 10))
    [void](Start-Process -FilePath $program)
    $script:main = (Wait-For { Find-Window "DesktopPlus M" "DesktopPlus.Rust.Window" } "main window" 30).Handle
    Pause-Step 1500
}
function Show-Main([int]$X = 410, [int]$Y = 130, [int]$Width = 1100, [int]$Height = 760) {
    [void][Guide]::ShowWindow($main, 5); [void][Guide]::SetWindowPos($main, [IntPtr]::Zero, $X, $Y, $Width, $Height, 0x40); [void][Guide]::SetForegroundWindow($main); Pause-Step 900
}
function Hide-Main { [void][Guide]::ShowWindow($main, 0); Pause-Step }
function Get-Panel([string]$Title) { (Wait-For { Find-Window $Title "DesktopPlus.Rust.Window" } "panel $Title").Handle }
# Buttons in the bar of a panel: up, fold, hide.
function Get-Part([IntPtr]$Panel, [string]$Part) {
    $r = [Guide]::Bounds($Panel)
    switch ($Part) {
        "up" { New-Rect ($r.Left + 8) ($r.Top + 10) ($r.Left + 38) ($r.Top + 38) }
        "fold" { New-Rect ($r.Right - 70) ($r.Top + 10) ($r.Right - 40) ($r.Top + 38) }
        "hide" { New-Rect ($r.Right - 38) ($r.Top + 10) ($r.Right - 8) ($r.Top + 38) }
        "bar" { New-Rect ($r.Left + 100) ($r.Top + 10) ($r.Right - 100) ($r.Top + 38) }
        "corner" { New-Rect ($r.Right - 16) ($r.Bottom - 16) ($r.Right - 2) ($r.Bottom - 2) }
    }
}
# Moves to a menu entry and clicks it.
function Pick([int]$Command, [int]$Milliseconds = 500) { $menu = Get-Menu; Pause-Step 400; Tap ([Guide]::MenuItem($menu, $Command)) $Milliseconds; Pause-Step 500 }
function Right-Press { Write-Event "down"; [Guide]::mouse_event(8, 0, 0, 0, [IntPtr]::Zero); Start-Sleep -Milliseconds 80; [Guide]::mouse_event(16, 0, 0, 0, [IntPtr]::Zero); Write-Event "up" }
function Double-Press { Press; Start-Sleep -Milliseconds 60; Press }
function Nav([int]$Id) { Get-Item $main $Id }
# The field that belongs to a caption. Captions have the number of their field plus 1000.
function Get-Field([IntPtr]$Page, [string]$Caption) {
    $label = [Guide]::Children($Page) | Where-Object { $_.Text -like $Caption } | Select-Object -First 1
    if (-not $label) { throw "No field '$Caption' in: $(([Guide]::Children($Page) | Where-Object Text | ForEach-Object { "$($_.Id)=$($_.Text)" }) -join '; ')" }
    $field = [Guide]::Children($Page) | Where-Object { $_.Id -eq $label.Id - 1000 } | Select-Object -First 1
    if ($field) { $field.Handle } else { $label.Handle }
}
# Opens a list, moves down (or up) by steps and takes the entry.
function Choose([IntPtr]$Field, [int]$Steps) {
    Tap $Field 500; Pause-Step 500
    $key = if ($Steps -lt 0) { 0x26 } else { 0x28 }
    foreach ($i in 1..[Math]::Abs($Steps)) { Send-Key $key; Pause-Step 180 }
    Pause-Step 300; Send-Key 0x0D; Pause-Step 400
}
function Write-Field([IntPtr]$Field, [string]$Text, [int]$Milliseconds = 45) { Tap $Field 500; Pause-Step 200; [Windows.Forms.SendKeys]::SendWait("^a"); Type-Text $Text $Milliseconds }
function Open-Settings([IntPtr]$Panel, [string]$Page = "") {
    [void][Guide]::PostMessage($Panel, 0x111, [IntPtr]218, [IntPtr]::Zero)
    $dialog = Get-Dialog "Panel settings"
    if ($Page) { Tap (Find-Child $dialog $Page) 500; Pause-Step 500 }
    $dialog
}
function Show-Controls([string]$Name, [IntPtr]$Window) { Write-Host "Scene controls ${Name}: $(([Guide]::Children($Window) | Where-Object Text | ForEach-Object { "$($_.Id)=$($_.Text)" }) -join '; ')" }
function Get-Menu { Pause-Step 400; (Wait-For { [Guide]::Windows() | Where-Object Class -eq "#32768" | Select-Object -Last 1 } "menu").Handle }
function Get-Dialog([string]$Title) { $d = (Wait-For { Find-Window $Title | Where-Object { $_.Handle -ne $main } } "dialog $Title").Handle; Pause-Step 900; $d }
# The settings of a panel on the left, high enough for all fields. The panel stays visible on the right.
function Open-Left([IntPtr]$Panel, [string]$Page = "") {
    [void][Guide]::PostMessage($Panel, 0x111, [IntPtr]218, [IntPtr]::Zero)
    $dialog = Get-Dialog "Panel settings"; [void][Guide]::SetWindowPos($dialog, [IntPtr]::Zero, 60, 110, 880, 860, 0x14); Pause-Step 400
    if ($Page -and $Page -ne "General") { Tap (Find-Child $dialog $Page) 400; Pause-Step 400 }
    Mark "dialog" $dialog; Mark "panel" $Panel; Write-Event "open"; $dialog
}
function Close-Saved([IntPtr]$Dialog) { Tap (Get-Item $Dialog 1) 450; Write-Event "saved"; Pause-Step 1300 }
# Goes through all entries of a list: choose, save, look at the panel, open again.
function Try-Each([IntPtr]$Panel, [string]$Page, [string]$Caption, [int[]]$Steps, [scriptblock]$After = {}) {
    foreach ($step in $Steps) { $d = Open-Left $Panel $Page; Choose (Get-Field $d $Caption) $step; Close-Saved $d; & $After }
}
function Row([IntPtr]$Panel, [int]$Number, [int]$X = 130) { $r = [Guide]::Bounds($Panel); New-Rect ($r.Left + $X - 4) ($r.Top + 72 + 37 * $Number) ($r.Left + $X + 4) ($r.Top + 80 + 37 * $Number) }
function Right-Tap($Target, [int]$Milliseconds = 600) { Point $Target $Milliseconds; Pause-Step 200; Right-Press }
function Free-Spot([IntPtr]$Panel) { $r = [Guide]::Bounds($Panel); New-Rect ($r.Left + 320) ($r.Bottom - 50) ($r.Left + 340) ($r.Bottom - 40) }
function Show-Menu([string]$Name) { $menu = Get-Menu; Write-Host "Scene menu ${Name}: $(foreach ($id in 200..260) { try { [void][Guide]::MenuItem($menu, $id); $id } catch { } })"; $menu }
