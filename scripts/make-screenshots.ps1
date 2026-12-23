# Creates the documentation screenshots with invented sample files.
# Runs isolated from the user's settings. Intended for the Screenshots workflow.
param(
    [Parameter(Mandatory = $true)][string]$Executable,
    [ValidateSet("de", "en")][string]$Language = "de",
    [string]$OutputDirectory = "artifacts\screenshots"
)
$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Drawing, System.Windows.Forms
$Executable = (Resolve-Path -LiteralPath $Executable).Path
$output = Join-Path (New-Item -ItemType Directory -Force -Path $OutputDirectory).FullName $Language
New-Item -ItemType Directory -Force -Path $output | Out-Null
$root = Join-Path $env:SystemDrive "DesktopPlus-Demo"
if (Test-Path -LiteralPath $root) { throw "The sample folder $root already exists." }

$text = if ($Language -eq "de") {
    @{ Documents = "Dokumente"; Projects = "Projekte"; Photos = "Fotos"; Favorites = "Favoriten"; Downloads = "Downloads"
       DocumentFiles = @("Haushaltsplan 2027.xlsx", "Reiseplan Norwegen.docx", "Einkaufsliste.txt", "Garantie Waschmaschine.pdf", "Rezept Apfelkuchen.docx", "Vereinsfest Ablauf.pptx")
       ProjectFiles = @("Gartenhaus Skizze.pdf", "Materialliste.xlsx"); ProjectFolders = @("Gartenhaus", "Modellbahn")
       DownloadFiles = @("Bedienungsanleitung.pdf", "Musterfirma Logo.zip", "Podcast Folge 12.mp3", "Urlaubsvideo.mp4") }
} else {
    @{ Documents = "Documents"; Projects = "Projects"; Photos = "Photos"; Favorites = "Favorites"; Downloads = "Downloads"
       DocumentFiles = @("Household budget 2027.xlsx", "Norway travel plan.docx", "Shopping list.txt", "Washing machine warranty.pdf", "Apple pie recipe.docx", "Club party schedule.pptx")
       ProjectFiles = @("Garden shed sketch.pdf", "Material list.xlsx"); ProjectFolders = @("Garden shed", "Model railway")
       DownloadFiles = @("User manual.pdf", "Sample company logo.zip", "Podcast episode 12.mp3", "Holiday video.mp4") }
}
function New-Folder([string]$Name) { (New-Item -ItemType Directory -Force -Path (Join-Path $root $Name)).FullName }
function New-Files([string]$Folder, [string[]]$Names) {
    $size = 18000
    foreach ($name in $Names) {
        $size = [int]($size * 1.9)
        [IO.File]::WriteAllBytes((Join-Path $Folder $name), (New-Object byte[] $size))
    }
}
$documents = New-Folder $text.Documents
$projects = New-Folder $text.Projects
$photos = New-Folder $text.Photos
$downloads = New-Folder $text.Downloads
New-Files $documents $text.DocumentFiles
New-Files $projects $text.ProjectFiles
New-Files $downloads $text.DownloadFiles
foreach ($name in $text.ProjectFolders) { [void](New-Item -ItemType Directory -Path (Join-Path $projects $name)) }

function New-Gradient([int]$Width, [int]$Height, [string]$From, [string]$To) {
    $bitmap = New-Object Drawing.Bitmap $Width, $Height
    $graphics = [Drawing.Graphics]::FromImage($bitmap)
    $area = New-Object Drawing.Rectangle 0, 0, $Width, $Height
    $brush = New-Object Drawing.Drawing2D.LinearGradientBrush $area, ([Drawing.ColorTranslator]::FromHtml($From)), ([Drawing.ColorTranslator]::FromHtml($To)), 55
    $graphics.FillRectangle($brush, $area)
    $brush.Dispose(); $graphics.Dispose()
    return $bitmap
}
$number = 1
foreach ($colors in @(@("#F6B65C", "#C4483C"), @("#7FD1E0", "#1F5F8B"), @("#A8D97F", "#2F6B45"), @("#D7B3F0", "#5B3E96"), @("#FBE3A1", "#D98B2B"), @("#9FB8D8", "#33415C"))) {
    $picture = New-Gradient 640 480 $colors[0] $colors[1]
    $graphics = [Drawing.Graphics]::FromImage($picture)
    $graphics.SmoothingMode = "AntiAlias"
    $graphics.FillEllipse([Drawing.Brushes]::White, 430, 60, 90, 90)
    $points = [Drawing.Point[]]@((New-Object Drawing.Point 0, 480), (New-Object Drawing.Point 190, 210), (New-Object Drawing.Point 330, 380), (New-Object Drawing.Point 460, 270), (New-Object Drawing.Point 640, 480))
    $hill = New-Object Drawing.SolidBrush ([Drawing.Color]::FromArgb(110, 20, 30, 50))
    $graphics.FillPolygon($hill, $points)
    $picture.Save((Join-Path $photos ("{0} {1:00}.png" -f $text.Photos, $number)), [Drawing.Imaging.ImageFormat]::Png)
    $hill.Dispose(); $graphics.Dispose(); $picture.Dispose(); $number++
}

$settings = @{
    Language = $Language; CloseBehavior = "Exit"; StartWithWindows = $false; AutoCheckUpdates = $false
    Windows = @(
        @{ PanelTitle = $text.Documents; FolderPath = $documents; DefaultFolderPath = $documents; Left = 40; Top = 40; Width = 700; Height = 400; Tabs = @(
            @{ TabName = $text.Documents; FolderPath = $documents; DefaultFolderPath = $documents; ViewMode = "details" },
            @{ TabName = $text.Projects; FolderPath = $projects; DefaultFolderPath = $projects; ViewMode = "details" }
        ) },
        @{ PanelTitle = $text.Photos; FolderPath = $photos; DefaultFolderPath = $photos; Left = 780; Top = 40; Width = 780; Height = 480; ViewMode = "photos" },
        @{ PanelTitle = $text.Downloads; FolderPath = $downloads; DefaultFolderPath = $downloads; Left = 40; Top = 480; Width = 700; Height = 300; ViewMode = "icons" },
        @{ PanelTitle = $text.Favorites; PanelType = "List"; PinnedItems = @($projects, (Join-Path $documents $text.DocumentFiles[0]), (Join-Path $photos ("{0} 02.png" -f $text.Photos))); ViewMode = "icons"; Left = 780; Top = 560; Width = 780; Height = 220 }
    )
}
$settingsFile = Join-Path $root "settings.json"
$settings | ConvertTo-Json -Depth 10 | Set-Content -LiteralPath $settingsFile -Encoding UTF8

if (-not ("DesktopPlusDemo" -as [type])) {
    Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Text;
using System.Runtime.InteropServices;
public static class DesktopPlusDemo {
    delegate bool EnumProc(IntPtr window, IntPtr data);
    [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc callback, IntPtr data);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr window, out uint process);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetWindowText(IntPtr window, StringBuilder text, int length);
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr window, int command);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
    [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr window, IntPtr after, int x, int y, int width, int height, uint flags);
    [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr window, uint message, IntPtr w, IntPtr l);
    [DllImport("user32.dll")] public static extern IntPtr GetDlgItem(IntPtr window, int id);
    [DllImport("dwmapi.dll")] public static extern int DwmFlush();
    public static Dictionary<string, IntPtr> Windows(int process) {
        var result = new Dictionary<string, IntPtr>();
        EnumWindows((window, data) => { uint owner; GetWindowThreadProcessId(window, out owner);
            if (owner == process) { var text = new StringBuilder(512); GetWindowText(window, text, text.Capacity); if (text.Length > 0) result[text.ToString()] = window; }
            return true;
        }, IntPtr.Zero);
        return result;
    }
}
'@
}
[void][DesktopPlusDemo]::SetProcessDPIAware()
$screen = [Windows.Forms.Screen]::PrimaryScreen.Bounds
Write-Host "Screen: $($screen.Width) x $($screen.Height)"
if ($screen.Width -lt 1600 -or $screen.Height -lt 820) { throw "The screenshots need at least 1600 x 820 pixels." }

function Wait-Pumping([int]$Milliseconds) {
    $timer = [Diagnostics.Stopwatch]::StartNew()
    while ($timer.ElapsedMilliseconds -lt $Milliseconds) { [Windows.Forms.Application]::DoEvents(); Start-Sleep -Milliseconds 20 }
}
function Save-Area([string]$Name, [int]$Left, [int]$Top, [int]$Width, [int]$Height) {
    [void][DesktopPlusDemo]::DwmFlush()
    $bitmap = New-Object Drawing.Bitmap $Width, $Height
    $graphics = [Drawing.Graphics]::FromImage($bitmap)
    $graphics.CopyFromScreen($Left, $Top, 0, 0, $bitmap.Size)
    $bitmap.Save((Join-Path $output $Name), [Drawing.Imaging.ImageFormat]::Png)
    $graphics.Dispose(); $bitmap.Dispose()
}
$topmost = [IntPtr](-1)
$background = New-Object Windows.Forms.Form
$background.FormBorderStyle = "None"; $background.StartPosition = "Manual"; $background.ShowInTaskbar = $false
$background.Bounds = $screen
$background.BackgroundImage = New-Gradient $screen.Width $screen.Height "#3C6E8F" "#1B2440"
$background.TopMost = $true
$process = $null
try {
    $background.Show()
    [void][DesktopPlusDemo]::SetCursorPos($screen.Right - 1, $screen.Bottom - 1)
    $process = Start-Process -FilePath $Executable -PassThru -ArgumentList @("--settings", ('"' + $settingsFile + '"'), "--smoke-test", ('"' + (Join-Path $root "report.json") + '"'))
    $timer = [Diagnostics.Stopwatch]::StartNew()
    do {
        Wait-Pumping 200
        $windows = [DesktopPlusDemo]::Windows($process.Id)
        if ($timer.ElapsedMilliseconds -gt 10000) { throw "DesktopPlus did not open all sample panels: $($windows.Keys -join ', ')" }
    } until ($windows.ContainsKey("DesktopPlus M") -and $windows.ContainsKey($text.Documents) -and $windows.ContainsKey($text.Photos) -and $windows.ContainsKey($text.Downloads) -and $windows.ContainsKey($text.Favorites))
    $main = $windows["DesktopPlus M"]
    [void][DesktopPlusDemo]::ShowWindow($main, 0)
    foreach ($name in $text.Documents, $text.Photos, $text.Downloads, $text.Favorites) {
        [void][DesktopPlusDemo]::SetWindowPos($windows[$name], $topmost, 0, 0, 0, 0, 0x53)
    }
    Wait-Pumping 6000
    Save-Area "01-desktop.png" 0 0 1600 820
    foreach ($name in $text.Documents, $text.Photos, $text.Downloads, $text.Favorites) { [void][DesktopPlusDemo]::ShowWindow($windows[$name], 0) }
    [void][DesktopPlusDemo]::SetWindowPos($main, $topmost, 200, 40, 1200, 740, 0x50)
    # Command identifiers from native/desktopplus-app/src/ui.rs.
    foreach ($page in @(@(244, "02-overview.png"), @(229, "03-design.png"), @(228, "04-sort-rules.png"))) {
        [void][DesktopPlusDemo]::PostMessage($main, 0x111, [IntPtr]$page[0], [IntPtr]::Zero)
        Wait-Pumping 2200
        Save-Area $page[1] 200 40 1200 740
    }
    # The introduction suggests the personal folders, so it needs sample files there.
    if ($env:GITHUB_ACTIONS -eq "true") {
        Stop-Process -Id $process.Id -Force; $process.WaitForExit()
        $personal = [Environment]::GetFolderPath("MyDocuments")
        Get-ChildItem -LiteralPath $personal -Force | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue
        New-Files $personal $text.DocumentFiles
        $introduction = Join-Path $root "introduction"
        New-Item -ItemType Directory -Path $introduction | Out-Null
        $introductionSettings = Join-Path $introduction "settings.json"
        @{ Language = $Language; CloseBehavior = "Exit"; Windows = @() } | ConvertTo-Json | Set-Content -LiteralPath $introductionSettings -Encoding UTF8
        $process = Start-Process -FilePath $Executable -PassThru -ArgumentList @("--settings", ('"' + $introductionSettings + '"'), "--smoke-test", ('"' + (Join-Path $root "introduction.json") + '"'))
        Wait-Pumping 2500
        $main = [DesktopPlusDemo]::Windows($process.Id)["DesktopPlus M"]
        [void][DesktopPlusDemo]::SetWindowPos($main, $topmost, 60, 50, 1020, 720, 0x50)
        Wait-Pumping 1500
        # Child identifiers from native/desktopplus-app/src/ui/introduction.rs.
        $page = [DesktopPlusDemo]::GetDlgItem($main, 1152)
        if ($page -eq [IntPtr]::Zero) { throw "The introduction did not open." }
        Save-Area "05-first-panel-choose.png" 40 30 1060 760
        [void][DesktopPlusDemo]::PostMessage($page, 0x111, [IntPtr]510, [IntPtr]::Zero)
        Wait-Pumping 2500
        $panel = [DesktopPlusDemo]::Windows($process.Id)[$text.Documents]
        if (-not $panel) { throw "The introduction did not create the panel." }
        # Move the panel like a user: new position, then the end of the move.
        [void][DesktopPlusDemo]::SetWindowPos($panel, $topmost, 1120, 150, 0, 0, 0x51)
        [void][DesktopPlusDemo]::PostMessage($panel, 0x232, [IntPtr]::Zero, [IntPtr]::Zero)
        Wait-Pumping 2000
        Save-Area "06-first-panel-try.png" 40 30 1560 760
        [void][DesktopPlusDemo]::PostMessage($page, 0x111, [IntPtr]502, [IntPtr]::Zero)
        Wait-Pumping 1500
        Save-Area "07-first-panel-done.png" 40 30 1560 760

        # The assistant, opened from the introduction of a new empty workspace.
        Stop-Process -Id $process.Id -Force; $process.WaitForExit()
        $loaded = Join-Path $env:USERPROFILE "Downloads"
        New-Item -ItemType Directory -Force -Path $loaded | Out-Null
        Get-ChildItem -LiteralPath $loaded -Force | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue
        New-Files $loaded $text.DownloadFiles
        $assistant = Join-Path $root "assistant"
        New-Item -ItemType Directory -Path $assistant | Out-Null
        $assistantSettings = Join-Path $assistant "settings.json"
        @{ Language = $Language; CloseBehavior = "Exit"; Windows = @() } | ConvertTo-Json | Set-Content -LiteralPath $assistantSettings -Encoding UTF8
        $process = Start-Process -FilePath $Executable -PassThru -ArgumentList @("--settings", ('"' + $assistantSettings + '"'), "--smoke-test", ('"' + (Join-Path $root "assistant.json") + '"'))
        Wait-Pumping 2500
        $main = [DesktopPlusDemo]::Windows($process.Id)["DesktopPlus M"]
        [void][DesktopPlusDemo]::SetWindowPos($main, $topmost, 60, 50, 1020, 720, 0x50)
        Wait-Pumping 800
        [void][DesktopPlusDemo]::PostMessage([DesktopPlusDemo]::GetDlgItem($main, 1152), 0x111, [IntPtr]506, [IntPtr]::Zero)
        Wait-Pumping 1200
        # Child identifiers from native/desktopplus-app/src/ui/assistant.rs.
        $page = [DesktopPlusDemo]::GetDlgItem($main, 1153)
        if ($page -eq [IntPtr]::Zero) { throw "The assistant did not open." }
        Save-Area "08-assistant-folders.png" 40 30 1060 760
        foreach ($step in 2..6) {
            [void][DesktopPlusDemo]::PostMessage($page, 0x111, [IntPtr]641, [IntPtr]::Zero)
            Wait-Pumping 700
            if ($step -eq 4) { Save-Area "09-assistant-tidy.png" 40 30 1060 760 }
            if ($step -eq 6) { Save-Area "10-assistant-summary.png" 40 30 1060 760 }
        }
        [void][DesktopPlusDemo]::PostMessage($page, 0x111, [IntPtr]641, [IntPtr]::Zero)
        Wait-Pumping 1500
        $windows = [DesktopPlusDemo]::Windows($process.Id)
        foreach ($name in $text.Documents, $text.Downloads) {
            if (-not $windows.ContainsKey($name)) { throw "The assistant did not create the panel $name." }
            [void][DesktopPlusDemo]::SetWindowPos($windows[$name], $topmost, 0, 0, 0, 0, 0x53)
        }
        Wait-Pumping 2500
        Save-Area "11-assistant-done.png" 0 0 $screen.Width 820
        [void][DesktopPlusDemo]::PostMessage($page, 0x111, [IntPtr]640, [IntPtr]::Zero)
        Wait-Pumping 1000
        Save-Area "12-assistant-menu.png" 40 30 1060 760
    }
} finally {
    if ($process -and -not $process.HasExited) { Stop-Process -Id $process.Id -Force; $process.WaitForExit() }
    $background.Close(); $background.Dispose()
    Remove-Item -LiteralPath $root -Recurse -Force -ErrorAction SilentlyContinue
}
Get-ChildItem $output | ForEach-Object { Write-Host "$($_.Name) $($_.Length)" }
