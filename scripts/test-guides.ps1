# Walks through the introduction and every topic of the assistant like a new user:
# real mouse clicks on the installed language German, then a look at what was really set.
# Changes the desktop, AppData and display, so it only runs on disposable GitHub runners.
param(
    [Parameter(Mandatory = $true)][string]$Executable,
    [string]$OutputDirectory = "artifacts/guides",
    # Writes contact sheets of all pages into the log, for places that cannot load artifacts.
    [switch]$LogPictures
)
$ErrorActionPreference = "Stop"
if ($env:GITHUB_ACTIONS -ne "true") { throw "This script changes user data and only runs on GitHub runners." }
Add-Type -AssemblyName System.Drawing, System.Windows.Forms
$Executable = (Resolve-Path -LiteralPath $Executable).Path
$output = (New-Item -ItemType Directory -Force -Path $OutputDirectory).FullName

Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;
public static class Walk {
    [StructLayout(LayoutKind.Sequential)] public struct Rect { public int Left, Top, Right, Bottom; public int Width { get { return Right - Left; } } public int Height { get { return Bottom - Top; } } }
    [StructLayout(LayoutKind.Sequential)] public struct Point { public int X, Y; }
    public class Entry { public IntPtr Handle; public string Text; public string Class; public int Id; public uint Process; public bool Enabled; public Rect Area; }
    delegate bool EnumProc(IntPtr window, IntPtr data);
    [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc callback, IntPtr data);
    [DllImport("user32.dll")] static extern bool EnumChildWindows(IntPtr parent, EnumProc callback, IntPtr data);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr window, out uint process);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetWindowText(IntPtr window, StringBuilder text, int length);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetClassName(IntPtr window, StringBuilder text, int length);
    [DllImport("user32.dll")] static extern int GetDlgCtrlID(IntPtr window);
    [DllImport("user32.dll")] static extern bool IsWindowEnabled(IntPtr window);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr window);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr window, out Rect rect);
    [DllImport("user32.dll")] public static extern IntPtr WindowFromPoint(Point point);
    [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr window, uint message, IntPtr w, IntPtr l);
    [DllImport("user32.dll", CharSet=CharSet.Unicode, EntryPoint="SendMessageW")] public static extern IntPtr SetText(IntPtr window, uint message, IntPtr w, string text);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr window);
    [DllImport("user32.dll")] public static extern void mouse_event(uint flags, int x, int y, int data, IntPtr extra);
    [DllImport("user32.dll")] public static extern void keybd_event(byte key, byte scan, uint flags, IntPtr extra);
    [DllImport("user32.dll")] public static extern IntPtr SetProcessDpiAwarenessContext(IntPtr value);
    [DllImport("user32.dll")] public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr value);
    [DllImport("user32.dll")] public static extern uint GetDpiForWindow(IntPtr window);
    [DllImport("user32.dll")] public static extern int GetSystemMetrics(int index);
    [DllImport("dwmapi.dll")] public static extern int DwmFlush();
    static Entry Read(IntPtr window) {
        uint process; GetWindowThreadProcessId(window, out process); Rect area; GetWindowRect(window, out area);
        var text = new StringBuilder(4096); GetWindowText(window, text, 4096);
        var name = new StringBuilder(256); GetClassName(window, name, 256);
        return new Entry { Handle = window, Text = text.ToString(), Class = name.ToString(), Id = GetDlgCtrlID(window), Process = process, Enabled = IsWindowEnabled(window), Area = area };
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
    // Scaling of the first monitor, in steps from its recommended value. Windows Settings uses the same calls.
    [DllImport("user32.dll")] static extern int GetDisplayConfigBufferSizes(uint flags, out uint paths, out uint modes);
    [DllImport("user32.dll")] static extern int QueryDisplayConfig(uint flags, ref uint paths, byte[] path, ref uint modes, byte[] mode, IntPtr topology);
    [DllImport("user32.dll")] static extern int DisplayConfigGetDeviceInfo(byte[] packet);
    [DllImport("user32.dll")] static extern int DisplayConfigSetDeviceInfo(byte[] packet);
    static readonly int[] Steps = { 100, 125, 150, 175, 200, 225, 250, 300, 350, 400, 450, 500 };
    public static string Scale(int percent) {
        uint paths, modes; GetDisplayConfigBufferSizes(2, out paths, out modes);
        var path = new byte[paths * 72]; var mode = new byte[modes * 64];
        int error = QueryDisplayConfig(2, ref paths, path, ref modes, mode, IntPtr.Zero);
        if (error != 0 || paths == 0) return "no display path (" + error + ")";
        var get = new byte[32]; BitConverter.GetBytes(-3).CopyTo(get, 0); BitConverter.GetBytes(32).CopyTo(get, 4); Array.Copy(path, 0, get, 8, 12);
        error = DisplayConfigGetDeviceInfo(get); if (error != 0) return "scaling is not readable (" + error + ")";
        int minimum = BitConverter.ToInt32(get, 20), maximum = BitConverter.ToInt32(get, 28);
        int wanted = Array.IndexOf(Steps, percent) + minimum;
        if (wanted > maximum) return "at most " + Steps[maximum - minimum] + " %";
        var set = new byte[24]; BitConverter.GetBytes(-4).CopyTo(set, 0); BitConverter.GetBytes(24).CopyTo(set, 4); Array.Copy(path, 0, set, 8, 12); BitConverter.GetBytes(wanted).CopyTo(set, 20);
        error = DisplayConfigSetDeviceInfo(set); return error == 0 ? "" : "scaling is not writable (" + error + ")";
    }
}
'@
[void][Walk]::SetProcessDpiAwarenessContext([IntPtr](-4))
[void][Walk]::SetThreadDpiAwarenessContext([IntPtr](-4))

$desktop = [Environment]::GetFolderPath("Desktop")
$documents = [Environment]::GetFolderPath("MyDocuments")
$photos = [Environment]::GetFolderPath("MyPictures")
$downloads = Join-Path $env:USERPROFILE "Downloads"
$projects = Join-Path $env:SystemDrive "DesktopPlus-Beispiel\Projekte"
$native = Join-Path $env:APPDATA "DesktopPlus\Native"
$settingsFile = Join-Path $native "settings.json"
$backups = Join-Path $env:LOCALAPPDATA "DesktopPlus\Native\Backups"
$script:app = $null
$script:passed = 0
$script:findings = @()
$script:pictures = @()
$script:pass = ""

function Note([string]$Text) {
    $script:findings += "[$script:pass] $Text"
    Write-Host "  FOUND  $Text" -ForegroundColor Red
}
function Check([bool]$Condition, [string]$Description) {
    if ($Condition) { $script:passed++; Write-Host "  ok  $Description" } else { Note $Description }
}
function Test-Until([scriptblock]$Condition, [int]$Seconds = 10) {
    $timer = [Diagnostics.Stopwatch]::StartNew()
    while ($timer.Elapsed.TotalSeconds -lt $Seconds) {
        if (& $Condition) { return $true }
        Start-Sleep -Milliseconds 100
    }
    return $false
}
function Check-Until([scriptblock]$Condition, [string]$Description, [int]$Seconds = 10) { Check (Test-Until $Condition $Seconds) $Description }
function Read-Settings {
    foreach ($attempt in 1..10) {
        try { return [IO.File]::ReadAllText($settingsFile) | ConvertFrom-Json } catch { Start-Sleep -Milliseconds 100 }
    }
    throw "The settings are not readable."
}
function Get-Saved([string]$Title) { (Read-Settings).Windows | Where-Object PanelTitle -eq $Title | Select-Object -First 1 }

# Windows of the program
function Get-OwnWindows { [Walk]::Windows() | Where-Object Process -eq $script:app.Id }
function Get-Main { Get-OwnWindows | Where-Object Text -eq "DesktopPlus M" | Select-Object -First 1 }
function Get-Panel([string]$Title) { Get-OwnWindows | Where-Object { $_.Text -eq $Title -and $_.Class -eq "DesktopPlus.Rust.Window" } | Select-Object -First 1 }
function Get-Page { $main = Get-Main; if ($main) { [Walk]::Children($main.Handle) | Where-Object Class -in "DesktopPlus.Rust.Assistant", "DesktopPlus.Rust.Introduction" | Select-Object -First 1 } }
function Get-PageItems { $page = Get-Page; if ($page) { [Walk]::Children($page.Handle) } }
function Get-Title { $entry = Get-PageItems | Where-Object Id -eq 104 | Select-Object -First 1; if ($entry) { $entry.Text } else { "" } }
function Get-Caption($Entry) { ($Entry.Text -split "`n")[0].Trim() }
function Get-Cards { Get-PageItems | Where-Object { $_.Class -eq "Button" -and $_.Id -ge 600 -and $_.Id -lt 612 } }
function Test-Selected($Entry) { ($Entry.Text -split "`n").Count -gt 2 }

function Move-Pointer([int]$X, [int]$Y) { [void][Walk]::SetCursorPos($X, $Y); [Walk]::mouse_event(1, 0, 0, 0, [IntPtr]::Zero) }
function Hide-Pointer { Move-Pointer ([int]([Walk]::GetSystemMetrics(0) / 2)) ([Walk]::GetSystemMetrics(1) - 2) }
function Click-At([int]$X, [int]$Y) {
    Move-Pointer $X $Y; Start-Sleep -Milliseconds 80
    [Walk]::mouse_event(2, 0, 0, 0, [IntPtr]::Zero); Start-Sleep -Milliseconds 40
    [Walk]::mouse_event(4, 0, 0, 0, [IntPtr]::Zero); Start-Sleep -Milliseconds 150
}
function Click-Entry($Entry) {
    $point = New-Object Walk+Point
    $point.X = [int](($Entry.Area.Left + $Entry.Area.Right) / 2); $point.Y = [int](($Entry.Area.Top + $Entry.Area.Bottom) / 2)
    if ([Walk]::WindowFromPoint($point) -ne $Entry.Handle) { Note "'$(Get-Caption $Entry)' cannot be clicked, something covers it or it is off the screen ($($point.X), $($point.Y))" }
    if (-not $Entry.Enabled) { Note "'$(Get-Caption $Entry)' is disabled" }
    Click-At $point.X $point.Y
}
function Drag([int]$X, [int]$Y, [int]$ByX, [int]$ByY) {
    Move-Pointer $X $Y; Start-Sleep -Milliseconds 200
    [Walk]::mouse_event(2, 0, 0, 0, [IntPtr]::Zero); Start-Sleep -Milliseconds 150
    foreach ($i in 1..12) { Move-Pointer ([int]($X + $ByX * $i / 12)) ([int]($Y + $ByY * $i / 12)); Start-Sleep -Milliseconds 25 }
    [Walk]::mouse_event(4, 0, 0, 0, [IntPtr]::Zero); Start-Sleep -Milliseconds 400
}
function Send-Keys([byte[]]$Keys, [scriptblock]$While = {}) {
    foreach ($key in $Keys) { [Walk]::keybd_event($key, 0, 0, [IntPtr]::Zero); Start-Sleep -Milliseconds 40 }
    $result = & $While
    [array]::Reverse($Keys)
    foreach ($key in $Keys) { [Walk]::keybd_event($key, 0, 2, [IntPtr]::Zero); Start-Sleep -Milliseconds 40 }
    return $result
}
# Clicks a card or button of the current page by its visible name.
function Click-Page([string]$Name) {
    # A double click on "Next" must not confirm the summary, so these need a click of their own.
    if ($Name -in "Jetzt einrichten", "Set up now", "Zur $([char]0xDC)bersicht") { Start-Sleep -Milliseconds 800 }
    foreach ($attempt in 1..4) {
        $entry = Get-PageItems | Where-Object { $_.Class -eq "Button" -and (Get-Caption $_) -eq $Name } | Select-Object -First 1
        if ($entry) { Click-Entry $entry; return }
        $more = Get-PageItems | Where-Object Id -eq 612 | Select-Object -First 1
        if (-not $more) { break }
        Click-Entry $more
    }
    throw "No '$Name' on '$(Get-Title)': $((Get-PageItems | Where-Object Class -eq Button | ForEach-Object { Get-Caption $_ }) -join '; ')"
}
function Wait-Title([string]$Title, [int]$Seconds = 10) {
    if (-not (Test-Until { (Get-Title) -eq $Title } $Seconds)) { throw "Expected '$Title', but the page shows '$(Get-Title)'" }
}
function Click-Navigation([string]$Name) {
    $entry = [Walk]::Children((Get-Main).Handle) | Where-Object { $_.Class -eq "Button" -and $_.Text -eq $Name } | Select-Object -First 1
    if (-not $entry) { throw "No '$Name' in the main window" }
    Click-Entry $entry
}
function Select-Folder([string]$Path) {
    if (-not (Test-Until { Get-OwnWindows | Where-Object Class -eq "#32770" })) { throw "The folder dialog did not open" }
    Start-Sleep -Milliseconds 800
    $dialog = Get-OwnWindows | Where-Object Class -eq "#32770" | Select-Object -First 1
    $edit = [Walk]::Children($dialog.Handle) | Where-Object { $_.Class -eq "Edit" -and $_.Id -eq 1152 } | Select-Object -First 1
    [void][Walk]::SetText($edit.Handle, 0xC, [IntPtr]::Zero, $Path)
    Click-Entry ([Walk]::Children($dialog.Handle) | Where-Object { $_.Class -eq "Button" -and $_.Id -eq 1 } | Select-Object -First 1)
    if (-not (Test-Until { -not (Get-OwnWindows | Where-Object Class -eq "#32770") })) { throw "The folder dialog did not close" }
}

function Save-Picture([string]$Name, [switch]$Screen) {
    Hide-Pointer; Start-Sleep -Milliseconds 250; [void][Walk]::DwmFlush()
    $area = if ($Screen) { $null } else { (Get-Main).Area }
    $left, $top, $width, $height = if ($area) { $area.Left, $area.Top, $area.Width, $area.Height } else { 0, 0, [Walk]::GetSystemMetrics(0), [Walk]::GetSystemMetrics(1) }
    $bitmap = New-Object Drawing.Bitmap $width, $height
    $graphics = [Drawing.Graphics]::FromImage($bitmap)
    $graphics.CopyFromScreen($left, $top, 0, 0, $bitmap.Size)
    $file = Join-Path $output ("{0} {1:000} {2}.png" -f $script:pass, ($script:pictures.Count + 1), $Name)
    $bitmap.Save($file, [Drawing.Imaging.ImageFormat]::Png)
    $graphics.Dispose(); $bitmap.Dispose()
    $script:pictures += $file
}
# Dark pixels of a panel. A light panel without them shows no readable text.
function Measure-Dark([string]$Title) {
    $area = (Get-Panel $Title).Area; $count = 0
    $bitmap = New-Object Drawing.Bitmap $area.Width, $area.Height
    $graphics = [Drawing.Graphics]::FromImage($bitmap); $graphics.CopyFromScreen($area.Left, $area.Top, 0, 0, $bitmap.Size)
    for ($y = 8; $y -lt $area.Height - 8; $y += 1) { for ($x = 8; $x -lt $area.Width - 8; $x += 2) {
        $color = $bitmap.GetPixel($x, $y); if ([Math]::Max($color.R, [Math]::Max($color.G, $color.B)) -lt 130) { $count++ }
    } }
    $graphics.Dispose(); $bitmap.Dispose()
    return $count
}
function Write-Sheets {
    $jpeg = [Drawing.Imaging.ImageCodecInfo]::GetImageEncoders() | Where-Object MimeType -eq "image/jpeg"
    $quality = New-Object Drawing.Imaging.EncoderParameters 1
    $quality.Param[0] = New-Object Drawing.Imaging.EncoderParameter ([Drawing.Imaging.Encoder]::Quality), ([long]72)
    for ($start = 0; $start -lt $script:pictures.Count; $start += 9) {
        $sheet = New-Object Drawing.Bitmap 2010, 1470
        $graphics = [Drawing.Graphics]::FromImage($sheet); $graphics.InterpolationMode = "HighQualityBicubic"; $graphics.Clear([Drawing.Color]::White)
        foreach ($index in 0..8) {
            if ($start + $index -ge $script:pictures.Count) { break }
            $picture = [Drawing.Image]::FromFile($script:pictures[$start + $index])
            $factor = [Math]::Min(660 / $picture.Width, 465 / $picture.Height)
            $x = ($index % 3) * 670 + 5; $y = [Math]::Floor($index / 3) * 490 + 20
            $graphics.DrawString([IO.Path]::GetFileNameWithoutExtension($script:pictures[$start + $index]), (New-Object Drawing.Font "Segoe UI", 9), [Drawing.Brushes]::Black, $x, ($y - 18))
            $graphics.DrawImage($picture, [int]$x, [int]$y, [int]($picture.Width * $factor), [int]($picture.Height * $factor))
            $picture.Dispose()
        }
        $stream = New-Object IO.MemoryStream; $sheet.Save($stream, $jpeg, $quality); $graphics.Dispose(); $sheet.Dispose()
        $text = [Convert]::ToBase64String($stream.ToArray()); $number = [int]($start / 9)
        for ($i = 0; $i -lt $text.Length; $i += 6000) { Write-Host "SHEET $number $($text.Substring($i, [Math]::Min(6000, $text.Length - $i)))" }
    }
}

# The program
function Reset-Data {
    Remove-Item -LiteralPath (Join-Path $env:APPDATA "DesktopPlus"), (Join-Path $env:LOCALAPPDATA "DesktopPlus") -Recurse -Force -ErrorAction SilentlyContinue
    Unregister-ScheduledTask -TaskName "DesktopPlus Startup" -Confirm:$false -ErrorAction SilentlyContinue
    New-Item -ItemType Directory -Force -Path $native | Out-Null
    [IO.File]::WriteAllText($settingsFile, '{"Language":"de"}')
}
function Start-Program {
    $script:app = Start-Process -FilePath $Executable -PassThru
    [void]$script:app.Handle
    if (-not (Test-Until { $script:app.HasExited -or (Get-Main) } 20)) { throw "The main window did not open" }
    if ($script:app.HasExited) { throw "The program ended during its start with code $($script:app.ExitCode)" }
    Start-Sleep -Milliseconds 1200
    [void][Walk]::SetForegroundWindow((Get-Main).Handle)
}
function Stop-Program {
    if (-not $script:app -or $script:app.HasExited) { return }
    $window = Get-OwnWindows | Where-Object Class -eq "DesktopPlus.Rust.Window" | Where-Object Text -eq "DesktopPlus M" | Select-Object -First 1
    if ($window) { [void][Walk]::PostMessage($window.Handle, 0x111, [IntPtr]204, [IntPtr]::Zero) }
    if (-not $script:app.WaitForExit(15000)) { Note "The program did not exit"; $script:app.Kill(); $script:app.WaitForExit() }
}
function New-Samples([string]$Folder, [string[]]$Names) {
    New-Item -ItemType Directory -Force -Path $Folder | Out-Null
    foreach ($name in $Names) { [IO.File]::WriteAllText((Join-Path $Folder $name), "Beispiel $([Guid]::NewGuid())") }
}
function Test-Startup { [bool](Get-ScheduledTask -TaskName "DesktopPlus Startup" -ErrorAction SilentlyContinue) }

# Answers one topic. $Answers maps the title of a question to the cards to click,
# a path stands for "Anderer Ordner". Every other question keeps its suggestion.
function Invoke-Topic([string]$Topic, [hashtable]$Answers = @{}, [scriptblock]$Before = {}, [switch]$Inside, [switch]$LookOnly, [switch]$Allow) {
    Write-Host "== $Topic"
    try {
        if (-not $Inside) {
            Click-Navigation "Assistent"
            Wait-Title "Wobei soll ich dir helfen?"
            Click-Page $Topic
            Click-Page "Weiter"
        }
        $open = @($Answers.Keys)
        $first = Get-Title
        $settings = [IO.File]::ReadAllText($settingsFile)
        $steps = 0
        while ((Get-Title) -ne "Passt alles so?") {
            if (++$steps -gt 9) { throw "The questions do not end" }
            $title = Get-Title
            foreach ($answer in $Answers[$title]) {
                if ($answer -like "?:\*") { Click-Page "Anderer Ordner"; Select-Folder $answer } else { Click-Page $answer }
            }
            $open = @($open | Where-Object { $_ -ne $title })
            Save-Picture "$Topic $steps"
            if ((Get-PageItems | Where-Object Id -eq 641 | ForEach-Object { Get-Caption $_ }) -eq "Zur $([char]0xDC)bersicht") { return @() }
            # Going back and forth keeps the answers.
            if ($steps -eq 2 -and -not $LookOnly) {
                $selected = (Get-Cards | Where-Object { Test-Selected $_ } | ForEach-Object { Get-Caption $_ }) -join ", "
                Click-Page ("Zur$([char]0xFC)ck"); Wait-Title $first
                Click-Page "Weiter"; Wait-Title $title
                $again = (Get-Cards | Where-Object { Test-Selected $_ } | ForEach-Object { Get-Caption $_ }) -join ", "
                Check ($selected -eq $again) "${Topic}: going back keeps the answer '$selected'"
            }
            $question = (Get-PageItems | Where-Object Id -lt 660 | ForEach-Object Text) -join "|"
            Click-Page "Weiter"
            if (-not (Test-Until { ((Get-PageItems | Where-Object Id -lt 660 | ForEach-Object Text) -join "|") -ne $question })) { throw "Weiter does nothing on '$title'" }
        }
        if ($open) { Note "${Topic}: never asked: $($open -join '; ')" }
        Save-Picture "$Topic Zusammenfassung"
        $rows = @(Get-PageItems | Where-Object { $_.Class -eq "Button" -and $_.Id -ge 620 -and $_.Id -lt 630 })
        Write-Host ("  Summary: " + (($rows | ForEach-Object { $_.Text -replace "`r?`n", " = " }) -join "; "))
        if ($LookOnly) { return @() }
        Check ($rows.Count -eq $steps) "${Topic}: the summary shows all $steps answers"
        Click-Entry $rows[0]; Wait-Title $first
        Click-Page "Weiter"; Wait-Title "Passt alles so?"
        & $Before
        Check ([IO.File]::ReadAllText($settingsFile) -eq $settings) "${Topic}: nothing is saved before the confirmation"
        Click-Page "Jetzt einrichten"
        if ($Allow) {
            if (-not (Test-Until { Get-OwnWindows | Where-Object Class -eq "#32770" })) { throw "Nobody asked about the icons of all users" }
            Start-Sleep -Milliseconds 500; Save-Picture "$Topic Rueckfrage" -Screen
            $dialog = Get-OwnWindows | Where-Object Class -eq "#32770" | Select-Object -First 1
            Click-Entry ([Walk]::Children($dialog.Handle) | Where-Object { $_.Class -eq "Button" -and $_.Id -eq 6 } | Select-Object -First 1)
        }
        if ($Topic -eq "Sicherung anlegen oder laden" -and $Answers.Count) { return }
        Wait-Title $(if ($Answers["Welche Sprache m$([char]0xF6)chtest du?"] -eq "English") { "Done!" } else { "Geschafft!" }) 20
        Start-Sleep -Milliseconds 600
        Save-Picture "$Topic Ergebnis" -Screen
        $lines = @(Get-Cards | ForEach-Object Text)
        Write-Host "  Result: $($lines -join '; ')"
        return $lines
    } catch {
        Note "${Topic}: $_"
        try { Save-Picture "$Topic FEHLER" -Screen } catch {}
        $dialog = Get-OwnWindows | Where-Object Class -eq "#32770" | Select-Object -First 1
        if ($dialog) { [void][Walk]::PostMessage($dialog.Handle, 0x10, [IntPtr]::Zero, [IntPtr]::Zero) }
    }
}
function Test-Area([string]$Title) {
    $panel = Get-Panel $Title; if (-not $panel) { Note "The panel $Title is missing"; return }
    $work = [Windows.Forms.Screen]::PrimaryScreen.WorkingArea
    $main = Get-Main
    $a = $panel.Area
    Check ($a.Left -ge 0 -and $a.Top -ge 0 -and $a.Right -le [Walk]::GetSystemMetrics(0) -and $a.Bottom -le $work.Bottom) "The panel $Title is completely on the screen"
    foreach ($other in @(Get-OwnWindows | Where-Object { $_.Class -eq "DesktopPlus.Rust.Window" -and $_.Handle -ne $panel.Handle -and $_.Text -ne "DesktopPlus M" })) {
        $b = $other.Area
        if ($a.Left -lt $b.Right -and $b.Left -lt $a.Right -and $a.Top -lt $b.Bottom -and $b.Top -lt $a.Bottom) { Note "The panel $Title overlaps $($other.Text)" }
    }
}

function Test-Introduction {
    Write-Host "== Introduction: skip"
    Reset-Data; Start-Program
    Wait-Title "Dein erstes Panel"; Save-Picture "Einfuehrung 1"
    Click-Page "Überspringen"
    Check-Until { -not (Get-Page) } "Skipping shows the overview"
    Save-Picture "Uebersicht nach Ueberspringen"
    Stop-Program; Start-Program
    Check (-not (Get-Page)) "The introduction does not return after skipping"

    Write-Host "== Introduction: complete"
    Click-Navigation "Allgemein"; Start-Sleep -Milliseconds 600; Save-Picture "Allgemein"
    $show = [Walk]::Children((Get-Main).Handle) | Where-Object { $_.Class -eq "Button" -and $_.Text -eq "Einführung anzeigen" } | Select-Object -First 1
    if (-not $show) { throw "General has no button for the introduction" }
    # The button is further down on this page.
    $middle = (Get-Main).Area; Move-Pointer ([int](($middle.Left + $middle.Right) / 2)) ([int](($middle.Top + $middle.Bottom) / 2))
    foreach ($turn in 1..12) { [Walk]::mouse_event(0x800, 0, 0, -120, [IntPtr]::Zero); Start-Sleep -Milliseconds 80 }
    Start-Sleep -Milliseconds 500; Save-Picture "Allgemein unten"
    $show = [Walk]::Children((Get-Main).Handle) | Where-Object { $_.Class -eq "Button" -and $_.Text -eq "Einführung anzeigen" } | Select-Object -First 1
    Click-Entry $show
    Wait-Title "Dein erstes Panel"
    Click-Page "Dokumente"; Wait-Title "Das ist dein Panel"
    Check-Until { Get-Panel "Dokumente" } "The first panel opens"
    Test-Area "Dokumente"; Save-Picture "Einfuehrung 2" -Screen
    $area = (Get-Panel "Dokumente").Area
    Drag ($area.Left + 90) ($area.Top + 24) 20 60
    $moved = (Get-Panel "Dokumente").Area
    Check ($moved.Top -ne $area.Top) "The panel can be moved by its title"
    Drag ($moved.Right - 8) ($moved.Bottom - 8) -40 50
    Check ((Get-Panel "Dokumente").Area.Height -ne $moved.Height) "The panel can be resized at its corner"
    Save-Picture "Einfuehrung 2 ausprobiert" -Screen
    Click-Page "Anderen Ordner wählen"; Wait-Title "Dein erstes Panel"
    Check (-not (Get-Panel "Dokumente")) "Choosing another folder removes the tried panel"
    Click-Page "Anderer Ordner"; Select-Folder $projects
    Wait-Title "Das ist dein Panel"
    Check-Until { Get-Panel "Projekte" } "An own folder gets a panel"
    Click-Page "Weiter"; Wait-Title "Geschafft!"
    Click-Page "Mit Windows starten"
    Check-Until { Test-Startup } "The switch really adds the program to the Windows start"
    Save-Picture "Einfuehrung 3" -Screen
    Click-Page "Weiteres Panel anlegen"; Wait-Title "Dein erstes Panel"
    Click-Page "Downloads"; Wait-Title "Das ist dein Panel"; Test-Area "Downloads"
    Click-Page "Weiter"; Wait-Title "Geschafft!"; Click-Page "Zur Übersicht"
    Check-Until { -not (Get-Page) } "The introduction ends in the overview"
    Save-Picture "Uebersicht nach Einfuehrung" -Screen
    Check-Until { @((Read-Settings).Windows).Count -eq 2 } "Both panels are saved"
    Stop-Program; Start-Program
    Check ((Get-Panel "Projekte") -and (Get-Panel "Downloads") -and -not (Get-Page)) "After a restart both panels are back, without the introduction"
    Stop-Program
}

function Test-Topics {
    Reset-Data; Start-Program
    Wait-Title "Dein erstes Panel"
    Click-Page "Mit dem Assistenten einrichten"; Wait-Title "Welche Ordner brauchst du oft?"
    Click-Page "Zurück"; Wait-Title "Dein erstes Panel"
    Click-Page "Mit dem Assistenten einrichten"; Wait-Title "Welche Ordner brauchst du oft?"
    [void](Invoke-Topic "Alles einrichten" -Inside @{ "Welche Ordner brauchst du oft?" = "Bilder"; "Wie sollen deine Dateien aussehen?" = "Symbole"; "Welche Farben gefallen dir?" = "Wald"; "Zusammen mit Windows starten?" = "Nein" })
    foreach ($name in "Dokumente", "Downloads", "Bilder") { Test-Area $name }
    Check-Until { @((Read-Settings).Windows).Count -eq 3 } "Three panels are saved"
    Check (((Get-Saved "Dokumente").ViewMode -eq "icons") -and ((Get-Saved "Bilder").ViewMode -eq "photos")) "Documents show icons, pictures show previews"
    Check ((Read-Settings).Appearance.AccentColor -ne "#A5B4FC") "The colors have changed"
    Check (-not (Test-Startup)) "The program is not in the Windows start after No"
    Check (-not (Read-Settings).DesktopAutoSort.AutoSortEnabled) "Automatic sorting stays off"

    [void](Invoke-Topic "Neues Panel anlegen" @{ "Welcher Ordner soll es sein?" = $projects; "Wie sollen deine Dateien aussehen?" = "Liste" })
    Check-Until { (Get-Saved "Projekte").FolderPath -eq $projects } "The new panel shows the chosen folder"; Test-Area "Projekte"
    [void](Invoke-Topic "Neues Panel anlegen" @{ "Was soll das Panel zeigen?" = "Angeheftete Liste" })
    Check-Until { (Get-Saved "Angeheftete Dateien").PanelType -eq "List" } "The pinned list exists"; Test-Area "Angeheftete Dateien"
    [void](Invoke-Topic "Neues Panel anlegen" @{ "Was soll das Panel zeigen?" = "Papierkorb" })
    Check-Until { (Get-Saved "Papierkorb").PanelType -eq "RecycleBin" } "The Recycle Bin panel exists"; Test-Area "Papierkorb"

    [void](Invoke-Topic "Ein Panel anpassen" @{ "Welches Panel möchtest du anpassen?" = "Projekte"; "Wie sollen deine Dateien aussehen?" = "Vorschaubilder"; "Wie möchtest du Dateien öffnen?" = "Ein Klick"; "Soll das Panel immer offen sein?" = "Eingeklappt"; "Soll das Panel fest stehen bleiben?" = "Ja" })
    Check-Until { $saved = Get-Saved "Projekte"; $saved.ViewMode -eq "photos" -and $saved.OpenItemsOnSingleClick -and $saved.IsCollapsed -and $saved.ExpandOnHover -and $saved.MovementMode -eq "locked" } "View, click, folding and fixed position are saved"
    Click-Navigation "Übersicht"; Hide-Pointer; Start-Sleep -Milliseconds 800
    $folded = (Get-Panel "Projekte").Area
    Check ($folded.Height -lt 120) "The panel is folded ($($folded.Height) pixels)"
    Drag ($folded.Left + 90) ($folded.Top + 20) 0 90; Hide-Pointer; Start-Sleep -Milliseconds 1500
    Check ((Get-Panel "Projekte").Area.Top -eq $folded.Top) "The fixed panel cannot be moved"
    Move-Pointer ($folded.Left + 90) ($folded.Top + 20)
    Check-Until { (Get-Panel "Projekte").Area.Height -gt 200 } "It unfolds when the pointer is on it"
    Hide-Pointer
    Check-Until { (Get-Panel "Projekte").Area.Height -lt 120 } "It folds again when the pointer leaves"
    [void](Invoke-Topic "Ein Panel anpassen" @{ "Welches Panel möchtest du anpassen?" = "Projekte"; "Soll das Panel immer offen sein?" = "Immer offen"; "Soll das Panel fest stehen bleiben?" = "Nein" })
    Check-Until { $saved = Get-Saved "Projekte"; -not $saved.IsCollapsed -and -not $saved.ExpandOnHover -and $saved.MovementMode -ne "locked" -and $saved.ViewMode -eq "photos" } "The panel is open and movable again and keeps its view"
    Check ((Get-Panel "Projekte").Area.Height -gt 200) "The panel has its old height"

    [void](Invoke-Topic "Ordner als Tab hinzufügen" @{ "Welches Panel bekommt den Ordner?" = "Downloads"; "Welcher Ordner soll es sein?" = "Dokumente" })
    Check-Until { @((Get-Saved "Downloads").Tabs).Count -eq 2 } "The panel has a second tab"

    [void](Invoke-Topic "Mit Dateien im Panel arbeiten")
    Click-Page "Zur Übersicht"
    Check-Until { -not (Get-Page) } "The explanation ends in the overview"

    [void](Invoke-Topic "Hilfe und Fehler melden")
    Click-Page "Zur Übersicht"
    Check-Until { -not (Get-Page) } "The help topic ends in the overview"

    [void](Invoke-Topic "Aussehen ändern" @{ "Welche Farben gefallen dir?" = "Tageslicht"; "Wie soll der Hintergrund aussehen?" = "Deckend (ohne Transparenz)"; "Wie groß soll die Schrift sein?" = "Groß"; "Sollen Panels runde Ecken haben?" = "Nein" })
    Check-Until { $look = (Read-Settings).Appearance; $look.GlassMode -eq "solid" -and $look.ItemFontSize -eq 18 -and -not $look.RoundedCorners } "Background, text size and corners are saved"
    Check ((Measure-Dark "Dokumente") -gt 200) "Names are readable on a light panel ($(Measure-Dark "Dokumente") dark pixels)"
    Click-Navigation "Darstellung"; Start-Sleep -Milliseconds 900; Save-Picture "Darstellung danach"

    [void](Invoke-Topic "Sortierregel anlegen" @{ "Für welche Dateien gilt die Regel?" = "Bilder", "Videos"; "Wohin sollen diese Dateien?" = "Projekte" })
    Check-Until { $rule = @((Read-Settings).DesktopAutoSort.Rules)[0]; $rule.TargetPanelName -eq "Projekte" -and $rule.Extensions -contains ".jpg" -and $rule.Extensions -contains ".mp4" } "The rule is saved and comes first"
    Click-Navigation "Sortierregeln"; Start-Sleep -Milliseconds 900; Save-Picture "Sortierregeln danach"

    New-Samples $desktop "Urlaub.jpg", "Rechnung.pdf"
    [void](Invoke-Topic "Dateien vom Desktop sortieren" @{ "Soll der Desktop aufgeräumt werden?" = "Einmal aufräumen" })
    Check-Until { (Test-Path (Join-Path $projects "Urlaub.jpg")) -and -not (Test-Path (Join-Path $desktop "Rechnung.pdf")) } "The desktop is tidied up, the picture follows the new rule" 20
    Check (@(Get-ChildItem $documents, $downloads, (Split-Path $projects), (Join-Path $env:APPDATA "DesktopPlus"), (Join-Path $env:LOCALAPPDATA "DesktopPlus") -Recurse -File -Filter "Rechnung.pdf" -ErrorAction SilentlyContinue).Count -eq 1) "The document still exists exactly once"
    Check (-not (Read-Settings).DesktopAutoSort.AutoSortEnabled) "Once does not switch on automatic sorting"
    Save-Picture "Desktop danach" -Screen
    [void](Invoke-Topic "Dateien vom Desktop sortieren" @{ "Soll der Desktop aufgeräumt werden?" = "Immer automatisch" })
    Check-Until { (Read-Settings).DesktopAutoSort.AutoSortEnabled } "Automatic sorting is on"
    # The program waits until a new file has not changed for 30 seconds.
    New-Samples $desktop "Strand.jpg"
    Check-Until { Test-Path (Join-Path $projects "Strand.jpg") } "A new file is sorted by itself" 90
    [void](Invoke-Topic "Dateien vom Desktop sortieren" @{ "Soll der Desktop aufgeräumt werden?" = "Nein, alles so lassen" })
    Check-Until { -not (Read-Settings).DesktopAutoSort.AutoSortEnabled } "Automatic sorting is off again"

    [void](Invoke-Topic "Panels ein- und ausblenden" @{ "Welche Panels möchtest du sehen?" = "Papierkorb" })
    Check-Until { -not (Get-Panel "Papierkorb") -and (Get-Panel "Projekte") } "Only the deselected panel is hidden"
    [void](Invoke-Topic "Panels ein- und ausblenden" @{ "Welche Panels möchtest du sehen?" = "Papierkorb" })
    Check-Until { Get-Panel "Papierkorb" } "The panel is visible again"

    [void](Invoke-Topic "Layout speichern oder laden")
    Check-Until { @((Read-Settings).Layouts).Count -eq 1 } "The layout is saved"
    [void](Invoke-Topic "Ein Panel entfernen" @{ "Welches Panel möchtest du entfernen?" = "Projekte" })
    Check-Until { -not (Get-Panel "Projekte") -and -not (Get-Saved "Projekte") } "The panel is gone"
    Check (Test-Path (Join-Path $projects "Urlaub.jpg")) "The folder and its files are still there"
    [void](Invoke-Topic "Layout speichern oder laden" @{ "Was möchtest du tun?" = "Layout 1 laden" })
    Check-Until { (Get-Panel "Projekte") -and (Get-Saved "Projekte") } "Loading the layout brings the panel back"

    $count = @(Get-ChildItem $backups -Filter *.json).Count
    [void](Invoke-Topic "Sicherung anlegen oder laden")
    Check-Until { @(Get-ChildItem $backups -Filter *.json).Count -gt $count } "The backup exists"
    [void](Invoke-Topic "Sicherung anlegen oder laden" @{ "Was möchtest du tun?" = "Eine Sicherung zurückholen" })
    Check-Until { Get-OwnWindows | Where-Object Class -eq "#32768" } "The list of backups opens"
    Save-Picture "Sicherungen Liste" -Screen
    [void](Send-Keys @(0x1B)); Start-Sleep -Milliseconds 800
    Save-Picture "Sicherungen danach"

    [void](Invoke-Topic "Tastenkürzel wählen" @{ "Welche Tasten zum Ausblenden?" = "Strg + Alt + D"; "Welche Tasten zum Vorholen?" = "Strg + Alt + V" })
    Check-Until { $keys = (Read-Settings).GlobalShortcuts; $keys.HidePanelsHotkey -eq "Ctrl + Alt + D" -and $keys.ForegroundPanelsHotkey -eq "Ctrl + Alt + V" } "The shortcuts are saved"
    [void](Send-Keys @(0x11, 0x12, 0x44)); Check-Until { -not (Get-Panel "Projekte") } "The new shortcut hides the panels"
    [void](Send-Keys @(0x11, 0x12, 0x44)); Check-Until { Get-Panel "Projekte" } "The new shortcut shows them again"

    [void](Invoke-Topic "Start und Updates" @{ "Zusammen mit Windows starten?" = "Ja"; "Was soll das X am Hauptfenster tun?" = "Programm beenden"; "Updates automatisch installieren?" = "Ja" })
    Check-Until { $all = Read-Settings; $all.StartWithWindows -and $all.CloseBehavior -eq "Exit" -and $all.AutoCheckUpdates } "Start, close button and updates are saved"
    Check (Test-Startup) "The program is in the Windows start"
    [void](Invoke-Topic "Start und Updates" @{ "Zusammen mit Windows starten?" = "Nein"; "Updates automatisch installieren?" = "Nein" })
    Check-Until { -not (Test-Startup) -and -not (Read-Settings).AutoCheckUpdates } "Both are off again"

    [void](Invoke-Topic "Panels ausrichten" @{ "Wo sollen die Panels anfangen?" = "Oben links"; "Wie viele Spalten sollen es sein?" = "Eine Spalte"; "Sollen alle Panels eingeklappt werden?" = "Ja"; "Soll das Raster erhalten bleiben?" = "Ja" })
    Check-Until { $all = Read-Settings; $all.PanelGrid.Active -and $all.PanelGrid.Corner -eq "TopLeft" -and @($all.Windows | Where-Object { -not $_.IsHidden -and -not $_.IsCollapsed }).Count -eq 0 } "The panels are arranged and folded"
    Start-Sleep -Milliseconds 800
    $grid = @((Read-Settings).Windows | Where-Object { -not $_.IsHidden } | Sort-Object Top)
    Check (@($grid.Left | Sort-Object -Unique).Count -eq 1 -and @($grid.Width | Sort-Object -Unique).Count -eq 1) "All panels lie in one column with the same width"
    Save-Picture "Raster danach" -Screen

    [void](Invoke-Topic "Sprache wählen" @{ "Welche Sprache möchtest du?" = "English" })
    Check-Until { (Read-Settings).Language -eq "en" } "The language is saved"
    Click-Page "Set up something else"; Wait-Title "What can I help you with?"; Click-Page "Choose the language"; Click-Page "Next"
    Click-Page "Deutsch"; Click-Page "Next"; Wait-Title "Is everything right?"; Click-Page "Set up now"; Wait-Title "Geschafft!"
    Check-Until { (Read-Settings).Language -eq "de" } "The way back to German works from the English assistant"

    # The X of the main window follows the answer given above.
    $main = Get-Main
    [void][Walk]::PostMessage($main.Handle, 0x10, [IntPtr]::Zero, [IntPtr]::Zero)
    Check ($script:app.WaitForExit(15000)) "The X ends the program after that answer"
    Start-Program
    Check ((Get-Panel "Projekte") -and (Get-Panel "Bilder") -and -not (Get-Page)) "After a restart everything is as it was"
    [void](Invoke-Topic "Start und Updates" @{ "Was soll das X am Hauptfenster tun?" = "Weiterlaufen (empfohlen)" })
    [void][Walk]::PostMessage((Get-Main).Handle, 0x10, [IntPtr]::Zero, [IntPtr]::Zero); Start-Sleep -Seconds 2
    Check (-not $script:app.HasExited -and -not (Get-Main) -and (Get-Panel "Projekte")) "The X only closes the window after the other answer"
    $script:app.Kill(); $script:app.WaitForExit()
}

# Puts real icons from the real desktop into panels and gets them back.
function Test-Desktop {
    $shared = [Environment]::GetFolderPath("CommonDesktopDirectory")
    Get-ChildItem -LiteralPath $desktop, $shared -Force | Where-Object Name -ne "desktop.ini" | Remove-Item -Recurse -Force
    Reset-Data; Start-Program
    Click-Navigation "Assistent"; Click-Page "Desktop-Symbole aufräumen"; Click-Page "Weiter"
    Wait-Title "Dein Desktop ist schon aufgeräumt"; Save-Picture "Leerer Desktop"

    $shell = New-Object -ComObject WScript.Shell
    $targets = @{ "Editor" = "$env:WINDIR\System32\notepad.exe"; "Rechner" = "$env:WINDIR\System32\calc.exe"; "Schach" = "$env:SystemDrive\Spiele\Schach\schach.exe"; "Kasse" = "$env:WINDIR\System32\cmd.exe" }
    foreach ($name in $targets.Keys) { $link = $shell.CreateShortcut((Join-Path $desktop "$name.lnk")); $link.TargetPath = $targets[$name]; $link.Save() }
    [IO.File]::WriteAllText((Join-Path $desktop "Wetter.url"), "[InternetShortcut]`r`nURL=https://example.org/`r`n")
    New-Samples $desktop "Notiz.txt"
    foreach ($name in "Gemeinsam", "Browser") { Copy-Item (Join-Path $desktop "Editor.lnk") (Join-Path $shared "$name.lnk") }
    function Get-Icons { @(Get-ChildItem -LiteralPath $desktop, $shared -Force | Where-Object Name -ne "desktop.ini" | ForEach-Object Name | Sort-Object) -join ", " }
    function Get-Names([string]$Title) { @((Get-Saved $Title).PinnedItems | ForEach-Object { [IO.Path]::GetFileName($_) } | Sort-Object) -join ", " }

    # Files and websites stay, "Kasse" goes to a panel for work.
    [void](Invoke-Topic "Desktop-Symbole aufräumen" @{ "Welche Panels möchtest du dafür?" = "Webseiten", "Dateien und Ordner", "Arbeit"; "Symbole für Arbeit" = "Kasse" } -Allow)
    Check-Until { (Get-Icons) -eq "Notiz.txt, Wetter.url" } "The chosen icons have left the desktop, the others stay ($(Get-Icons))" 20
    Check-Until { (Get-Names "Programme") -eq "Browser.lnk, Editor.lnk, Gemeinsam.lnk, Rechner.lnk" } "Programs are in their panel ($(Get-Names "Programme"))"
    Check ((Get-Names "Spiele") -eq "Schach.lnk") "The game is in its panel ($(Get-Names "Spiele"))"
    Check ((Get-Names "Arbeit") -eq "Kasse.lnk") "The panel for work has the chosen icon ($(Get-Names "Arbeit"))"
    foreach ($title in "Programme", "Spiele", "Arbeit") {
        Check (@((Get-Saved $title).PinnedItems | Where-Object { -not (Test-Path -LiteralPath $_) }).Count -eq 0) "Everything in $title exists"
        Test-Area $title
    }
    Click-Navigation "Übersicht"; Hide-Pointer
    Check-Until { (Get-Panel "Programme").Area.Height -lt 120 } "The new panel is folded"
    $folded = (Get-Panel "Programme").Area
    Move-Pointer ($folded.Left + 90) ($folded.Top + 20)
    Check-Until { (Get-Panel "Programme").Area.Height -gt 200 } "It unfolds when the pointer is on it"
    Start-Sleep -Seconds 1
    # Taken without Save-Picture, which moves the pointer away.
    $area = (Get-Panel "Programme").Area
    $bitmap = New-Object Drawing.Bitmap $area.Width, $area.Height
    $graphics = [Drawing.Graphics]::FromImage($bitmap); $graphics.CopyFromScreen($area.Left, $area.Top, 0, 0, $bitmap.Size)
    $file = Join-Path $output "Panel Programme offen.png"; $bitmap.Save($file, [Drawing.Imaging.ImageFormat]::Png); $graphics.Dispose(); $bitmap.Dispose(); $script:pictures += $file
    Hide-Pointer
    Check-Until { (Get-Panel "Programme").Area.Height -lt 120 } "It folds again when the pointer leaves"

    # The rest goes together into one panel that stays open.
    [void](Invoke-Topic "Desktop-Symbole aufräumen" @{ "Ein Panel oder mehrere?" = "Ein Panel"; "Soll das Panel immer offen sein?" = "Immer offen" })
    Check-Until { (Get-Icons) -eq "" } "The desktop is empty ($(Get-Icons))"
    Check-Until { (Get-Names "Desktop-Symbole") -eq "Notiz.txt, Wetter.url" } "The rest is in one panel"
    Check ((Get-Panel "Desktop-Symbole").Area.Height -gt 200) "This panel is open"
    Save-Picture "Leerer Desktop mit Panels" -Screen

    foreach ($title in "Programme", "Spiele", "Arbeit", "Desktop-Symbole") { [void](Invoke-Topic "Ein Panel entfernen" @{ "Welches Panel möchtest du entfernen?" = $title }) }
    Check-Until { (Get-Icons) -eq "Browser.lnk, Editor.lnk, Gemeinsam.lnk, Kasse.lnk, Notiz.txt, Rechner.lnk, Schach.lnk, Wetter.url" } "Removing the panels brings every icon back ($(Get-Icons))" 20
    # They stay there for the pages on small screens.
    Stop-Program
}

# Every page once more on small screens and with high scaling, without changing anything.
function Test-Pages([int]$Width, [int]$Height, [int]$Percent) {
    Set-DisplayResolution -Width $Width -Height $Height -Force | Out-Null; Start-Sleep -Seconds 2
    $problem = [Walk]::Scale($Percent); Start-Sleep -Seconds 3
    if ($problem) { Write-Host "  SKIPPED: $Percent % at $Width x ${Height}: $problem"; return }
    Reset-Data; Start-Program
    $main = Get-Main
    Write-Host "  Window $($main.Area.Width) x $($main.Area.Height) at $($main.Area.Left), $($main.Area.Top), $([Walk]::GetDpiForWindow($main.Handle)) dpi"
    Check ([Walk]::GetDpiForWindow($main.Handle) -eq 96 * $Percent / 100) "The program uses $Percent %"
    $a = $main.Area
    Check ($a.Left -ge -8 -and $a.Top -ge -8 -and $a.Right -le $Width + 8 -and $a.Bottom -le [Windows.Forms.Screen]::PrimaryScreen.WorkingArea.Bottom + 8) "The main window fits the screen"
    Wait-Title "Dein erstes Panel"; Save-Picture "Einfuehrung 1" -Screen
    Click-Page "Dokumente"; Wait-Title "Das ist dein Panel"; Start-Sleep -Milliseconds 500; Save-Picture "Einfuehrung 2" -Screen
    Click-Page "Weiter"; Wait-Title "Geschafft!"; Save-Picture "Einfuehrung 3" -Screen
    Click-Page "Zur Übersicht"
    Click-Navigation "Assistent"; Wait-Title "Wobei soll ich dir helfen?"; Save-Picture "Themen"
    foreach ($topic in "Alles einrichten", "Desktop-Symbole aufräumen", "Neues Panel anlegen", "Ein Panel anpassen", "Panels ausrichten", "Ordner als Tab hinzufügen", "Mit Dateien im Panel arbeiten", "Aussehen ändern", "Dateien vom Desktop sortieren", "Panels ein- und ausblenden", "Ein Panel entfernen", "Layout speichern oder laden", "Sicherung anlegen oder laden", "Tastenkürzel wählen", "Start und Updates", "Sprache wählen", "Hilfe und Fehler melden") {
        [void](Invoke-Topic $topic -LookOnly)
    }
    [void](Invoke-Topic "Sortierregel anlegen" @{ "Für welche Dateien gilt die Regel?" = "Bilder" } -LookOnly)
    # One complete setup, because its result needs the most room.
    [void](Invoke-Topic "Alles einrichten" @{ "Welche Ordner brauchst du oft?" = "Bilder" })
    Stop-Program
}

$steps = @(
    @{ Name = "Einfuehrung"; Run = { Test-Introduction } },
    @{ Name = "Themen"; Run = { Test-Topics } },
    @{ Name = "Desktop"; Run = { Test-Desktop } },
    @{ Name = "1366x768"; Run = { Test-Pages 1366 768 100 } },
    @{ Name = "1366x768-125"; Run = { Test-Pages 1366 768 125 } },
    @{ Name = "1920x1080-150"; Run = { Test-Pages 1920 1080 150 } },
    @{ Name = "1024x768"; Run = { Test-Pages 1024 768 100 } }
)
Get-ChildItem -LiteralPath $desktop -Force | Where-Object Name -ne "desktop.ini" | Remove-Item -Recurse -Force
foreach ($folder in $documents, $downloads, $photos) { New-Item -ItemType Directory -Force -Path $folder | Out-Null; Get-ChildItem -LiteralPath $folder -Force | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue }
New-Samples $documents "Haushaltsplan 2027.xlsx", "Reiseplan Norwegen.docx", "Einkaufsliste.txt"
New-Samples $downloads "Bedienungsanleitung.pdf", "Musterfirma Logo.zip"
New-Samples $photos "Garten.png", "See.png"
New-Samples $projects "Gartenhaus Skizze.pdf", "Materialliste.xlsx"
(New-Object -ComObject Shell.Application).MinimizeAll(); Start-Sleep -Seconds 1
foreach ($step in $steps) {
    $script:pass = $step.Name
    Write-Host "##[group]$($step.Name)"
    try { & $step.Run } catch {
        Note "Stopped: $_ $($_.ScriptStackTrace -split "`n" | Select-Object -First 3)"
        try { Save-Picture "ABBRUCH" -Screen } catch {}
        if ($script:app -and -not $script:app.HasExited) { $script:app.Kill(); $script:app.WaitForExit() }
    }
    Write-Host "##[endgroup]"
}
if ($LogPictures) { Write-Host "##[group]Pictures"; Write-Sheets; Write-Host "##[endgroup]" }
Write-Host "$script:passed checks passed, $($script:findings.Count) findings, $($script:pictures.Count) pictures"
$script:findings | ForEach-Object { Write-Host "  - $_" }
if ($script:findings.Count) { throw "$($script:findings.Count) findings" }
