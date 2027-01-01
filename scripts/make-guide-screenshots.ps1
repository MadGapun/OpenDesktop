# Creates the step-by-step pictures for the wiki in German or English with invented sample files.
# Installs the published version, clicks through it like a user and marks the places to click.
# Changes the desktop, AppData and installed programs, so it only runs on disposable GitHub runners.
param(
    [Parameter(Mandatory = $true)][string]$Installer,
    [Parameter(Mandatory = $true)][string]$OutputDirectory,
    [ValidateSet("de", "en")][string]$Language = "de",
    # Try the script with a program that is not published yet. It replaces the installed one.
    [string]$Unreleased = ""
)
$ErrorActionPreference = "Stop"
if ($env:GITHUB_ACTIONS -ne "true") { throw "This script changes user data and only runs on GitHub runners." }
Add-Type -AssemblyName System.Drawing, System.Windows.Forms
$Installer = (Resolve-Path -LiteralPath $Installer).Path
$output = (New-Item -ItemType Directory -Force -Path $OutputDirectory).FullName

Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;
public static class Guide {
    [StructLayout(LayoutKind.Sequential)] public struct Rect { public int Left, Top, Right, Bottom; }
    public class Entry { public IntPtr Handle; public string Text; public string Class; public int Id; public uint Process; }
    delegate bool EnumProc(IntPtr window, IntPtr data);
    [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc callback, IntPtr data);
    [DllImport("user32.dll")] static extern bool EnumChildWindows(IntPtr parent, EnumProc callback, IntPtr data);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr window, out uint process);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetWindowText(IntPtr window, StringBuilder text, int length);
    [DllImport("user32.dll", CharSet=CharSet.Unicode, EntryPoint="SendMessageW")] static extern IntPtr GetText(IntPtr window, uint message, IntPtr w, StringBuilder text);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetClassName(IntPtr window, StringBuilder text, int length);
    [DllImport("user32.dll")] static extern int GetDlgCtrlID(IntPtr window);
    [DllImport("user32.dll")] public static extern IntPtr GetDlgItem(IntPtr parent, int id);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr window);
    [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr window, uint message, IntPtr w, IntPtr l);
    [DllImport("user32.dll", EntryPoint="SendMessageW")] public static extern IntPtr Send(IntPtr window, uint message, IntPtr w, IntPtr l);
    [DllImport("user32.dll", CharSet=CharSet.Unicode, EntryPoint="SendMessageW")] public static extern IntPtr SetText(IntPtr window, uint message, IntPtr w, string text);
    [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr window, IntPtr after, int x, int y, int width, int height, uint flags);
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr window, int command);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr window);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr window, out Rect rect);
    [DllImport("dwmapi.dll")] static extern int DwmGetWindowAttribute(IntPtr window, int attribute, out Rect value, int size);
    [DllImport("dwmapi.dll")] public static extern int DwmFlush();
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern void mouse_event(uint flags, int x, int y, int data, IntPtr extra);
    [DllImport("user32.dll")] public static extern void keybd_event(byte key, byte scan, uint flags, IntPtr extra);
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
    [DllImport("user32.dll")] static extern int GetMenuItemCount(IntPtr menu);
    [DllImport("user32.dll")] static extern uint GetMenuItemID(IntPtr menu, int position);
    [DllImport("user32.dll")] static extern bool GetMenuItemRect(IntPtr window, IntPtr menu, uint position, out Rect rect);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern bool SystemParametersInfo(uint action, uint value, string path, uint flags);
    public static bool Wallpaper(string path) { return SystemParametersInfo(20, 0, path, 3); }
    static Entry Read(IntPtr window) {
        uint process; GetWindowThreadProcessId(window, out process);
        var text = new StringBuilder(4096); GetWindowText(window, text, 4096);
        var name = new StringBuilder(256); GetClassName(window, name, 256);
        return new Entry { Handle = window, Text = text.ToString(), Class = name.ToString(), Id = GetDlgCtrlID(window), Process = process };
    }
    public static List<Entry> Windows() {
        var result = new List<Entry>();
        EnumWindows((window, data) => { if (IsWindowVisible(window)) result.Add(Read(window)); return true; }, IntPtr.Zero);
        return result;
    }
    public static List<Entry> Children(IntPtr parent) {
        var result = new List<Entry>();
        EnumChildWindows(parent, (window, data) => { if (IsWindowVisible(window)) result.Add(Read(window)); return true; }, IntPtr.Zero);
        return result;
    }
    // The visible frame without the invisible resize border and shadow.
    public static Rect Frame(IntPtr window) {
        Rect rect; if (DwmGetWindowAttribute(window, 9, out rect, 16) != 0) GetWindowRect(window, out rect); return rect;
    }
    public static Rect Bounds(IntPtr window) { Rect rect; GetWindowRect(window, out rect); return rect; }
    public static Rect MenuItem(IntPtr popup, int command) {
        IntPtr menu = Send(popup, 0x1E1, IntPtr.Zero, IntPtr.Zero);
        for (int i = 0; i < GetMenuItemCount(menu); i++)
            if (GetMenuItemID(menu, i) == command) { Rect rect; if (GetMenuItemRect(IntPtr.Zero, menu, (uint)i, out rect)) return rect; }
        throw new Exception("Menu item " + command + " not found among " + GetMenuItemCount(menu));
    }
}
'@
[void][Guide]::SetProcessDPIAware()
$screen = [Windows.Forms.Screen]::PrimaryScreen.Bounds
Write-Host "Screen: $($screen.Width) x $($screen.Height), language $((Get-UICulture).Name)"

function Wait-For([scriptblock]$Condition, [string]$Description, [int]$Seconds = 20) {
    $timer = [Diagnostics.Stopwatch]::StartNew()
    while ($true) {
        $value = & $Condition
        if ($value) { return $value }
        if ($timer.Elapsed.TotalSeconds -gt $Seconds) {
            throw "TIMEOUT: $Description. Windows: $(([Guide]::Windows() | Where-Object Text | ForEach-Object { "[$($_.Class)] $($_.Text)" }) -join '; ')"
        }
        Start-Sleep -Milliseconds 100
    }
}
function Pause-Step([int]$Milliseconds = 700) { Start-Sleep -Milliseconds $Milliseconds }
function Find-Window([string]$Title, [string]$Class = "*") {
    [Guide]::Windows() | Where-Object { $_.Text -like $Title -and $_.Class -like $Class } | Select-Object -First 1
}
function Find-Child([IntPtr]$Parent, [string]$Text) {
    $entry = [Guide]::Children($Parent) | Where-Object { $_.Text.Replace("&", "") -like $Text } | Select-Object -First 1
    if (-not $entry) { throw "No '$Text' in: $(([Guide]::Children($Parent) | ForEach-Object { "$($_.Id)=$($_.Text)" }) -join '; ')" }
    $entry.Handle
}
function Get-Item([IntPtr]$Parent, [int[]]$Path) {
    foreach ($id in $Path) { $Parent = [Guide]::GetDlgItem($Parent, $id); if ($Parent -eq [IntPtr]::Zero) { throw "Control $id is missing" } }
    $Parent
}
function New-Rect([int]$Left, [int]$Top, [int]$Right, [int]$Bottom) {
    $rect = New-Object Guide+Rect; $rect.Left = $Left; $rect.Top = $Top; $rect.Right = $Right; $rect.Bottom = $Bottom; $rect
}
function Get-Bounds($Target) { if ($Target -is [IntPtr]) { [Guide]::Bounds($Target) } else { $Target } }
function Move-Pointer([int]$X, [int]$Y) { [void][Guide]::SetCursorPos($X, $Y); [Guide]::mouse_event(1, 0, 0, 0, [IntPtr]::Zero) }
function Hide-Pointer { Move-Pointer ($screen.Right - 2) ([int]($screen.Bottom / 2)) }
function Click($Target, [switch]$Right, [switch]$Double) {
    $rect = Get-Bounds $Target
    Move-Pointer ([int](($rect.Left + $rect.Right) / 2)) ([int](($rect.Top + $rect.Bottom) / 2))
    Start-Sleep -Milliseconds 150
    $down, $up = if ($Right) { 8, 16 } else { 2, 4 }
    foreach ($i in 1..$(if ($Double) { 2 } else { 1 })) {
        [Guide]::mouse_event($down, 0, 0, 0, [IntPtr]::Zero); Start-Sleep -Milliseconds 40
        [Guide]::mouse_event($up, 0, 0, 0, [IntPtr]::Zero); Start-Sleep -Milliseconds 40
    }
}
function Drag([int]$X, [int]$Y, [int]$ToX, [int]$ToY) {
    Move-Pointer $X $Y; Start-Sleep -Milliseconds 200
    [Guide]::mouse_event(2, 0, 0, 0, [IntPtr]::Zero); Start-Sleep -Milliseconds 150
    foreach ($i in 1..12) { Move-Pointer ([int]($X + ($ToX - $X) * $i / 12)) ([int]($Y + ($ToY - $Y) * $i / 12)); Start-Sleep -Milliseconds 25 }
    [Guide]::mouse_event(4, 0, 0, 0, [IntPtr]::Zero); Start-Sleep -Milliseconds 300
}
function Send-Key([byte]$Key) { [Guide]::keybd_event($Key, 0, 0, [IntPtr]::Zero); [Guide]::keybd_event($Key, 0, 2, [IntPtr]::Zero); Start-Sleep -Milliseconds 120 }

# Saves an area of the screen. Marks are rectangles or controls; more than one mark gets numbers.
function Save-Picture([string]$Name, $Area, [object[]]$Marks = @(), [int]$Margin = 0) {
    Hide-Pointer
    Pause-Step
    [void][Guide]::DwmFlush()
    $left = [Math]::Max(0, $Area.Left - $Margin); $top = [Math]::Max(0, $Area.Top - $Margin)
    $width = [Math]::Min($screen.Right, $Area.Right + $Margin) - $left; $height = [Math]::Min($screen.Bottom, $Area.Bottom + $Margin) - $top
    $bitmap = New-Object Drawing.Bitmap $width, $height
    $graphics = [Drawing.Graphics]::FromImage($bitmap)
    $graphics.CopyFromScreen($left, $top, 0, 0, $bitmap.Size)
    $graphics.SmoothingMode = "AntiAlias"; $graphics.TextRenderingHint = "AntiAlias"
    $color = [Drawing.ColorTranslator]::FromHtml("#FF7A1A")
    $pen = New-Object Drawing.Pen $color, 4; $brush = New-Object Drawing.SolidBrush $color
    $font = New-Object Drawing.Font "Segoe UI", 15, ([Drawing.FontStyle]::Bold), ([Drawing.GraphicsUnit]::Pixel)
    $format = New-Object Drawing.StringFormat; $format.Alignment = "Center"; $format.LineAlignment = "Center"
    $number = 0
    foreach ($mark in $Marks) {
        $number++
        $rect = Get-Bounds $mark
        $x = [Math]::Max(3, $rect.Left - $left - 4); $y = [Math]::Max(3, $rect.Top - $top - 4)
        $w = [Math]::Min($width - 4, $rect.Right - $left + 4) - $x; $h = [Math]::Min($height - 4, $rect.Bottom - $top + 4) - $y
        $path = New-Object Drawing.Drawing2D.GraphicsPath
        $path.AddArc($x, $y, 16, 16, 180, 90); $path.AddArc($x + $w - 16, $y, 16, 16, 270, 90)
        $path.AddArc($x + $w - 16, $y + $h - 16, 16, 16, 0, 90); $path.AddArc($x, $y + $h - 16, 16, 16, 90, 90)
        $path.CloseFigure()
        $graphics.DrawPath($pen, $path)
        if ($Marks.Count -gt 1) {
            $cx = [Math]::Max(1, $x - 12); $cy = [Math]::Max(1, $y - 12)
            $graphics.FillEllipse($brush, $cx, $cy, 26, 26)
            $graphics.DrawString("$number", $font, [Drawing.Brushes]::White, (New-Object Drawing.RectangleF $cx, $cy, 26, 27), $format)
        }
    }
    $bitmap.Save((Join-Path $output $Name), [Drawing.Imaging.ImageFormat]::Png)
    $graphics.Dispose(); $bitmap.Dispose()
    Write-Host "  $Name ${width}x$height"
}

# A quiet desktop with sample folders.
Get-ChildItem -LiteralPath ([Environment]::GetFolderPath("Desktop")), "$env:PUBLIC\Desktop" -Force -ErrorAction SilentlyContinue | Where-Object Name -ne "desktop.ini" | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue
$wallpaper = Join-Path $env:TEMP "guide-wallpaper.png"
$bitmap = New-Object Drawing.Bitmap $screen.Width, $screen.Height
$graphics = [Drawing.Graphics]::FromImage($bitmap)
$brush = New-Object Drawing.Drawing2D.LinearGradientBrush $screen, ([Drawing.ColorTranslator]::FromHtml("#3C6E8F")), ([Drawing.ColorTranslator]::FromHtml("#1B2440")), 55
$graphics.FillRectangle($brush, $screen); $graphics.Dispose()
$bitmap.Save($wallpaper, [Drawing.Imaging.ImageFormat]::Png); $bitmap.Dispose()
[void][Guide]::Wallpaper($wallpaper)
# Names of the samples, and the captions that the script looks for.
$text = if ($Language -eq "de") {
    @{ Root = "C:\Beispiel"; Documents = "Dokumente"; Projects = "Projekte"; Downloads = "Downloads"; Favorites = "Favoriten"; Programs = "Programme"
       DocumentFiles = "Haushaltsplan 2027.xlsx", "Reiseplan Norwegen.docx", "Einkaufsliste.txt", "Garantie Waschmaschine.pdf", "Rezept Apfelkuchen.docx", "Vereinsfest Ablauf.pptx"
       ProjectFiles = "Gartenhaus Skizze.pdf", "Materialliste.xlsx"
       DownloadFiles = "Bedienungsanleitung.pdf", "Musterfirma Logo.zip", "Podcast Folge 12.mp3", "Urlaubsvideo.mp4"
       ShoppingList = "Einkaufsliste.txt"; Notepad = "Editor"; Trip = "Reisen\Norwegen"; PackingList = "Packliste Norwegen.txt"; Invoices = "Rechnungen"; HotelInvoice = "Rechnung Hotel Norwegen.pdf"
       Search = "norwegen"; Invoice = "rechnung.pdf"; SampleInvoice = "Rechnung Muster.pdf"; Work = "Arbeit"
       Rename = "Element umbenennen"; ColumnSettings = "Spalteneinstellungen"; ManageTabs = "Tabs verwalten"; PanelSettings = "Panel-Einstellungen"
       General = "Allgemein"; View = "Ansicht"; Header = "Kopfzeile"; Behavior = "Verhalten"; Columns = "Spalten"; HeaderSearch = "Suche in der Kopfzeile"
       NewList = "Neue Dateiliste"; NewRule = "Neue Regel"; TestFilename = "Dateinamen testen"; TestResult = "Testergebnis"; SaveLayout = "Layout speichern"
       ExportLanguage = "Sprachdatei exportieren"; BringBack = "Plätze von vorher zurückholen"; OtherVersion = "Andere Version verwenden" }
} else {
    @{ Root = "C:\Sample"; Documents = "Documents"; Projects = "Projects"; Downloads = "Downloads"; Favorites = "Favorites"; Programs = "Programs"
       DocumentFiles = "Household budget 2027.xlsx", "Norway travel plan.docx", "Shopping list.txt", "Washing machine warranty.pdf", "Apple pie recipe.docx", "Club party schedule.pptx"
       ProjectFiles = "Garden shed sketch.pdf", "Material list.xlsx"
       DownloadFiles = "User manual.pdf", "Sample company logo.zip", "Podcast episode 12.mp3", "Holiday video.mp4"
       ShoppingList = "Shopping list.txt"; Notepad = "Notepad"; Trip = "Travel\Norway"; PackingList = "Norway packing list.txt"; Invoices = "Invoices"; HotelInvoice = "Norway hotel invoice.pdf"
       Search = "norway"; Invoice = "invoice.pdf"; SampleInvoice = "Sample invoice.pdf"; Work = "Work"
       Rename = "Rename item"; ColumnSettings = "Column settings"; ManageTabs = "Manage tabs"; PanelSettings = "Panel settings"
       General = "General"; View = "View"; Header = "Header"; Behavior = "Behavior"; Columns = "Columns"; HeaderSearch = "Search in the header"
       NewList = "New pinned list"; NewRule = "New rule"; TestFilename = "Test a filename"; TestResult = "Test result"; SaveLayout = "Save layout"
       ExportLanguage = "Export language file"; BringBack = "Bring back the places from before"; OtherVersion = "Use another version" }
}
$samples = $text.Root
$documentsFolder = "$samples\$($text.Documents)"
$files = [ordered]@{ $text.Documents = $text.DocumentFiles; $text.Projects = $text.ProjectFiles; $text.Downloads = $text.DownloadFiles }
$size = 18000
foreach ($folder in $files.Keys) {
    [void](New-Item -ItemType Directory -Force -Path "$samples\$folder")
    foreach ($name in $files[$folder]) { $size = [int]($size * 1.4); [IO.File]::WriteAllBytes("$samples\$folder\$name", (New-Object byte[] $size)) }
}
# Fresh runners sometimes show a message about the paging file, and closing it opens "Performance Options".
function Close-Foreign {
    foreach ($i in 1..5) {
        $own = @(Get-Process DesktopPlus -ErrorAction SilentlyContinue | ForEach-Object Id)
        $foreign = [Guide]::Windows() | Where-Object { $_.Class -eq "#32770" -and $_.Process -notin $own }
        if (-not $foreign) { return }
        $foreign | ForEach-Object { Write-Host "Closing '$($_.Text)'"; [void][Guide]::PostMessage($_.Handle, 0x10, [IntPtr]::Zero, [IntPtr]::Zero) }
        Start-Sleep -Milliseconds 800
    }
}
Close-Foreign
(New-Object -ComObject Shell.Application).MinimizeAll()
Pause-Step 1500

# 1. Install like a user.
$setup = Start-Process -FilePath $Installer -PassThru
$title = Wait-For { [Guide]::Windows() | Where-Object { $_.Class -in "TSelectLanguageForm", "TWizardForm" } | Select-Object -First 1 } "installer window" 60
Write-Host "Installer: $($title.Class) $($title.Text)"
if ($title.Class -eq "TSelectLanguageForm") {
    Pause-Step
    Save-Picture "02-setup-language.png" ([Guide]::Frame($title.Handle)) @(Find-Child $title.Handle "OK") 24
    Click (Find-Child $title.Handle "OK")
}
$wizard = (Wait-For { [Guide]::Windows() | Where-Object Class -eq "TWizardForm" | Select-Object -First 1 } "installer wizard").Handle
$page = 0
while ($page -lt 8) {
    Pause-Step 900
    $texts = [Guide]::Children($wizard) | Where-Object Text
    Write-Host "Wizard page: $(($texts | ForEach-Object { $_.Text -replace '\s+', ' ' }) -join ' | ')"
    $next = $texts | Where-Object { $_.Text.Replace("&", "") -match "^(Weiter|Next|Installieren|Install|Fertigstellen|Finish)( >)?$" } | Select-Object -First 1
    if (-not $next) { continue }
    $page++
    Save-Picture "03-setup-$page.png" ([Guide]::Frame($wizard)) @($next.Handle) 24
    $last = $next.Text.Replace("&", "") -match "^(Fertigstellen|Finish)"
    Click $next.Handle
    if ($last) { break }
}

# 2. The first start is shown by make-screenshots.ps1. The guides use prepared panels.
$main = (Wait-For { Find-Window "DesktopPlus M" "DesktopPlus.Rust.Window" } "main window" 30).Handle
Pause-Step 1200
$app = Get-Process DesktopPlus
[void]$app.Handle
[void][Guide]::PostMessage($main, 0x111, [IntPtr]204, [IntPtr]::Zero)
if (-not $app.WaitForExit(15000)) { throw "DesktopPlus did not exit" }
if ($Unreleased) { Copy-Item -LiteralPath $Unreleased -Destination "$env:LOCALAPPDATA\Programs\DesktopPlus\DesktopPlus.exe" -Force }
# A shortcut that was dragged from the desktop into a list.
$kept = "$env:LOCALAPPDATA\DesktopPlus\AutoSortStorage\.DesktopItems"
[void](New-Item -ItemType Directory -Force -Path $kept)
$link = (New-Object -ComObject WScript.Shell).CreateShortcut("$kept\$($text.Notepad).lnk"); $link.TargetPath = "$env:WINDIR\System32\notepad.exe"; $link.Save()
[void](New-Item -ItemType Directory -Force -Path "$documentsFolder\$($text.Trip)", "$documentsFolder\$($text.Invoices)")
[IO.File]::WriteAllBytes("$documentsFolder\$($text.Trip)\$($text.PackingList)", (New-Object byte[] 2100))
[IO.File]::WriteAllBytes("$documentsFolder\$($text.Invoices)\$($text.HotelInvoice)", (New-Object byte[] 90000))
$settingsFile = "$env:APPDATA\DesktopPlus\Native\settings.json"
function New-Panel([string]$Title, [int]$Left, [int]$Top, [int]$Width, [int]$Height, [hashtable]$More = @{}) {
    @{ PanelTitle = $Title; FolderPath = "$samples\$Title"; DefaultFolderPath = "$samples\$Title"; Left = $Left; Top = $Top; Width = $Width; Height = $Height } + $More
}
$tabs = $text.Documents, $text.Projects | ForEach-Object { @{ TabName = $_; FolderPath = "$samples\$_"; DefaultFolderPath = "$samples\$_"; ViewMode = "details" } }
$settings = @{
    Language = $Language; CloseBehavior = "Minimize"
    Windows = @(
        (New-Panel $text.Documents 40 40 700 420 @{ Tabs = @($tabs) }),
        (New-Panel $text.Downloads 780 40 480 300 @{ ViewMode = "icons" }),
        @{ PanelTitle = $text.Favorites; PanelType = "List"; PinnedItems = @("$samples\$($text.Projects)", "$documentsFolder\$($text.ShoppingList)"); ViewMode = "icons"; Left = 780; Top = 380; Width = 480; Height = 240 },
        @{ PanelTitle = $text.Programs; PanelType = "List"; PinnedItems = @("$kept\$($text.Notepad).lnk"); ViewMode = "icons"; Left = 1300; Top = 40; Width = 480; Height = 240 }
    )
}
[IO.File]::WriteAllText($settingsFile, ($settings | ConvertTo-Json -Depth 10))
[void](Start-Process -FilePath "$env:LOCALAPPDATA\Programs\DesktopPlus\DesktopPlus.exe")
$main = (Wait-For { Find-Window "DesktopPlus M" "DesktopPlus.Rust.Window" } "main window with sample panels" 30).Handle
$documents = (Wait-For { Find-Window $text.Documents "DesktopPlus.Rust.Window" } "sample panel").Handle
Pause-Step 1500
function Show-Main { [void][Guide]::ShowWindow($main, 5); [void][Guide]::SetWindowPos($main, [IntPtr]::Zero, 420, 120, 1100, 740, 0x40); [void][Guide]::SetForegroundWindow($main); Pause-Step 900 }
function Hide-Main { [void][Guide]::ShowWindow($main, 0); Pause-Step }
function Send-Command([IntPtr]$Window, [int]$Command) { [void][Guide]::PostMessage($Window, 0x111, [IntPtr]$Command, [IntPtr]::Zero); Pause-Step }
function Get-Menu { Pause-Step 400; (Wait-For { [Guide]::Windows() | Where-Object Class -eq "#32768" | Select-Object -Last 1 } "menu").Handle }
function Join-Area([object[]]$Areas, [int]$Margin = 16) {
    $r = $Areas | ForEach-Object { Get-Bounds $_ }
    New-Rect (($r.Left | Measure-Object -Minimum).Minimum - $Margin) (($r.Top | Measure-Object -Minimum).Minimum - $Margin) (($r.Right | Measure-Object -Maximum).Maximum + $Margin) (($r.Bottom | Measure-Object -Maximum).Maximum + $Margin)
}
function Get-Row([IntPtr]$Window, [int]$Row, [int]$Header = 38, [int]$Height = 37) {
    $list = [Guide]::Bounds((Get-Item $Window 100)); New-Rect ($list.Left + 6) ($list.Top + $Header + $Row * $Height) ($list.Left + 240) ($list.Top + $Header + ($Row + 1) * $Height)
}
function Get-Dialog([string]$Title) { $d = (Wait-For { Find-Window $Title | Where-Object { $_.Handle -ne $main } } "dialog $Title").Handle; Pause-Step 900; $d }
function Save-Dialog([string]$Name, [IntPtr]$Dialog, [object[]]$Marks = @()) { Save-Picture $Name ([Guide]::Frame($Dialog)) $Marks 20 }
# A failing picture must not cost the others; the run still ends as failed.
$script:failed = @()
function Try-Picture([string]$Name, [scriptblock]$Action) {
    Write-Host "- $Name"
    Close-Foreign
    try { & $Action } catch {
        Write-Host "  FAILED $Name at line $($_.InvocationInfo.ScriptLineNumber): $_"; $script:failed += $Name
        Save-Picture "failed-$Name.png" $screen
    }
    foreach ($i in 1..4) {
        if ([Guide]::Windows() | Where-Object Class -eq "#32768") { Send-Key 0x1B; Pause-Step 200; continue }
        $open = [Guide]::Windows() | Where-Object { $_.Process -eq (Get-Process DesktopPlus).Id -and ($_.Class -in "DesktopPlus.Rust.PanelSettings", "DesktopPlus.Rust.EmptyPanel", "DesktopPlus.Rust.RuleEditor", "DesktopPlus.Rust.DesignStudio", "#32770") } | Select-Object -First 1
        if (-not $open) { break }
        [void][Guide]::PostMessage($open.Handle, 0x111, [IntPtr]2, [IntPtr]::Zero); Pause-Step 400
    }
}

Hide-Main
Try-Picture "parts" {
    $r = [Guide]::Bounds($documents)
    Save-Picture "20-panel-parts.png" $r @((Get-Item $documents 214), (New-Rect ($r.Left + 235) ($r.Top + 5) ($r.Right - 235) ($r.Top + 44)), (Get-Item $documents 219), (Get-Item $documents 231), (Get-Item $documents 242)) 24
    Save-Picture "60-tabs.png" $r @(Get-Item $documents 101) 24
}
Try-Picture "collapsed" {
    Send-Command $documents 219; Pause-Step 900
    Save-Picture "23-collapsed.png" ([Guide]::Bounds($documents)) @(Get-Item $documents 219) 24
    Send-Command $documents 219; Pause-Step 900
}
Try-Picture "file menu" {
    Click (Get-Row $documents 2) -Right
    $menu = Get-Menu
    Save-Picture "30-file-menu.png" (Join-Area @($documents, $menu))
    Save-Picture "61-add-tab.png" (Join-Area @($documents, $menu)) @(,([Guide]::MenuItem($menu, 216)))
}
Try-Picture "rename" {
    Click (Get-Row $documents 2); Pause-Step 300; Send-Key 0x71
    $dialog = Get-Dialog $text.Rename
    Save-Dialog "31-rename.png" $dialog @(Get-Item $dialog 1)
}
Try-Picture "empty" {
    Send-Command $documents 246
    $dialog = (Wait-For { [Guide]::Windows() | Where-Object Class -eq "DesktopPlus.Rust.EmptyPanel" | Select-Object -First 1 } "confirmation").Handle
    Pause-Step
    Save-Picture "32-empty.png" (Join-Area @($documents, $dialog)) @(Get-Item $dialog 1)
}
Try-Picture "view" {
    $r = [Guide]::Bounds($documents); Move-Pointer ($r.Left + 260) ($r.Top + 250)
    [void][Guide]::PostMessage($documents, 0x111, [IntPtr]217, [IntPtr]::Zero)
    $menu = Get-Menu
    Save-Picture "50-view.png" (Join-Area @($documents, $menu))
}
Try-Picture "columns" {
    Click (New-Rect ($([Guide]::Bounds((Get-Item $documents 100)).Left) + 20) ($([Guide]::Bounds((Get-Item $documents 100)).Top) + 5) ($([Guide]::Bounds((Get-Item $documents 100)).Left) + 90) ($([Guide]::Bounds((Get-Item $documents 100)).Top) + 30)) -Right
    $dialog = Get-Dialog $text.ColumnSettings
    Save-Dialog "51-columns.png" $dialog @(Get-Item $dialog 1)
}
Try-Picture "tabs" {
    Send-Command $documents 250
    $dialog = Get-Dialog $text.ManageTabs
    Save-Dialog "62-manage-tabs.png" $dialog @(Get-Item $dialog 1)
}
Try-Picture "panel settings" {
    Send-Command $documents 218
    $dialog = Get-Dialog $text.PanelSettings
    Write-Host "  Controls: $(([Guide]::Children($dialog) | Where-Object Text | ForEach-Object { "$($_.Id)=$($_.Text)" }) -join '; ')"
    $number = 70
    foreach ($page in @(@($text.General, "general"), @($text.View, "view"), @($text.Header, "header"), @($text.Behavior, "behavior"), @($text.Columns, "columns"))) {
        $button = Find-Child $dialog $page[0]
        Click $button; Pause-Step 500
        Save-Dialog "$number-settings-$($page[1]).png" $dialog @(,$button)
        $number++
    }
    # Permanent search field for the search guide.
    Click (Find-Child $dialog $text.Header); Pause-Step 500
    $label = [Guide]::Children($dialog) | Where-Object Text -eq $text.HeaderSearch | Select-Object -First 1
    $choice = [Guide]::Children($dialog) | Where-Object { $_.Class -eq "ComboBox" -and $_.Id -eq $label.Id - 1000 } | Select-Object -First 1
    [void][Guide]::Send($choice.Handle, 0x14E, [IntPtr]1, [IntPtr]::Zero)
    Save-Dialog "40-search-setting.png" $dialog @((Find-Child $dialog $text.Header), $choice.Handle, (Get-Item $dialog 1))
    Click (Get-Item $dialog 1); Pause-Step 900
}
Try-Picture "search" {
    $search = Get-Item $documents 102
    Click $search
    [Windows.Forms.SendKeys]::SendWait($text.Search)
    Pause-Step 9000
    Save-Picture "41-search.png" ([Guide]::Bounds($documents)) @(,$search) 24
    # The hits must still be there after a click on one of them.
    Click (Get-Row $documents 1); Pause-Step 900
    Write-Host "  Rows after a click on a hit: $([Guide]::Send((Get-Item $documents 100), 0x1004, [IntPtr]::Zero, [IntPtr]::Zero)), text '$(([Guide]::Children($documents) | Where-Object Id -eq 102).Text)'"
    Click $search; [Windows.Forms.SendKeys]::SendWait("^a{DEL}"); Pause-Step
}

Try-Picture "put back" {
    $panel = (Find-Window $text.Programs "DesktopPlus.Rust.Window").Handle
    $list = [Guide]::Bounds((Get-Item $panel 100))
    Click (New-Rect ($list.Left + 68) ($list.Top + 58) ($list.Left + 76) ($list.Top + 64)) -Right
    $menu = Get-Menu
    $area = Join-Area @($panel, $menu); $entry = [Guide]::MenuItem($menu, 240); $area.Bottom = $entry.Bottom + 60
    Save-Picture "25-put-back.png" $area @(,$entry)
}

Show-Main
Send-Command $main 244
Try-Picture "visibility" {
    $list = [Guide]::Bounds((Get-Item $main 100))
    Click (New-Rect ($list.Left + 10) ($list.Top + 95) ($list.Left + 120) ($list.Top + 145)); Pause-Step
    $row = New-Rect ($list.Right - 190) ($list.Top + 40) ($list.Right - 60) ($list.Top + 88)
    Save-Picture "24-visibility.png" ([Guide]::Frame($main)) @(,$row)
    Click (New-Rect ($list.Left + 10) ($list.Top + 95) ($list.Left + 120) ($list.Top + 145)) -Right
    $menu = Get-Menu
    Save-Picture "22-overview-menu.png" (Join-Area @([Guide]::Frame($main), $menu) 0) @(,([Guide]::MenuItem($menu, 235)))
}
Try-Picture "pinned" {
    Click (Get-Item $main 201)
    $dialog = Get-Dialog $text.NewList
    Save-Dialog "21-pinned-name.png" $dialog @(Get-Item $dialog 1)
}
Try-Picture "rules" {
    Send-Command $main 228
    $page = Get-Item $main 1128
    Click (Get-Item $page 400)
    $dialog = Get-Dialog $text.NewRule
    [void][Guide]::SetText((Get-Item $dialog 1000), 12, [IntPtr]::Zero, $text.Invoices)
    [void][Guide]::SetText((Get-Item $dialog 1003), 12, [IntPtr]::Zero, $text.Invoices)
    Click (Get-Item $dialog 433); Pause-Step 400
    $chip = Find-Child $dialog "*.pdf*"
    Click $chip; Pause-Step 400
    Save-Dialog "85-rule-editor.png" $dialog @((Get-Item $dialog 1000), (Get-Item $dialog 420), (Get-Item $dialog 433), $chip, (Get-Item $dialog 1002), (Get-Item $dialog 1))
}
Try-Picture "rule test" {
    $page = Get-Item $main 1128
    Click (Get-Item $page 406)
    $dialog = Get-Dialog $text.TestFilename
    $input = [Guide]::Children($dialog) | Where-Object Class -eq "Edit" | Select-Object -First 1
    [void][Guide]::SetText($input.Handle, 12, [IntPtr]::Zero, $text.Invoice)
    Click (Get-Item $dialog 1)
    $result = Get-Dialog $text.TestResult
    Save-Dialog "86-rule-test.png" $result
}
Try-Picture "storage" {
    Send-Command $main 228
    $button = Get-Item (Get-Item $main 1128) 410
    # The menu opens at the pointer; below the button it hides nothing.
    $r = Get-Bounds $button; Move-Pointer $r.Left ($r.Bottom + 6); Pause-Step 200
    [void][Guide]::PostMessage($button, 0xF5, [IntPtr]::Zero, [IntPtr]::Zero)
    $menu = Get-Menu
    Save-Picture "87-storage.png" (Join-Area @([Guide]::Frame($main), $menu) 0) @($button, [Guide]::MenuItem($menu, 2))
}
Send-Command $main 244
Try-Picture "layouts" {
    Move-Pointer 700 330; [void][Guide]::PostMessage($main, 0x111, [IntPtr]226, [IntPtr]::Zero)
    $menu = Get-Menu
    Save-Picture "80-layout-menu.png" ([Guide]::Frame($main)) @((Get-Item $main 226), [Guide]::MenuItem($menu, 1))
    Click ([Guide]::MenuItem($menu, 1))
    $dialog = Get-Dialog $text.SaveLayout
    [void][Guide]::SetText(([Guide]::Children($dialog) | Where-Object Class -eq "Edit" | Select-Object -First 1).Handle, 12, [IntPtr]::Zero, $text.Work)
    Click (Get-Item $dialog 1); Pause-Step 900
    Move-Pointer 700 330; [void][Guide]::PostMessage($main, 0x111, [IntPtr]226, [IntPtr]::Zero)
    $menu = Get-Menu
    Save-Picture "81-layout-load.png" ([Guide]::Frame($main)) @((Get-Item $main 226), [Guide]::MenuItem($menu, 1000))
}
Try-Picture "backups" {
    foreach ($i in 1..2) {
        Move-Pointer 700 330; [void][Guide]::PostMessage($main, 0x111, [IntPtr]227, [IntPtr]::Zero)
        $menu = Get-Menu
        Save-Picture "90-backup-menu.png" ([Guide]::Frame($main)) @((Get-Item $main 227), [Guide]::MenuItem($menu, 1))
        Click ([Guide]::MenuItem($menu, $(if ($i -eq 1) { 1 } else { 1000 }))); Pause-Step 1500
    }
    $menu = Get-Menu
    Save-Picture "91-backup-restore.png" ([Guide]::Frame($main)) @(,([Guide]::MenuItem($menu, 1)))
}
Try-Picture "general" {
    Send-Command $main 203
    Save-Picture "95-general.png" ([Guide]::Frame($main))
    Send-Command $main 245
    Save-Picture "97-shortcuts.png" ([Guide]::Frame($main)) @((Get-Item (Get-Item $main 1145) 801, 1000), (Get-Item (Get-Item $main 1145) 1))
}
Try-Picture "export language" {
    Send-Command $main 203
    [void][Guide]::PostMessage((Find-Child $main "$($text.ExportLanguage)*"), 0xF5, [IntPtr]::Zero, [IntPtr]::Zero)
    $dialog = Get-Dialog $text.ExportLanguage
    $fields = @([Guide]::Children($dialog) | Where-Object Class -eq "Edit")
    [void][Guide]::SetText($fields[0].Handle, 12, [IntPtr]::Zero, "Français")
    [void][Guide]::SetText($fields[1].Handle, 12, [IntPtr]::Zero, "fr")
    Save-Dialog "98-export-language.png" $dialog @($fields[0].Handle, $fields[1].Handle, (Get-Item $dialog 1))
}
Try-Picture "arrange" {
    Send-Command $main 255
    $page = Get-Item $main 1155
    Save-Picture "26-arrange.png" ([Guide]::Frame($main)) @(,(Get-Item $page 1))
    Click (Get-Item $page 1); Hide-Main; Pause-Step 900
    Save-Picture "27-arranged.png" $screen
    Show-Main
    [void][Guide]::PostMessage((Find-Child $main "$($text.BringBack)*"), 0xF5, [IntPtr]::Zero, [IntPtr]::Zero); Pause-Step 900
}
Try-Picture "version" {
    Send-Command $main 203
    [void][Guide]::PostMessage((Find-Child $main "$($text.OtherVersion)*"), 0xF5, [IntPtr]::Zero, [IntPtr]::Zero)
    $dialog = Get-Dialog $text.OtherVersion
    # The same title is used while the list is loading.
    Pause-Step 6000
    $dialog = Get-Dialog $text.OtherVersion
    Save-Dialog "94-version.png" $dialog @(Get-Item $dialog 1)
}
Try-Picture "help" {
    Send-Command $main 232
    Save-Picture "98-help.png" ([Guide]::Frame($main))
}
Hide-Main
Try-Picture "tray" {
    Move-Pointer ($screen.Right - 200) ($screen.Bottom - 49)
    [void][Guide]::PostMessage($main, 0x8001, [IntPtr]::Zero, [IntPtr]0x205)
    $menu = Get-Menu
    Save-Picture "96-tray.png" (New-Rect ($screen.Right - 620) ($screen.Bottom - 250) $screen.Right $screen.Bottom)
}
# Checks what the guide promises: restored files stay on the desktop.
Try-Picture "restore" {
    Show-Main
    $desktop = [Environment]::GetFolderPath("Desktop")
    $file = Join-Path $desktop $text.SampleInvoice
    function Get-Automatic { [regex]::Match([IO.File]::ReadAllText($settingsFile), '"AutoSortEnabled":\s*\w+').Value }
    Send-Command $main 228
    $page = Get-Item $main 1128
    Click (Get-Item $page 405); Pause-Step 1500
    Write-Host "  Windows after switching on: $(([Guide]::Windows() | Where-Object Text | ForEach-Object { "[$($_.Class)] $($_.Text)" }) -join '; ')"
    # Only new items are sorted, once they have not changed for 30 seconds.
    [IO.File]::WriteAllBytes($file, (New-Object byte[] 4000))
    [void](Wait-For { -not (Test-Path -LiteralPath $file) } "automatic sorting" 120)
    Write-Host "  Sorted. Settings: $(Get-Automatic)"
    Click (Get-Item $page 405); Pause-Step 1500
    Write-Host "  Switched off. Settings: $(Get-Automatic)"
    Move-Pointer 700 330; [void][Guide]::PostMessage($main, 0x111, [IntPtr]227, [IntPtr]::Zero)
    Click ([Guide]::MenuItem((Get-Menu), 1000)); Pause-Step 900
    Click ([Guide]::MenuItem((Get-Menu), 1))
    $question = (Wait-For { [Guide]::Windows() | Where-Object { $_.Class -eq "#32770" -and $_.Process -eq (Get-Process DesktopPlus).Id } | Select-Object -First 1 } "restore question").Handle
    Click (Get-Item $question 6)
    $timer = [Diagnostics.Stopwatch]::StartNew()
    while ($timer.Elapsed.TotalSeconds -lt 45) {
        Write-Host "  $([int]$timer.Elapsed.TotalSeconds) s after restoring: on the desktop $(Test-Path -LiteralPath $file)"
        Start-Sleep -Seconds 5
    }
    Write-Host "  Settings: $(Get-Automatic)"
    if (-not (Test-Path -LiteralPath $file)) { throw "The restored file was moved away again" }
}
if ($script:failed) { throw "Missing pictures: $($script:failed -join ', ')" }
