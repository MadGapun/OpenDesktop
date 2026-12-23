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
       DownloadFiles = @("Bedienungsanleitung.pdf", "Musterfirma Logo.zip", "Podcast Folge 12.mp3", "Urlaubsvideo.mp4")
       Programs = "Programme"; Papers = "Unterlagen"
       ProgramLinks = @("Editor", "Rechner", "Paint", "Zeichentabelle", "Bildschirmlupe", "Bildschirmtastatur", "Fernzugriff", "Aufgabenplaner", "Systeminfo", "Farben") }
} else {
    @{ Documents = "Documents"; Projects = "Projects"; Photos = "Photos"; Favorites = "Favorites"; Downloads = "Downloads"
       DocumentFiles = @("Household budget 2027.xlsx", "Norway travel plan.docx", "Shopping list.txt", "Washing machine warranty.pdf", "Apple pie recipe.docx", "Club party schedule.pptx")
       ProjectFiles = @("Garden shed sketch.pdf", "Material list.xlsx"); ProjectFolders = @("Garden shed", "Model railway")
       DownloadFiles = @("User manual.pdf", "Sample company logo.zip", "Podcast episode 12.mp3", "Holiday video.mp4")
       Programs = "Programs"; Papers = "Papers"
       ProgramLinks = @("Notepad", "Calculator", "Paint", "Character map", "Magnifier", "Screen keyboard", "Remote access", "Task planner", "System info", "Colors") }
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
    [DllImport("user32.dll", EntryPoint="SendMessageW")] public static extern IntPtr Send(IntPtr window, uint message, IntPtr w, IntPtr l);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern bool SystemParametersInfo(uint action, uint value, string path, uint flags);
    public static bool Wallpaper(string path) { return SystemParametersInfo(20, 0, path, 3); }
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern IntPtr FindWindowEx(IntPtr parent, IntPtr after, string kind, string title);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetClassName(IntPtr window, StringBuilder text, int length);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr window);
    public static int CloseDialogs() {
        int count = 0;
        EnumWindows((window, data) => { var name = new StringBuilder(64); GetClassName(window, name, 64); if (IsWindowVisible(window) && name.ToString() == "#32770") { count++; PostMessage(window, 0x10, IntPtr.Zero, IntPtr.Zero); } return true; }, IntPtr.Zero);
        return count;
    }
    // The list with the icons on the desktop belongs to Progman or to a WorkerW.
    public static IntPtr DesktopIcons() {
        var result = IntPtr.Zero;
        EnumWindows((window, data) => { var view = FindWindowEx(window, IntPtr.Zero, "SHELLDLL_DefView", null); if (view == IntPtr.Zero) return true; result = FindWindowEx(view, IntPtr.Zero, "SysListView32", null); return false; }, IntPtr.Zero);
        return result;
    }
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

        # Background pictures, one per panel.
        Stop-Process -Id $process.Id -Force; $process.WaitForExit()
        function Start-Demo([string]$Name, [object[]]$Panels) {
            $folder = (New-Item -ItemType Directory -Path (Join-Path $root $Name)).FullName
            $file = Join-Path $folder "settings.json"
            @{ Language = $Language; CloseBehavior = "Exit"; Windows = $Panels } | ConvertTo-Json -Depth 10 | Set-Content -LiteralPath $file -Encoding UTF8
            $script:process = Start-Process -FilePath $Executable -PassThru -ArgumentList @("--settings", ('"' + $file + '"'), "--smoke-test", ('"' + (Join-Path $folder "report.json") + '"'))
            $timer = [Diagnostics.Stopwatch]::StartNew()
            do {
                Wait-Pumping 200
                $found = [DesktopPlusDemo]::Windows($script:process.Id)
                if ($timer.ElapsedMilliseconds -gt 10000) { throw "Missing panels: $($found.Keys -join ', ')" }
            } until ($found.ContainsKey("DesktopPlus M") -and -not ($Panels | Where-Object { -not $found.ContainsKey($_.PanelTitle) }))
            [void][DesktopPlusDemo]::ShowWindow($found["DesktopPlus M"], 0)
            foreach ($panel in $Panels) { [void][DesktopPlusDemo]::SetWindowPos($found[$panel.PanelTitle], $topmost, 0, 0, 0, 0, 0x53) }
            Wait-Pumping 5000
            $found
        }
        function Get-Landscape([int]$Number, [int]$Dim) {
            @{ Path = (Join-Path $photos ("{0} {1:00}.png" -f $text.Photos, $Number)); Mode = "section"; Dim = $Dim; Zoom = 100; Left = 50; Top = 60 }
        }
        $found = Start-Demo "pictures" @(
            @{ PanelTitle = $text.Documents; FolderPath = $documents; DefaultFolderPath = $documents; ViewMode = "details"; Left = 40; Top = 40; Width = 700; Height = 400; BackgroundPicture = (Get-Landscape 2 45) },
            @{ PanelTitle = $text.Downloads; FolderPath = $downloads; DefaultFolderPath = $downloads; ViewMode = "icons"; Left = 780; Top = 40; Width = 780; Height = 400; BackgroundPicture = (Get-Landscape 4 40) },
            @{ PanelTitle = $text.Projects; FolderPath = $projects; DefaultFolderPath = $projects; ViewMode = "icons"; Left = 40; Top = 480; Width = 700; Height = 300; BackgroundPicture = (Get-Landscape 3 40) },
            @{ PanelTitle = $text.Favorites; PanelType = "List"; PinnedItems = @($projects, (Join-Path $documents $text.DocumentFiles[0])); ViewMode = "icons"; Left = 780; Top = 480; Width = 780; Height = 300; BackgroundPicture = (Get-Landscape 1 40) })
        Save-Area "13-pictures.png" 0 0 1600 820
        foreach ($name in $text.Documents, $text.Downloads, $text.Projects, $text.Favorites) { [void][DesktopPlusDemo]::ShowWindow($found[$name], 0) }
        $main = $found["DesktopPlus M"]
        [void][DesktopPlusDemo]::SetWindowPos($main, $topmost, 200, 20, 1200, 800, 0x50)
        [void][DesktopPlusDemo]::PostMessage($main, 0x111, [IntPtr]229, [IntPtr]::Zero)
        Wait-Pumping 1500
        # Child identifiers from native/desktopplus-app/src/ui/design.rs: choose the first panel.
        $page = [DesktopPlusDemo]::GetDlgItem($main, 1129)
        $scope = [DesktopPlusDemo]::GetDlgItem($page, 810)
        [void][DesktopPlusDemo]::Send($scope, 0x14E, [IntPtr]1, [IntPtr]::Zero)
        [void][DesktopPlusDemo]::PostMessage($page, 0x111, [IntPtr](0x10000 + 810), $scope)
        Wait-Pumping 2500
        Save-Area "14-design-picture.png" 200 20 1200 800
        Stop-Process -Id $process.Id -Force; $process.WaitForExit()

        # A full desktop, and the same items in four pinned lists. They leave the desktop when they are dragged there.
        $wallpaper = Join-Path $root "wallpaper.png"
        $background.BackgroundImage.Save($wallpaper, [Drawing.Imaging.ImageFormat]::Png)
        [void][DesktopPlusDemo]::Wallpaper($wallpaper)
        $desktop = [Environment]::GetFolderPath("Desktop")
        $kept = Join-Path $env:LOCALAPPDATA "DesktopPlus\AutoSortStorage\.DesktopItems"
        New-Item -ItemType Directory -Force -Path $kept | Out-Null
        Get-ChildItem -LiteralPath $desktop, "$env:PUBLIC\Desktop", $kept -Force -ErrorAction SilentlyContinue | Where-Object Name -ne "desktop.ini" | Remove-Item -Recurse -Force
        $programs = "notepad.exe", "calc.exe", "mspaint.exe", "charmap.exe", "magnify.exe", "osk.exe", "mstsc.exe", "taskschd.msc", "msinfo32.exe", "colorcpl.exe"
        $shell = New-Object -ComObject WScript.Shell
        $links = foreach ($i in 0..($programs.Count - 1)) {
            $target = Join-Path $env:WINDIR "System32\$($programs[$i])"
            if (-not (Test-Path -LiteralPath $target)) { Write-Host "Skipping $target"; continue }
            $link = $shell.CreateShortcut((Join-Path $desktop "$($text.ProgramLinks[$i]).lnk")); $link.TargetPath = $target; $link.Save()
            "$($text.ProgramLinks[$i]).lnk"
        }
        $papers = @($text.DocumentFiles) + $text.ProjectFiles + $text.DownloadFiles
        New-Files $desktop $papers
        $pictures = @(Get-ChildItem -LiteralPath $photos | ForEach-Object Name)
        Copy-Item -Path (Join-Path $photos "*") -Destination $desktop
        foreach ($name in $text.ProjectFolders) { [void](New-Item -ItemType Directory -Path (Join-Path $desktop $name)) }
        # Its name would be English in both languages.
        $hidden = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\HideDesktopIcons\NewStartPanel"
        New-Item -Path $hidden -Force | Out-Null
        New-ItemProperty -Path $hidden -Name "{645FF040-5081-101B-9F08-00AA002F954E}" -Value 1 -PropertyType DWord -Force | Out-Null
        Stop-Process -Name explorer -Force -ErrorAction SilentlyContinue
        Wait-Pumping 8000
        # Fresh runners show a message about the paging file, and closing it opens another window.
        foreach ($i in 1..5) { if (-not [DesktopPlusDemo]::CloseDialogs()) { break }; Wait-Pumping 800 }
        (New-Object -ComObject Shell.Application).MinimizeAll()
        $background.Hide()
        Wait-Pumping 4000
        $icons = [DesktopPlusDemo]::DesktopIcons()
        $random = New-Object Random 7
        $places = foreach ($x in 0..12) { foreach ($y in 0..6) { ,@((20 + $x * 118), (12 + $y * 112)) } }
        $places = @($places | Sort-Object { $random.Next() })
        $count = [int][DesktopPlusDemo]::Send($icons, 0x1004, [IntPtr]::Zero, [IntPtr]::Zero)
        Write-Host "Icons on the desktop: $count"
        foreach ($i in 0..($count - 1)) { [void][DesktopPlusDemo]::Send($icons, 0x100F, [IntPtr]$i, [IntPtr]($places[$i][0] + 65536 * $places[$i][1])) }
        Wait-Pumping 2500
        Save-Area "15-desktop-before.png" 0 0 1600 820

        # The assistant offers these icons. Nothing is moved, because the summary is never confirmed.
        $found = Start-Demo "icons" @(,@{ PanelTitle = $text.Downloads; FolderPath = $downloads; DefaultFolderPath = $downloads; Left = 1200; Top = 40; Width = 380; Height = 300 })
        [void][DesktopPlusDemo]::ShowWindow($found[$text.Downloads], 0)
        $main = $found["DesktopPlus M"]
        [void][DesktopPlusDemo]::SetWindowPos($main, $topmost, 60, 50, 1020, 720, 0x50)
        Wait-Pumping 800
        [void][DesktopPlusDemo]::PostMessage($main, 0x111, [IntPtr]253, [IntPtr]::Zero)
        Wait-Pumping 1200
        $page = [DesktopPlusDemo]::GetDlgItem($main, 1153)
        # The second topic, then several panels, their names and the icons for the first one.
        [void][DesktopPlusDemo]::PostMessage($page, 0x111, [IntPtr]601, [IntPtr]::Zero)
        Wait-Pumping 700
        foreach ($step in 1..3) {
            [void][DesktopPlusDemo]::PostMessage($page, 0x111, [IntPtr]641, [IntPtr]::Zero)
            Wait-Pumping 1500
            if ($step -eq 2) { Save-Area "17-assistant-groups.png" 60 50 1020 720 }
            if ($step -eq 3) { Save-Area "18-assistant-icons.png" 60 50 1020 720 }
        }
        Stop-Process -Id $process.Id -Force; $process.WaitForExit()
        foreach ($name in @($links) + $papers + $pictures + $text.ProjectFolders) { Move-Item -LiteralPath (Join-Path $desktop $name) -Destination $kept }
        [void](Start-Demo "tidy" @(
            @{ PanelTitle = $text.Programs; PanelType = "List"; PinnedItems = @($links | ForEach-Object { Join-Path $kept $_ }); ViewMode = "icons"; Left = 40; Top = 40; Width = 760; Height = 330 },
            @{ PanelTitle = $text.Papers; PanelType = "List"; PinnedItems = @($papers | ForEach-Object { Join-Path $kept $_ }); ViewMode = "icons"; Left = 840; Top = 40; Width = 720; Height = 420; ExpandedHeight = 420; IsCollapsed = $true },
            @{ PanelTitle = $text.Photos; PanelType = "List"; PinnedItems = @($pictures | ForEach-Object { Join-Path $kept $_ }); ViewMode = "photos"; Left = 840; Top = 110; Width = 720; Height = 420; ExpandedHeight = 420; IsCollapsed = $true },
            @{ PanelTitle = $text.Projects; PanelType = "List"; PinnedItems = @($text.ProjectFolders | ForEach-Object { Join-Path $kept $_ }); ViewMode = "icons"; Left = 840; Top = 180; Width = 720; Height = 420; ExpandedHeight = 420; IsCollapsed = $true }))
        Save-Area "16-desktop-after.png" 0 0 1600 820
        Remove-Item -LiteralPath $kept -Recurse -Force
    }
} finally {
    if ($process -and -not $process.HasExited) { Stop-Process -Id $process.Id -Force; $process.WaitForExit() }
    $background.Close(); $background.Dispose()
    Remove-Item -LiteralPath $root -Recurse -Force -ErrorAction SilentlyContinue
}
Get-ChildItem $output | ForEach-Object { Write-Host "$($_.Name) $($_.Length)" }
