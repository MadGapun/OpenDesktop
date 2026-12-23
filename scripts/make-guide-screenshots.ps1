# Creates the German step-by-step pictures for the wiki with invented sample files.
# Installs the published version, clicks through it like a user and marks the places to click.
# Changes the desktop, AppData and installed programs, so it only runs on disposable GitHub runners.
param(
    [Parameter(Mandatory = $true)][string]$Installer,
    [Parameter(Mandatory = $true)][string]$OutputDirectory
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
$samples = "C:\Beispiel"
$files = [ordered]@{
    "Dokumente" = "Haushaltsplan 2027.xlsx", "Reiseplan Norwegen.docx", "Einkaufsliste.txt", "Garantie Waschmaschine.pdf", "Rezept Apfelkuchen.docx", "Vereinsfest Ablauf.pptx"
    "Projekte" = "Gartenhaus Skizze.pdf", "Materialliste.xlsx"
    "Downloads" = "Bedienungsanleitung.pdf", "Musterfirma Logo.zip", "Podcast Folge 12.mp3", "Urlaubsvideo.mp4"
}
$size = 18000
foreach ($folder in $files.Keys) {
    [void](New-Item -ItemType Directory -Force -Path "$samples\$folder")
    foreach ($name in $files[$folder]) { $size = [int]($size * 1.4); [IO.File]::WriteAllBytes("$samples\$folder\$name", (New-Object byte[] $size)) }
}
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

# 2. First start: the program is still English.
$main = (Wait-For { Find-Window "DesktopPlus M" "DesktopPlus.Rust.Window" } "main window" 30).Handle
[void][Guide]::SetWindowPos($main, [IntPtr]::Zero, 420, 120, 1100, 740, 0x40)
[void][Guide]::SetForegroundWindow($main)
Pause-Step 1200
Save-Picture "04-first-start.png" ([Guide]::Frame($main)) @(Get-Item $main 203)
Click (Get-Item $main 203)
Pause-Step
$form = Get-Item $main 1103
$language = Get-Item $form 801, 1000
Click $language
Pause-Step
$list = [Guide]::Windows() | Where-Object Class -eq "ComboLBox" | Select-Object -First 1
$box = [Guide]::Bounds($list.Handle); $row = [int](($box.Bottom - $box.Top) / 3)
$german = New-Rect $box.Left ($box.Top + $row) $box.Right ($box.Top + 2 * $row)
Save-Picture "05-language.png" ([Guide]::Frame($main)) @($language, $german)
Click $german
Pause-Step
Save-Picture "06-language-save.png" ([Guide]::Frame($main)) @(Get-Item $form 1)
Click (Get-Item $form 1)
Pause-Step 1200
Save-Picture "07-overview-button.png" ([Guide]::Frame($main)) @(Get-Item $main 244)

# 3. Create the first panel.
Click (Get-Item $main 244)
Pause-Step
Save-Picture "08-folder-panel.png" ([Guide]::Frame($main)) @(Get-Item $main 200)
Click (Get-Item $main 200)
$dialog = (Wait-For { [Guide]::Windows() | Where-Object Class -eq "#32770" | Select-Object -First 1 } "folder dialog").Handle
Pause-Step 1500
[Windows.Forms.SendKeys]::SendWait("%d"); Pause-Step 400
[Windows.Forms.SendKeys]::SendWait("$samples{ENTER}"); Pause-Step 1800
Write-Host "Folder dialog: $(([Guide]::Children($dialog) | Where-Object Text | ForEach-Object { "$($_.Id)[$($_.Class)]=$($_.Text)" }) -join '; ')"
$name = [Guide]::Children($dialog) | Where-Object { $_.Class -eq "Edit" -and $_.Id -eq 1152 } | Select-Object -First 1
$content = [Guide]::Children($dialog) | Where-Object Class -eq "DirectUIHWND" | Sort-Object { $r = [Guide]::Bounds($_.Handle); ($r.Right - $r.Left) * ($r.Bottom - $r.Top) } -Descending | Select-Object -First 1
$area = [Guide]::Bounds($content.Handle)
[void][Guide]::SetForegroundWindow($dialog)
[Windows.Forms.SendKeys]::SendWait("+{TAB}"); Pause-Step 300
$automation = [bool](Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes -PassThru -ErrorAction SilentlyContinue)
$row = $null
$element = [Windows.Automation.AutomationElement]::FromHandle($dialog)
$condition = New-Object Windows.Automation.PropertyCondition ([Windows.Automation.AutomationElement]::NameProperty), "Dokumente"
foreach ($found in $element.FindAll([Windows.Automation.TreeScope]::Descendants, $condition)) {
    $box = $found.Current.BoundingRectangle
    Write-Host "  Dokumente: $($found.Current.ControlType.ProgrammaticName) $box"
    if ($found.Current.ControlType -eq [Windows.Automation.ControlType]::ListItem) { $row = New-Rect $box.Left $box.Top $box.Right $box.Bottom }
}
if (-not $row) { throw "The sample folder is not listed in the dialog" }
Click (New-Rect ($row.Left + 10) $row.Top ($row.Left + 90) $row.Bottom)
Pause-Step
Save-Picture "09-choose-folder.png" ([Guide]::Frame($dialog)) @($row, (Get-Item $dialog 1))
Click (Get-Item $dialog 1)
$panel = (Wait-For { Find-Window "Dokumente" "DesktopPlus.Rust.Window" } "first panel").Handle

# 4. Put it where it belongs.
Click (Find-Child $main "*nimieren*") -ErrorAction SilentlyContinue
Pause-Step 1200
function Get-Header { $r = [Guide]::Bounds($panel); New-Rect ($r.Left + 60) ($r.Top + 4) ($r.Right - 80) ($r.Top + 46) }
function Get-Grip { [Guide]::Bounds((Get-Item $panel 242)) }
$desk = New-Rect 0 0 1200 700
Save-Picture "10-panel.png" $desk
Save-Picture "11-panel-move.png" $desk @(Get-Header)
$r = [Guide]::Bounds($panel)
Drag ($r.Left + 100) ($r.Top + 22) ($r.Left + 340) ($r.Top + 62)
Save-Picture "12-panel-size.png" $desk @(Get-Grip)
$g = Get-Grip
Drag ([int](($g.Left + $g.Right) / 2)) ([int](($g.Top + $g.Bottom) / 2)) ([int]($g.Right + 210)) ([int]($g.Bottom - 70))
Save-Picture "13-panel-done.png" $desk
$r = [Guide]::Bounds($panel)
Click (New-Rect ($r.Left + 100) ($r.Bottom - 40) ($r.Left + 140) ($r.Bottom - 20)) -Right
$menu = (Wait-For { [Guide]::Windows() | Where-Object Class -eq "#32768" | Select-Object -First 1 } "panel menu").Handle
Pause-Step
$m = [Guide]::Bounds($menu)
Save-Picture "14-panel-menu.png" (New-Rect $desk.Left $desk.Top $desk.Right ([Math]::Max($desk.Bottom, $m.Bottom + 10)))
Send-Key 0x1B
