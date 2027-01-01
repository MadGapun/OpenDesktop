# End-to-end checks with the real program, real files and the real installer.
# They change the desktop, AppData and installed programs, so they only run on
# disposable GitHub runners.
param(
    [Parameter(Mandatory = $true)][ValidateSet("Sort", "History", "Install", "UpdateOriginal", "Update", "Versions", "Files", "Input", "Help", "Soak", "Robust", "Eject", "Storage", "Monitors", "Desktop", "Pictures", "Appearance", "Layouts")][string]$Suite,
    [string]$Executable = "",
    [string]$Installer = "",
    [string]$OriginalDirectory = "",
    [string]$OlderDirectory = "",
    [string]$ExpectedVersion = "",
    [string]$ExpectedExecutable = "",
    [int]$Minutes = 8,
    # Writes pictures into the log, for places that cannot load artifacts.
    [switch]$LogPictures
)
$ErrorActionPreference = "Stop"
if ($env:GITHUB_ACTIONS -ne "true") { throw "This script changes user data and only runs on GitHub runners." }
if ($Executable) { $Executable = (Resolve-Path -LiteralPath $Executable).Path }
if ($Installer) { $Installer = (Resolve-Path -LiteralPath $Installer).Path }

$desktop = [Environment]::GetFolderPath("Desktop")
$native = Join-Path $env:APPDATA "DesktopPlus\Native"
$settingsFile = Join-Path $native "settings.json"
$data = Join-Path $env:LOCALAPPDATA "DesktopPlus\Native"
$storage = Join-Path $env:LOCALAPPDATA "DesktopPlus\AutoSortStorage"
$backups = Join-Path $data "Backups"
$updates = Join-Path $data "Updates"
$work = Join-Path ([IO.Path]::GetTempPath()) ("dp-" + [Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Force -Path $work | Out-Null
$script:checks = 0

Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;
public static class DPLife {
    delegate bool EnumProc(IntPtr window, IntPtr data);
    [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc callback, IntPtr data);
    [DllImport("user32.dll")] static extern bool EnumChildWindows(IntPtr parent, EnumProc callback, IntPtr data);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr window, out uint process);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetWindowText(IntPtr window, StringBuilder text, int length);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetClassName(IntPtr window, StringBuilder text, int length);
    [DllImport("user32.dll")] public static extern IntPtr GetDlgItem(IntPtr parent, int id);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr window);
    [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr window, uint message, IntPtr w, IntPtr l);
    [DllImport("user32.dll", EntryPoint="SendMessageW")] public static extern IntPtr Send(IntPtr window, uint message, IntPtr w, IntPtr l);
    [DllImport("user32.dll", CharSet=CharSet.Unicode, EntryPoint="SendMessageW")] public static extern IntPtr SetText(IntPtr window, uint message, IntPtr w, string text);
    [DllImport("user32.dll", CharSet=CharSet.Unicode, EntryPoint="SendMessageW")] static extern IntPtr GetText(IntPtr window, uint message, IntPtr length, StringBuilder text);
    public static string Value(IntPtr field) { var text = new StringBuilder(256); GetText(field, 0xD, (IntPtr)256, text); return text.ToString(); }
    [DllImport("user32.dll")] static extern IntPtr SendMessageTimeout(IntPtr window, uint message, IntPtr w, IntPtr l, uint flags, uint timeout, out IntPtr result);
    [DllImport("user32.dll")] public static extern uint GetGuiResources(IntPtr process, uint kind);
    public static string Place(IntPtr window) { var area = Bounds(window); return area.Left + "," + area.Top + " " + (area.Right - area.Left) + "x" + (area.Bottom - area.Top); }
    [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr window, IntPtr after, int x, int y, int width, int height, uint flags);
    [DllImport("cfgmgr32.dll", CharSet=CharSet.Unicode)] static extern uint CM_Locate_DevNodeW(out uint node, string id, uint flags);
    [DllImport("cfgmgr32.dll", CharSet=CharSet.Unicode)] static extern uint CM_Query_And_Remove_SubTreeW(uint node, out uint veto, StringBuilder name, uint length, uint flags);
    // What "Safely remove" asks Windows to do. Returns an empty text, or what keeps the drive in use.
    public static string RemoveDrive(string id) {
        uint node, veto; var name = new StringBuilder(260);
        var error = CM_Locate_DevNodeW(out node, id, 0); if (error != 0) return "not found, error " + error;
        error = CM_Query_And_Remove_SubTreeW(node, out veto, name, 260, 2);
        return error == 0 ? "" : "error " + error + ", kind " + veto + ", " + name;
    }
    [DllImport("kernel32.dll", CharSet=CharSet.Unicode, SetLastError=true)] static extern Microsoft.Win32.SafeHandles.SafeFileHandle CreateFileW(string name, uint access, uint share, IntPtr security, uint creation, uint flags, IntPtr template);
    [DllImport("kernel32.dll", SetLastError=true)] static extern bool DeviceIoControl(Microsoft.Win32.SafeHandles.SafeFileHandle device, uint code, IntPtr input, uint inputLength, IntPtr output, uint outputLength, out uint returned, IntPtr overlapped);
    // What Explorer does first when a stick is ejected.
    public static bool LockVolume(string volume) {
        using (var handle = CreateFileW(volume, 0xC0000000, 3, IntPtr.Zero, 3, 0, IntPtr.Zero)) {
            uint returned;
            for (var attempt = 0; attempt < 20; attempt++) {
                if (DeviceIoControl(handle, 0x90018, IntPtr.Zero, 0, IntPtr.Zero, 0, out returned, IntPtr.Zero)) return true;
                System.Threading.Thread.Sleep(250);
            }
            return false;
        }
    }
    [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr window, out Rect rect);
    [DllImport("user32.dll")] static extern bool SetCursorPos(int x, int y);
    [StructLayout(LayoutKind.Sequential)] struct Combo { public int Size; public Rect Item, Button; public int State; public IntPtr Window, Edit, List; }
    [DllImport("user32.dll")] static extern bool GetComboBoxInfo(IntPtr window, ref Combo info);
    public static IntPtr ListOf(IntPtr window) { var info = new Combo(); info.Size = Marshal.SizeOf(info); GetComboBoxInfo(window, ref info); return info.List; }
    [DllImport("user32.dll")] static extern IntPtr WindowFromPoint(Point point);
    [DllImport("user32.dll")] static extern IntPtr GetAncestor(IntPtr window, uint flags);
    [DllImport("user32.dll")] static extern void mouse_event(uint flags, int x, int y, int data, IntPtr extra);
    [DllImport("user32.dll")] static extern void keybd_event(byte key, byte scan, uint flags, IntPtr extra);
    [DllImport("shell32.dll")] static extern int Shell_NotifyIconGetRect(ref IconId id, out Rect rect);
    [StructLayout(LayoutKind.Sequential)] public struct Rect { public int Left, Top, Right, Bottom; }
    [StructLayout(LayoutKind.Sequential)] struct Point { public int X, Y; }
    [StructLayout(LayoutKind.Sequential)] struct IconId { public int Size; public IntPtr Window; public int Id; public Guid Guid; }
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern IntPtr FindWindowEx(IntPtr parent, IntPtr after, string kind, string title);
    // The window with the icons on the desktop belongs to Progman or to a WorkerW.
    public static IntPtr DesktopView() {
        var result = IntPtr.Zero;
        EnumWindows((window, data) => { var view = FindWindowEx(window, IntPtr.Zero, "SHELLDLL_DefView", null); if (view == IntPtr.Zero) return true; result = view; return false; }, IntPtr.Zero);
        return result;
    }
    [DllImport("kernel32.dll")] static extern IntPtr OpenProcess(uint access, bool inherit, uint process);
    [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr handle);
    [DllImport("kernel32.dll")] static extern IntPtr VirtualAllocEx(IntPtr process, IntPtr address, IntPtr size, uint type, uint protection);
    [DllImport("kernel32.dll")] static extern bool VirtualFreeEx(IntPtr process, IntPtr address, IntPtr size, uint type);
    [DllImport("kernel32.dll")] static extern bool WriteProcessMemory(IntPtr process, IntPtr address, byte[] data, IntPtr size, IntPtr written);
    [DllImport("kernel32.dll")] static extern bool ReadProcessMemory(IntPtr process, IntPtr address, byte[] data, IntPtr size, IntPtr read);
    [DllImport("user32.dll")] static extern bool ClientToScreen(IntPtr window, ref Point point);
    // Names and places of the icons. The list belongs to Explorer, so the answers have to be read from its memory.
    public static Dictionary<string, Rect> Icons() {
        var result = new Dictionary<string, Rect>(); var list = DesktopIcons();
        uint owner; GetWindowThreadProcessId(list, out owner);
        var process = OpenProcess(0x38, false, owner);
        var memory = VirtualAllocEx(process, IntPtr.Zero, (IntPtr)4096, 0x3000, 4);
        try {
            var origin = new Point(); ClientToScreen(list, ref origin);
            var count = (int)Send(list, 0x1004, IntPtr.Zero, IntPtr.Zero);
            for (var index = 0; index < count; index++) {
                var item = new byte[80]; BitConverter.GetBytes((long)memory + 1024).CopyTo(item, 24); BitConverter.GetBytes(512).CopyTo(item, 32);
                WriteProcessMemory(process, memory, item, (IntPtr)80, IntPtr.Zero);
                var length = (int)Send(list, 0x1073, (IntPtr)index, memory);
                var text = new byte[1024]; ReadProcessMemory(process, memory + 1024, text, (IntPtr)1024, IntPtr.Zero);
                var area = new byte[16]; area[0] = 1; WriteProcessMemory(process, memory, area, (IntPtr)16, IntPtr.Zero);
                Send(list, 0x100E, (IntPtr)index, memory); ReadProcessMemory(process, memory, area, (IntPtr)16, IntPtr.Zero);
                result[Encoding.Unicode.GetString(text, 0, Math.Max(0, length) * 2)] = new Rect { Left = origin.X + BitConverter.ToInt32(area, 0), Top = origin.Y + BitConverter.ToInt32(area, 4), Right = origin.X + BitConverter.ToInt32(area, 8), Bottom = origin.Y + BitConverter.ToInt32(area, 12) };
            }
        } finally { VirtualFreeEx(process, memory, IntPtr.Zero, 0x8000); CloseHandle(process); }
        return result;
    }
    public static IntPtr DesktopIcons() { return FindWindowEx(DesktopView(), IntPtr.Zero, "SysListView32", null); }
    public static Rect Bounds(IntPtr window) { Rect rect; GetWindowRect(window, out rect); return rect; }
    public static IntPtr At(int x, int y) { return GetAncestor(WindowFromPoint(new Point { X = x, Y = y }), 2); }
    public static string Describe(IntPtr window) { var name = new StringBuilder(256); GetClassName(window, name, 256); var text = new StringBuilder(256); GetWindowText(window, text, 256); return name + "|" + text; }
    public static void Move(int x, int y) { SetCursorPos(x, y); mouse_event(1, 0, 0, 0, IntPtr.Zero); }
    public static void Button(bool down) { mouse_event(down ? 2u : 4u, 0, 0, 0, IntPtr.Zero); }
    public static void Key(byte key, bool down) { keybd_event(key, 0, down ? 0u : 2u, IntPtr.Zero); }
    public static bool HasTrayIcon(IntPtr window) { var id = new IconId { Window = window, Id = 1 }; id.Size = Marshal.SizeOf(id); Rect rect; return Shell_NotifyIconGetRect(ref id, out rect) == 0; }
    public static IntPtr Menu(int process) {
        var result = IntPtr.Zero;
        EnumWindows((window, data) => { uint owner; GetWindowThreadProcessId(window, out owner); var name = new StringBuilder(256); GetClassName(window, name, 256);
            if (owner == process && name.ToString() == "#32768" && IsWindowVisible(window)) { result = window; return false; } return true; }, IntPtr.Zero);
        return result;
    }
    public static bool Responds(IntPtr window) { IntPtr result; return SendMessageTimeout(window, 0, IntPtr.Zero, IntPtr.Zero, 2, 5000, out result) != IntPtr.Zero; }
    public static Dictionary<string, IntPtr> Windows(int process) {
        var result = new Dictionary<string, IntPtr>();
        EnumWindows((window, data) => { uint owner; GetWindowThreadProcessId(window, out owner);
            if (owner == process) { var text = new StringBuilder(512); GetWindowText(window, text, 512); var name = new StringBuilder(256); GetClassName(window, name, 256);
                if (text.Length > 0) result[name + "|" + (text.ToString() == "DesktopPlus M" ? "DesktopPlus" : text.ToString())] = window; }
            return true; }, IntPtr.Zero);
        return result;
    }
    public static IntPtr Child(IntPtr parent, string caption) {
        var result = IntPtr.Zero;
        EnumChildWindows(parent, (window, data) => { var text = new StringBuilder(2048); GetWindowText(window, text, 2048); if (text.ToString() == caption) { result = window; return false; } return true; }, IntPtr.Zero);
        return result;
    }
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern IntPtr FindWindow(string kind, string title);
    [DllImport("user32.dll")] public static extern int GetDlgCtrlID(IntPtr window);
    [DllImport("user32.dll")] public static extern IntPtr GetParent(IntPtr window);
    public static IntPtr ChildOfClass(IntPtr parent, string kind) {
        var result = IntPtr.Zero;
        EnumChildWindows(parent, (window, data) => { var name = new StringBuilder(256); GetClassName(window, name, 256); if (name.ToString() == kind) { result = window; return false; } return true; }, IntPtr.Zero);
        return result;
    }
    public static string Texts(IntPtr parent) {
        var result = new StringBuilder();
        EnumChildWindows(parent, (window, data) => { var text = new StringBuilder(2048); GetWindowText(window, text, 2048); if (text.Length > 0) result.AppendLine(text.ToString()); return true; }, IntPtr.Zero);
        return result.ToString();
    }
}
'@

function Check([bool]$Condition, [string]$Description) {
    if (-not $Condition) { throw "FAILED: $Description" }
    $script:checks++
    Write-Host "  ok  $Description"
}
function Wait-For([scriptblock]$Condition, [string]$Description, [int]$Seconds = 20) {
    $timer = [Diagnostics.Stopwatch]::StartNew()
    while (-not (& $Condition)) {
        if ($timer.Elapsed.TotalSeconds -gt $Seconds) { throw "TIMEOUT: $Description" }
        Start-Sleep -Milliseconds 100
    }
}
function Write-Settings([hashtable]$Settings) {
    New-Item -ItemType Directory -Force -Path $native | Out-Null
    [IO.File]::WriteAllText($settingsFile, ($Settings | ConvertTo-Json -Depth 12), (New-Object Text.UTF8Encoding $false))
}
function Read-Settings { [IO.File]::ReadAllText($settingsFile) | ConvertFrom-Json }
function Get-Named([int]$Id, [string]$Title) {
    foreach ($entry in [DPLife]::Windows($Id).GetEnumerator()) {
        if ($entry.Key -like "DesktopPlus*|$Title") { return $entry.Value }
    }
    return [IntPtr]::Zero
}
function Start-App([string]$Path, [string[]]$Arguments = @()) {
    $parameters = @{ FilePath = $Path; PassThru = $true }
    if ($Arguments.Count) { $parameters.ArgumentList = $Arguments }
    $process = Start-Process @parameters
    [void]$process.Handle
    Wait-For { $process.HasExited -or (Get-Named $process.Id "DesktopPlus") -ne [IntPtr]::Zero } "main window of $Path"
    if ($process.HasExited) { throw "DesktopPlus exited during start with code $($process.ExitCode)" }
    return $process
}
function Send-Command($Process, [int]$Command) {
    $main = Get-Named $Process.Id "DesktopPlus"
    [void][DPLife]::PostMessage($main, 0x111, [IntPtr]$Command, [IntPtr]::Zero)
}
function Stop-App($Process) {
    Send-Command $Process 204
    if (-not $Process.WaitForExit(15000)) { throw "DesktopPlus did not exit: $(([DPLife]::Windows($Process.Id)).Keys -join '; ')" }
    if ($Process.ExitCode -ne 0) { throw "DesktopPlus exited with code $($Process.ExitCode)" }
}
function Get-Contents([string[]]$Roots) {
    # Content hash -> paths. Every sample file has unique contents.
    $result = @{}
    foreach ($root in $Roots) {
        if (-not (Test-Path -LiteralPath $root)) { continue }
        foreach ($file in Get-ChildItem -LiteralPath $root -Recurse -File -Force) {
            $hash = (Get-FileHash -LiteralPath $file.FullName -Algorithm SHA256 -ErrorAction SilentlyContinue).Hash
            if (-not $hash) { $hash = "locked:" + $file.Name }
            if (-not $result.ContainsKey($hash)) { $result[$hash] = @() }
            $result[$hash] += $file.FullName
        }
    }
    return $result
}
function New-Sample([string]$Path) {
    [IO.File]::WriteAllText($Path, ("Sample " + [Guid]::NewGuid()), [Text.Encoding]::UTF8)
}
function Restore-Newest([string]$Path) {
    $process = Start-Process -FilePath $Path -ArgumentList "--restore-before-uninstall", "--language=german" -PassThru
    [void]$process.Handle
    $script:dialogWindow = [IntPtr]::Zero
    Wait-For {
        if ($process.HasExited) { return $true }
        foreach ($entry in [DPLife]::Windows($process.Id).GetEnumerator()) {
            if ([DPLife]::IsWindowVisible($entry.Value) -and [DPLife]::GetDlgItem($entry.Value, 801) -ne [IntPtr]::Zero) { $script:dialogWindow = $entry.Value; return $true }
        }
        return $false
    } "restore dialog"
    if ($process.HasExited) { throw "Restore ended without a dialog, code $($process.ExitCode)" }
    Start-Sleep -Milliseconds 500
    [void][DPLife]::PostMessage($script:dialogWindow, 0x111, [IntPtr]1, [IntPtr]::Zero)
    if (-not $process.WaitForExit(30000)) { throw "Restore did not finish: $(([DPLife]::Windows($process.Id)).Keys -join '; ')" }
    return $process.ExitCode
}
function Reset-Data {
    Remove-Item -LiteralPath (Join-Path $env:APPDATA "DesktopPlus"), (Join-Path $env:LOCALAPPDATA "DesktopPlus") -Recurse -Force -ErrorAction SilentlyContinue
}
$ue = [char]0xDC; $ae = [char]0xE4; $ss = [char]0xDF
$japanese = -join ([char]0x65E5, [char]0x672C)

switch ($Suite) {
    "Sort" {
        Reset-Data
        # Nothing else on the runner's desktop may influence the comparison.
        Get-ChildItem -LiteralPath $desktop -Force | Where-Object Name -ne "desktop.ini" | Remove-Item -Recurse -Force
        $names = @("Bericht.pdf", "${ue}bersicht M${ae}rz gro${ss}.docx", "$japanese.txt", "Archiv.tar.gz", "ohne_endung", "Bild.JPG", "Punkt am Anfang.txt",
            "Tabelle (1).xlsx", "Skript 100% & Co.ps1", (("Langer Name " * 9).Trim() + ".txt"), "Musik.mp3", "Film.mp4", "Setup.exe")
        foreach ($name in $names) { New-Sample (Join-Path $desktop $name) }
        New-Sample (Join-Path $desktop "Schreibschutz.txt")
        Set-ItemProperty -LiteralPath (Join-Path $desktop "Schreibschutz.txt") -Name IsReadOnly -Value $true
        $folder = Join-Path $desktop "Mein Ordner"
        New-Item -ItemType Directory -Path (Join-Path $folder "Unterordner") | Out-Null
        New-Sample (Join-Path $folder "Unterordner\Tief.txt")
        # A file with the same name already exists at the destination. Its folder with the
        # English name of earlier versions stays in use.
        New-Item -ItemType Directory -Force -Path (Join-Path $storage "Documents") | Out-Null
        New-Sample (Join-Path $storage "Documents\Bericht.pdf")
        $before = Get-Contents @($desktop, $storage)
        $total = @(Get-ChildItem -LiteralPath $desktop -Recurse -File -Force).Count
        # Moving this one would exceed the classic Windows path limit of 260 characters.
        $veryLong = Join-Path $desktop ("Zu lang " + ("x" * 195) + ".txt")
        New-Sample $veryLong
        $veryLongHash = (Get-FileHash -LiteralPath $veryLong).Hash
        $lockedPath = Join-Path $desktop "Geoeffnet.pdf"
        New-Sample $lockedPath
        $locked = [IO.File]::Open($lockedPath, "Open", "ReadWrite", "None")
        Write-Settings @{ Language = "de"; CloseBehavior = "Exit"; Windows = @() }
        $app = Start-App $Executable
        try {
            Start-Sleep -Seconds 3
            Check (@(Get-ChildItem -LiteralPath $desktop -Recurse -File -Force).Count -eq $total + 2) "starting the program moves nothing by itself"
            Send-Command $app 233
            Wait-For { (Test-Path -LiteralPath $backups) -and @(Get-ChildItem -LiteralPath $desktop -File -Force | Where-Object { $_.Name -ne "desktop.ini" -and $_.FullName -ne $veryLong }).Count -le 1 } "sorting" 40
            Start-Sleep -Seconds 2
            $after = Get-Contents @($desktop, $storage)
            $missing = @($before.Keys | Where-Object { -not $after.ContainsKey($_) })
            Check ($missing.Count -eq 0) "sorting: all $($before.Count) files still exist with identical contents"
            Check (@($before.Keys | Where-Object { $after[$_].Count -ne $before[$_].Count }).Count -eq 0) "sorting: no file was duplicated"
            Check ($after.ContainsKey($veryLongHash)) "sorting: a file whose new path would be too long is not lost (now: $($after[$veryLongHash]))"
            Check (Test-Path -LiteralPath $lockedPath) "sorting: a file opened by another program stays in place"
            Check (Test-Path -LiteralPath (Join-Path $storage "Documents\Bericht (1).pdf")) "sorting: an existing file is not overwritten, the new one gets a number"
            Check (Test-Path -LiteralPath (Join-Path $storage "Ordner\Mein Ordner\Unterordner\Tief.txt")) "sorting: folders move with their contents"
            Check ((Get-Item -LiteralPath (Join-Path $storage "Documents\Schreibschutz.txt")).IsReadOnly) "sorting: attributes are kept"
            foreach ($name in $names) { if (-not @($after.Values | ForEach-Object { $_ } | Where-Object { [IO.Path]::GetFileName($_) -eq $name -or $name -eq "Bericht.pdf" }).Count) { throw "Name changed: $name" } }
            Check $true "sorting: names including umlauts, Japanese, long and special names are kept"
        } finally { $locked.Dispose(); if (-not $app.HasExited) { Stop-App $app } }
        $lockedHash = (Get-FileHash -LiteralPath $lockedPath).Hash
        $code = Restore-Newest $Executable
        $restored = Get-Contents @($desktop)
        Check ($code -eq 0) "restore: finished without skipped files"
        foreach ($hash in $before.Keys) {
            foreach ($path in @($before[$hash] | Where-Object { $_.StartsWith($desktop) })) {
                if (-not ($restored.ContainsKey($hash) -and $restored[$hash] -contains $path)) { throw "Not restored: $path" }
            }
        }
        Check ($restored[$veryLongHash] -contains $veryLong) "restore: the file with the very long name is on the desktop"
        Check $true "restore: every file is back on the desktop under its old name"
        Check ($restored.ContainsKey($lockedHash)) "restore: the locked file was never touched"
        Check (Test-Path -LiteralPath (Join-Path $storage "Documents\Bericht.pdf")) "restore: files that were already stored stay there"
    }
    "History" {
        # How far back can sorted files be returned to the desktop?
        Reset-Data
        Get-ChildItem -LiteralPath $desktop -Force | Where-Object Name -ne "desktop.ini" | Remove-Item -Recurse -Force
        $first = Join-Path $desktop "Erste Datei.pdf"
        New-Sample $first
        Write-Settings @{ Language = "de"; CloseBehavior = "Exit"; Windows = @(); DesktopAutoSort = @{ AutoSortEnabled = $true } }
        $app = Start-App $Executable
        Send-Command $app 233
        Wait-For { -not (Test-Path -LiteralPath $first) } "first sort"
        foreach ($number in 1..7) {
            Start-Sleep -Seconds 2
            $path = Join-Path $desktop "Neu $number.txt"
            New-Sample $path
            if ($number -eq 1) { Start-Sleep -Seconds 15; Check (Test-Path -LiteralPath $path) "automatic sorting leaves a new file alone at first" }
            Wait-For { -not (Test-Path -LiteralPath $path) } "automatic sorting of new file $number" 60
        }
        Check $true "automatic sorting: seven new files were sorted one after another"
        Stop-App $app
        $archives = @(Get-ChildItem -LiteralPath $backups -Filter *.json)
        $covering = @($archives | Where-Object { @(([IO.File]::ReadAllText($_.FullName) | ConvertFrom-Json).references | Where-Object path -eq $first).Count })
        Write-Host "  Restore points: $($archives.Count); points that still know the original place of the first file: $($covering.Count)"
        if ($env:GITHUB_STEP_SUMMARY) { "History: $($archives.Count) restore points, $($covering.Count) know the first file's original place" | Add-Content $env:GITHUB_STEP_SUMMARY }
        Check (Test-Path -LiteralPath (Join-Path $storage "Dokumente\Erste Datei.pdf")) "the first file still exists in the storage folder"
        Check ($covering.Count -ge 1) "the state before the first sort can still be restored"
    }
    "Eject" {
        # A virtual disk stands in for a USB drive.
        $letter = "V"
        $image = Join-Path $work "drive.vhdx"
        $script = Join-Path $work "disk.txt"
        Set-Content -LiteralPath $script -Encoding ASCII -Value @("create vdisk file=`"$image`" maximum=100 type=expandable", "attach vdisk", "create partition primary", "format fs=ntfs quick label=Stick", "assign letter=$letter")
        $output = diskpart /s $script
        if (-not (Test-Path "${letter}:\")) { throw "No virtual drive: $output" }
        $folder = "${letter}:\Fotos"
        New-Item -ItemType Directory -Path $folder | Out-Null
        foreach ($number in 1..3) { New-Sample (Join-Path $folder "Bild $number.txt") }
        # Windows does not take back a virtual disk that was removed like this. Copies
        # of the same drive stand in for connecting it again.
        function Use-Disk([string]$Path, [string]$Command) {
            Set-Content -LiteralPath $script -Encoding ASCII -Value @("select vdisk file=`"$Path`"", "$Command vdisk")
            $output = diskpart /s $script
            if ($LASTEXITCODE) { Write-Host "  $Command failed: $output" }
        }
        function Get-Device { (Get-PnpDevice -Class DiskDrive -PresentOnly | Where-Object InstanceId -like "*VIRTUAL_DISK*" | Select-Object -Last 1).InstanceId }
        Use-Disk $image "detach"
        foreach ($number in 1..4) { Copy-Item -LiteralPath $image -Destination (Join-Path $work "drive$number.vhdx") }
        $script:copy = 0
        function Connect-Drive {
            $script:copy++
            Use-Disk (Join-Path $work "drive$($script:copy).vhdx") "attach"
            $timer = [Diagnostics.Stopwatch]::StartNew()
            while (-not (Test-Path $folder)) {
                if ($timer.Elapsed.TotalSeconds -gt 30) {
                    Get-Disk | Format-Table Number, FriendlyName, OperationalStatus, IsOffline | Out-String | Write-Host
                    Get-Volume | Format-Table DriveLetter, FileSystemLabel, Size | Out-String | Write-Host
                    throw "TIMEOUT: drive connected"
                }
                Start-Sleep -Seconds 2
                Get-Partition -ErrorAction SilentlyContinue | Where-Object { $_.Size -lt 100MB -and $_.Size -gt 50MB -and -not $_.DriveLetter } | Set-Partition -NewDriveLetter $letter -ErrorAction SilentlyContinue
            }
        }
        Connect-Drive
        Check ([bool](Get-Device)) "a virtual drive is connected"
        function Count-Rows($App) {
            $panel = Get-Named $App.Id "Stick"
            if ($panel -eq [IntPtr]::Zero) { return -1 }
            return [int][DPLife]::Send([DPLife]::GetDlgItem($panel, 100), 0x1004, [IntPtr]::Zero, [IntPtr]::Zero)
        }
        function Start-WithPanel([string]$Path) {
            Reset-Data
            Write-Settings @{ Language = "de"; CloseBehavior = "Exit"; Windows = @(@{ PanelTitle = "Stick"; FolderPath = $folder; DefaultFolderPath = $folder; Left = 50; Top = 60; Width = 400; Height = 300 }) }
            $started = Start-App $Path
            Wait-For { (Count-Rows $started) -ge 3 } "files of the drive"
            # The first scan for the search has started and finished by then.
            Start-Sleep -Seconds 10
            return $started
        }
        $app = Start-WithPanel (Join-Path $OriginalDirectory "DesktopPlus.exe")
        Write-Host "  Original while its panel shows the drive: $([DPLife]::RemoveDrive((Get-Device)))"
        Stop-App $app
        if (-not (Test-Path $folder)) { Connect-Drive }

        $app = Start-WithPanel $Executable
        $rows = Count-Rows $app
        foreach ($round in 1..3) {
            $veto = [DPLife]::RemoveDrive((Get-Device))
            Check ($veto -eq "") "round ${round}: Windows may remove the drive while a panel shows it $veto"
            Check (-not (Test-Path $folder)) "round ${round}: the drive is gone"
            Check ([DPLife]::Responds((Get-Named $app.Id "Stick"))) "round ${round}: the panel still responds"
            Wait-For { [DPLife]::Texts((Get-Named $app.Id "Stick")) -like "*ffnen nicht m*glich: $folder*" } "round ${round}: message about the missing drive"
            Check $true "round ${round}: the panel says in German that the folder cannot be opened"
            Connect-Drive
            Wait-For { (Count-Rows $app) -eq $rows } "round ${round}: files after connecting the drive again" 60
            New-Sample (Join-Path $folder "Neu $round.txt")
            Wait-For { (Count-Rows $app) -eq $rows + 1 } "round ${round}: a new file appears by itself" 60
            Check $true "round ${round}: the panel shows and watches the drive again"
        }
        Check ([DPLife]::LockVolume("\\.\${letter}:")) "Windows can lock the volume, as Explorer does before ejecting"
        New-Sample (Join-Path $folder "Nach der Sperre.txt")
        Wait-For { (Count-Rows $app) -eq $rows + 2 } "a new file after the lock" 60
        Check $true "the panel watches the drive again if it stays"
        Stop-App $app
        Use-Disk (Join-Path $work "drive$($script:copy).vhdx") "detach"
    }
    "Install" {
        Reset-Data
        $originalSetup = (Get-ChildItem -LiteralPath $OriginalDirectory -Filter "DesktopPlus-Setup-*.exe" | Select-Object -First 1).FullName
        $target = Join-Path $env:LOCALAPPDATA "Programs\DesktopPlus"
        $exe = Join-Path $target "DesktopPlus.exe"
        $silent = @("/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART")
        $folder = Join-Path $work "Panel"; New-Item -ItemType Directory -Path $folder | Out-Null; New-Sample (Join-Path $folder "Datei.txt")
        # "-Wait" would also wait for the program that setup starts.
        function Install([string]$Path) { $p = Start-Process -FilePath $Path -ArgumentList $silent -PassThru; [void]$p.Handle; if (-not $p.WaitForExit(180000)) { throw "Installer does not end" }; if ($p.ExitCode -ne 0) { throw "Installer returned $($p.ExitCode)" } }
        function Entries { @(Get-ItemProperty "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*" -ErrorAction SilentlyContinue | Where-Object DisplayName -like "DesktopPlus*") }
        Install $originalSetup
        Check (Test-Path -LiteralPath $exe) "original 2.3.0 installs"
        $originalHash = (Get-FileHash -LiteralPath $exe).Hash
        Write-Settings @{ Language = "de"; CloseBehavior = "Exit"; Appearance = @{ AccentColor = "#12AB34" }; Windows = @(@{ PanelTitle = "Mein Panel $ae"; FolderPath = $folder; DefaultFolderPath = $folder; Left = 50; Top = 60; Width = 400; Height = 300 }) }
        $app = Start-App $exe
        Wait-For { (Get-Named $app.Id "Mein Panel $ae") -ne [IntPtr]::Zero } "panel in the original"
        Stop-App $app
        Install $Installer
        Check ((Get-FileHash -LiteralPath $exe).Hash -ne $originalHash) "our setup replaces the original program"
        if ($ExpectedExecutable) { Check ((Get-FileHash -LiteralPath $exe).Hash -eq (Get-FileHash -LiteralPath $ExpectedExecutable).Hash) "setup and portable ZIP contain the same program" }
        # Setup over a running program: first the original, then this version, which hides when it is closed.
        Install $originalSetup
        $hidden = Read-Settings; $hidden.CloseBehavior = "Minimize"
        [IO.File]::WriteAllText($settingsFile, ($hidden | ConvertTo-Json -Depth 12), (New-Object Text.UTF8Encoding $false))
        function Find-Running { Get-Process -Name DesktopPlus -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $exe } | Select-Object -First 1 }
        foreach ($name in "the running original", "the running program") {
            $app = Find-Running
            if (-not $app) { $app = Start-App $exe }
            Wait-For { (Get-Named $app.Id "Mein Panel $ae") -ne [IntPtr]::Zero } "panel before setup over $name"
            Install $Installer
            Check $app.HasExited "setup closes $name"
            Wait-For { Find-Running } "start after setup over $name"
            Check ((Find-Running).Id -ne $app.Id) "$name was replaced and started again"
        }
        $app = Find-Running; [void]$app.Handle
        Wait-For { (Get-Named $app.Id "Mein Panel $ae") -ne [IntPtr]::Zero } "panel of the restarted program"
        $main = Get-Named $app.Id "DesktopPlus"
        [void][DPLife]::PostMessage($main, 0x10, [IntPtr]::Zero, [IntPtr]::Zero)
        Start-Sleep -Seconds 2
        Check (-not $app.HasExited) "closing the window still only hides the program"
        # Windows asks every window before the end of a session and then announces it.
        # The panel moves right before, so the new place has not been saved yet.
        $panel = Get-Named $app.Id "Mein Panel $ae"
        [void][DPLife]::SetWindowPos($panel, [IntPtr]::Zero, 345, 234, 0, 0, 0x15)
        [void][DPLife]::Send($panel, 0x232, [IntPtr]::Zero, [IntPtr]::Zero)
        Start-Sleep -Milliseconds 200
        foreach ($window in $main, $panel) { Check ([DPLife]::Send($window, 0x11, [IntPtr]::Zero, [IntPtr]::Zero) -ne [IntPtr]::Zero) "the program agrees to the end of the session" }
        [void][DPLife]::Send($main, 0x16, [IntPtr]1, [IntPtr]::Zero)
        $left = (Read-Settings).Windows[0].Left
        Check ($left -eq 345) "the new place is saved before Windows goes on ($left)"
        Check ($app.WaitForExit(15000)) "the program ends with the session"
        # The same with an open dialog.
        $app = Start-App $exe
        Wait-For { (Get-Named $app.Id "Mein Panel $ae") -ne [IntPtr]::Zero } "panel before the dialog"
        [void][DPLife]::PostMessage((Get-Named $app.Id "Mein Panel $ae"), 0x111, [IntPtr]218, [IntPtr]::Zero)
        Start-Sleep -Seconds 2
        [void][DPLife]::Send((Get-Named $app.Id "DesktopPlus"), 0x16, [IntPtr]1, [IntPtr]1)
        Check ($app.WaitForExit(15000)) "the program ends although a dialog is open"
        $entries = Entries
        Check ($entries.Count -eq 1 -and $entries[0].DisplayVersion -eq $ExpectedVersion) "exactly one entry under Apps, version $ExpectedVersion"
        $app = Start-App $exe
        Wait-For { (Get-Named $app.Id "Mein Panel $ae") -ne [IntPtr]::Zero } "panel after the change"
        Stop-App $app
        $saved = Read-Settings
        Check ($saved.Windows[0].PanelTitle -eq "Mein Panel $ae" -and $saved.Appearance.AccentColor -eq "#12AB34") "panels and colors survive the change to our version"
        $p = Start-Process -FilePath $exe -ArgumentList "--configure-startup", "enable" -PassThru -Wait
        $task = Get-ScheduledTask -TaskName "DesktopPlus Startup" -ErrorAction SilentlyContinue
        Check ($p.ExitCode -eq 0 -and $task -and $task.Actions[0].Execute.Trim('"') -eq $exe) "Start with Windows creates the task for the installed program"
        Install $originalSetup
        $app = Start-App $exe
        Wait-For { (Get-Named $app.Id "Mein Panel $ae") -ne [IntPtr]::Zero } "panel after going back"
        Stop-App $app
        Check ((Get-FileHash -LiteralPath $exe).Hash -eq $originalHash) "going back to the original works with the same settings"
        Install $Installer
        $uninstaller = (Get-ChildItem -LiteralPath $target -Filter "unins*.exe" | Select-Object -First 1).FullName
        $item = Join-Path $storage ".DesktopItems\Symbol.lnk"
        New-Item -ItemType Directory -Force -Path (Split-Path -Parent $item) | Out-Null; New-Sample $item
        $itemHash = (Get-FileHash -LiteralPath $item).Hash
        $p = Start-Process -FilePath $uninstaller -ArgumentList $silent -PassThru -Wait
        Wait-For { -not (Test-Path -LiteralPath $exe) } "removing the program"
        Start-Sleep -Seconds 2
        Check (-not (Test-Path -LiteralPath $target) -or @(Get-ChildItem -LiteralPath $target -Recurse -File).Count -eq 0) "uninstalling leaves no program files"
        Check (@(Entries).Count -eq 0) "uninstalling removes the entry under Apps"
        Check (-not (Get-ScheduledTask -TaskName "DesktopPlus Startup" -ErrorAction SilentlyContinue)) "uninstalling removes the startup task"
        Check (Test-Path -LiteralPath (Join-Path $folder "Datei.txt")) "uninstalling keeps the user's files"
        Check ((Get-FileHash -LiteralPath (Join-Path $desktop "Symbol.lnk")).Hash -eq $itemHash -and -not (Test-Path -LiteralPath $item)) "uninstalling returns icons from lists to the desktop"
        Check (Test-Path -LiteralPath $settingsFile) "uninstalling keeps the settings for a later installation"
    }
    "UpdateOriginal" {
        # Documents the upstream problem with the original, unmodified program.
        Reset-Data
        $exe = Join-Path $work "DesktopPlus.exe"; Copy-Item -LiteralPath $Executable -Destination $exe
        Write-Settings @{ Language = "en"; CloseBehavior = "Exit"; AutoCheckUpdates = $true; Windows = @() }
        $app = Start-App $exe
        $errorFile = Join-Path $updates "last-check-error.txt"
        Wait-For { (Test-Path -LiteralPath $errorFile) -or (Test-Path -LiteralPath (Join-Path $updates "pending.json")) } "automatic update check" 130
        $message = if (Test-Path -LiteralPath $errorFile) { [IO.File]::ReadAllText($errorFile) } else { "update was prepared" }
        Write-Host "  Original program reports: $message"
        if ($env:GITHUB_STEP_SUMMARY) { "Original 2.2.0 update check: $message" | Add-Content $env:GITHUB_STEP_SUMMARY }
        Stop-App $app
        Check ($message -like "*Invalid or ambiguous release asset URL*") "the original cannot update since the repository was renamed"
    }
    "Update" {
        # Every earlier release of this edition updates itself to the published one.
        $earlier = Get-ChildItem -Directory -LiteralPath $OlderDirectory | Where-Object { [version]$_.Name -lt [version]$ExpectedVersion }
        foreach ($release in $earlier) {
            Write-Host "From $($release.Name):"
            $work = Join-Path ([IO.Path]::GetTempPath()) ("dp-" + [Guid]::NewGuid().ToString("N"))
            New-Item -ItemType Directory -Path $work | Out-Null
            Reset-Data
            $exe = Join-Path $work "DesktopPlus.exe"; Copy-Item -LiteralPath (Join-Path $release.FullName "DesktopPlus.exe") -Destination $exe
            $oldHash = (Get-FileHash -LiteralPath $exe).Hash
            Write-Settings @{ Language = "de"; CloseBehavior = "Exit"; AutoCheckUpdates = $true; Windows = @(@{ PanelTitle = "Bleibt"; FolderPath = $work; DefaultFolderPath = $work; Left = 50; Top = 60; Width = 400; Height = 300 }) }
            $app = Start-App $exe
            $errorFile = Join-Path $updates "last-check-error.txt"
            Wait-For { (Test-Path -LiteralPath $errorFile) -or (Test-Path -LiteralPath (Join-Path $updates "pending.json")) } "automatic update check" 180
            if (Test-Path -LiteralPath $errorFile) { throw "Update check failed: $([IO.File]::ReadAllText($errorFile))" }
            $pending = [IO.File]::ReadAllText((Join-Path $updates "pending.json")) | ConvertFrom-Json
            Check ($pending.version -eq $ExpectedVersion) "version $ExpectedVersion was found, downloaded and verified"
            Check ((Get-FileHash -LiteralPath $exe).Hash -eq $oldHash) "the running program is not touched"
            Stop-App $app
            $starter = Start-Process -FilePath $exe -PassThru
            $result = Join-Path $updates "last-result.txt"
            Wait-For { Test-Path -LiteralPath $result } "installation at the next start" 60
            Check ([IO.File]::ReadAllText($result) -eq "Installed $ExpectedVersion") "the update was installed at the next start"
            Check ((Get-FileHash -LiteralPath $exe).Hash -eq (Get-FileHash -LiteralPath $ExpectedExecutable).Hash) "the program is now identical to the published file"
            Wait-For { @(Get-Process DesktopPlus -ErrorAction SilentlyContinue).Count -eq 1 } "restart" 30
            $app = Get-Process DesktopPlus; [void]$app.Handle
            Wait-For { (Get-Named $app.Id "Bleibt") -ne [IntPtr]::Zero } "panel after the update"
            Check $true "the new version runs and shows the same panels"
            Check (@(Get-ChildItem -LiteralPath $work -Filter "*.previous.exe").Count -eq 1) "the previous version is kept beside the program"
            Send-Command $app 204
            Check ($app.WaitForExit(15000)) "the updated program exits normally"
        }
        if (-not $earlier) { throw "No earlier release to update from" }
    }
    "Files" {
        # The commands of the panel menu with real files, the real clipboard and the real Recycle Bin.
        Reset-Data
        $folders = @{}
        foreach ($name in "Quelle", "Umzug", "Ziel", "Weg") { $folders[$name] = Join-Path $work $name; New-Item -ItemType Directory -Path $folders[$name] | Out-Null }
        $letter = Join-Path $folders.Quelle "Br${ae}f.txt"; $moving = Join-Path $folders.Umzug "Umzug.txt"
        $gone = Join-Path $folders.Weg "Weg $([Guid]::NewGuid().ToString('N')).txt"; $pinned = Join-Path $work "Angeheftet.txt"
        foreach ($path in $letter, $moving, $gone, $pinned) { New-Sample $path }
        function Hash([string]$Path) { (Get-FileHash -LiteralPath $Path).Hash }
        $letterHash = Hash $letter; $movingHash = Hash $moving; $goneHash = Hash $gone
        $left = 20
        $panels = foreach ($name in "Quelle", "Umzug", "Ziel", "Weg") { @{ PanelTitle = $name; FolderPath = $folders[$name]; DefaultFolderPath = $folders[$name]; Left = $left; Top = 40; Width = 300; Height = 260 }; $left += 320 }
        $panels += @{ PanelTitle = "Liste"; PanelType = "List"; PinnedItems = @($pinned); Left = 20; Top = 340; Width = 300; Height = 260 }
        Write-Settings @{ Language = "de"; CloseBehavior = "Exit"; Windows = @($panels) }
        $app = Start-App $Executable
        function List([string]$Title) { [DPLife]::GetDlgItem((Get-Named $app.Id $Title), 100) }
        function Rows([string]$Title) { [int][DPLife]::Send((List $Title), 0x1004, [IntPtr]::Zero, [IntPtr]::Zero) }
        function Panel-Command([string]$Title, [int]$Command) { [void][DPLife]::PostMessage((Get-Named $app.Id $Title), 0x111, [IntPtr]$Command, [IntPtr]::Zero) }
        function Select-First([string]$Title) {
            $list = List $Title
            foreach ($key in 0x28, 0x24, 0x20) {
                if ([int][DPLife]::Send($list, 0x1032, [IntPtr]::Zero, [IntPtr]::Zero) -eq 1) { break }
                foreach ($message in 0x100, 0x101) { [void][DPLife]::Send($list, $message, [IntPtr]$key, [IntPtr]::Zero) }
            }
            if ([int][DPLife]::Send($list, 0x1032, [IntPtr]::Zero, [IntPtr]::Zero) -ne 1) { throw "Nothing selected in $Title" }
        }
        # Types a name into the dialog that a command opens and confirms it.
        function Answer-Name([string]$Name, [string]$Suggested = "") {
            $script:form = [IntPtr]::Zero
            Wait-For {
                foreach ($entry in [DPLife]::Windows($app.Id).GetEnumerator()) {
                    if ($entry.Key -notlike "*|DesktopPlus" -and [DPLife]::IsWindowVisible($entry.Value) -and [DPLife]::GetDlgItem([DPLife]::GetDlgItem($entry.Value, 801), 1000) -ne [IntPtr]::Zero) { $script:form = $entry.Value }
                }
                $script:form -ne [IntPtr]::Zero
            } "dialog for the name"
            if ($Suggested) {
                $value = [DPLife]::Value([DPLife]::GetDlgItem([DPLife]::GetDlgItem($script:form, 801), 1000))
                Check ($value -eq $Suggested) "the suggested name is '$Suggested' (shown: '$value')"
            }
            [void][DPLife]::SetText([DPLife]::GetDlgItem([DPLife]::GetDlgItem($script:form, 801), 1000), 0xC, [IntPtr]::Zero, $Name)
            [void][DPLife]::PostMessage($script:form, 0x111, [IntPtr]1, [IntPtr]::Zero)
        }
        foreach ($name in "Quelle", "Umzug", "Weg", "Liste") { Wait-For { (Rows $name) -eq 1 } "file in $name" }

        Select-First "Quelle"; Panel-Command "Quelle" 207; Start-Sleep -Milliseconds 500; Panel-Command "Ziel" 209
        $copy = Join-Path $folders.Ziel (Split-Path -Leaf $letter)
        Wait-For { Test-Path -LiteralPath $copy } "copy"
        Wait-For { (Rows "Ziel") -eq 1 } "copy in the panel"
        Check ((Hash $copy) -eq $letterHash -and (Hash $letter) -eq $letterHash) "copy and paste: the copy is identical, the source stays"

        Select-First "Umzug"; Panel-Command "Umzug" 208; Start-Sleep -Milliseconds 500; Panel-Command "Ziel" 209
        $moved = Join-Path $folders.Ziel "Umzug.txt"
        Wait-For { (Test-Path -LiteralPath $moved) -and -not (Test-Path -LiteralPath $moving) } "move"
        Check ((Hash $moved) -eq $movingHash) "cut and paste: the file is moved unchanged"
        Wait-For { (Rows "Umzug") -eq 0 -and (Rows "Ziel") -eq 2 } "both panels after the move"
        Check $true "cut and paste: both panels show the change"

        Select-First "Quelle"; Panel-Command "Quelle" 211; Answer-Name "Neu ${ue}ber.txt"
        $renamed = Join-Path $folders.Quelle "Neu ${ue}ber.txt"
        Wait-For { Test-Path -LiteralPath $renamed } "new name"
        Check ((Hash $renamed) -eq $letterHash -and -not (Test-Path -LiteralPath $letter)) "rename: only the name changes"

        Panel-Command "Umzug" 225; Answer-Name "Neuer $japanese" "Neuer Ordner"
        Wait-For { Test-Path -LiteralPath (Join-Path $folders.Umzug "Neuer $japanese") -PathType Container } "new folder"
        Wait-For { (Rows "Umzug") -eq 1 } "new folder in the panel"
        Check $true "new folder: it is created and shown"

        Select-First "Weg"; Panel-Command "Weg" 210
        Wait-For { -not (Test-Path -LiteralPath $gone) } "delete"
        $bin = (New-Object -ComObject Shell.Application).Namespace(0xA)
        Wait-For { @($bin.Items() | Where-Object { (Test-Path -LiteralPath $_.Path -PathType Leaf) -and (Hash $_.Path) -eq $goneHash }).Count -eq 1 } "file in the Recycle Bin"
        Check $true "delete: the file is unchanged in the Recycle Bin"

        Select-First "Liste"; Panel-Command "Liste" 210
        Wait-For { (Rows "Liste") -eq 0 } "removing from the list"
        Check (Test-Path -LiteralPath $pinned) "pinned list: removing an entry keeps the file"

        # A panel named in English by an earlier version keeps its name.
        Send-Command $app 201; Answer-Name "Pinned files" "Angeheftete Dateien"
        Wait-For { (Get-Named $app.Id "Pinned files") -ne [IntPtr]::Zero } "new pinned list"
        Send-Command $app 235
        Wait-For { (Get-Named $app.Id "Papierkorb") -ne [IntPtr]::Zero } "Recycle Bin panel with a German name"
        Check $true "new panels have names in the language of the program"
        Stop-App $app
        $list = (Read-Settings).Windows | Where-Object PanelTitle -eq "Liste"
        $entries = if ($list.Tabs) { $list.Tabs[0].PinnedItems } else { $list.PinnedItems }
        Check (@($entries).Count -eq 0) "pinned list: the removal is saved"
        $app = Start-App $Executable
        Wait-For { (Get-Named $app.Id "Pinned files") -ne [IntPtr]::Zero } "existing panel after a restart"
        Stop-App $app
        Check (@((Read-Settings).Windows | Where-Object PanelTitle -eq "Pinned files").Count -eq 1) "existing names are never translated"
    }
    "Versions" {
        # Switches a newer build back to the published version, then installs a program that cannot start.
        Reset-Data
        $dots = [char]0x2026
        $exe = Join-Path $work "DesktopPlus.exe"; Copy-Item -LiteralPath $Executable -Destination $exe
        $newHash = (Get-FileHash -LiteralPath $exe).Hash
        Write-Settings @{ Language = "de"; CloseBehavior = "Exit"; AutoCheckUpdates = $true; FutureSetting = "root"; Windows = @(@{ PanelTitle = "Bleibt"; FutureSetting = "panel"; FolderPath = $work; DefaultFolderPath = $work; Left = 50; Top = 60; Width = 400; Height = 300 }) }
        $app = Start-App $exe
        $main = Get-Named $app.Id "DesktopPlus"
        Send-Command $app 203
        Wait-For { [DPLife]::Child($main, "Andere Version verwenden $dots") -ne [IntPtr]::Zero } "button for other versions"
        [void][DPLife]::PostMessage([DPLife]::Child($main, "Andere Version verwenden $dots"), 0xF5, [IntPtr]::Zero, [IntPtr]::Zero)
        $script:list = [IntPtr]::Zero
        Wait-For {
            foreach ($entry in [DPLife]::Windows($app.Id).GetEnumerator()) {
                if ($entry.Key -like "#32770|*") { throw "Message instead of the list: $([DPLife]::Texts($entry.Value))" }
                if ($entry.Key -like "*PanelSettings|Andere Version verwenden") { $script:list = $entry.Value }
            }
            $script:list -ne [IntPtr]::Zero
        } "list of versions" 60
        Start-Sleep -Milliseconds 500
        $combo = [DPLife]::GetDlgItem([DPLife]::GetDlgItem($script:list, 801), 1000)
        Check ([DPLife]::SetText($combo, 0x14D, [IntPtr](-1), $ExpectedVersion).ToInt64() -ge 0) "the published version $ExpectedVersion is in the list"
        Check ([DPLife]::SetText($combo, 0x14C, [IntPtr](-1), "2.3.0 ").ToInt64() -lt 0) "versions of the original are not in the list"
        [void][DPLife]::PostMessage([DPLife]::GetDlgItem($script:list, 1), 0xF5, [IntPtr]::Zero, [IntPtr]::Zero)
        function Get-Box([int]$Id) { ([DPLife]::Windows($Id).GetEnumerator() | Where-Object { $_.Key -like "#32770|*" } | Select-Object -First 1).Value }
        Wait-For { Get-Box $app.Id } "question before the change"
        # The window exists a moment before its text.
        Wait-For { [DPLife]::Texts((Get-Box $app.Id)) -like "*Automatische Updates werden dabei ausgeschaltet*" } "question that names the change to automatic updates"
        $box = Get-Box $app.Id
        Check $true "the question names the change to automatic updates"
        [void][DPLife]::PostMessage($box, 0x111, [IntPtr]6, [IntPtr]::Zero)
        $result = Join-Path $updates "last-result.txt"
        Wait-For { Test-Path -LiteralPath $result } "installation of the older version" 120
        Check ([IO.File]::ReadAllText($result) -eq "Installed $ExpectedVersion") "the older version was installed"
        Check ((Get-FileHash -LiteralPath $exe).Hash -eq (Get-FileHash -LiteralPath $ExpectedExecutable).Hash) "the program is identical to the published file"
        $app = Get-Process DesktopPlus; [void]$app.Handle
        Wait-For { (Get-Named $app.Id "Bleibt") -ne [IntPtr]::Zero } "panel in the older version"
        Stop-App $app
        $saved = Read-Settings
        Check ($saved.Windows[0].PanelTitle -eq "Bleibt") "panels survive the change"
        Check ($saved.FutureSetting -eq "root" -and $saved.Windows[0].FutureSetting -eq "panel") "the older version keeps settings it does not know"
        Check (-not $saved.AutoCheckUpdates) "automatic updates are off, the older version stays"
        $kept = @(Get-ChildItem -LiteralPath (Join-Path $updates "Versions") -Recurse -Filter "DesktopPlus.exe")
        Check ($kept.Count -eq 1 -and (Get-FileHash -LiteralPath $kept[0].FullName).Hash -eq $newHash) "the replaced version is saved on this computer"

        # A Windows tool that ends with an error stands in for a program that cannot start.
        Copy-Item -LiteralPath $Executable -Destination $exe -Force
        Remove-Item -LiteralPath $result
        $id = [Guid]::NewGuid().ToString()
        $folder = Join-Path $updates $id
        New-Item -ItemType Directory -Path $folder | Out-Null
        $broken = Join-Path $folder "DesktopPlus.exe"
        Copy-Item -LiteralPath (Join-Path $env:SystemRoot "System32\where.exe") -Destination $broken
        Copy-Item -LiteralPath $settingsFile -Destination (Join-Path $folder "settings-before-update.json")
        Write-Settings @{ Language = "de"; CloseBehavior = "Exit"; Windows = @() }
        $job = @{ parent = 999999996; original_sha256 = $newHash.ToLowerInvariant(); settings = $null; startup = $false
            pending = @{ version = "2.3.200"; directory = $id; sha256 = (Get-FileHash -LiteralPath $broken).Hash.ToLowerInvariant(); target = $exe; chosen = $false } }
        [IO.File]::WriteAllText((Join-Path $folder "job.json"), ($job | ConvertTo-Json), (New-Object Text.UTF8Encoding $false))
        $helper = Join-Path $folder "update-helper.exe"
        Copy-Item -LiteralPath $exe -Destination $helper
        $process = Start-Process -FilePath $helper -ArgumentList "--apply-update", "`"$(Join-Path $folder 'job.json')`"" -PassThru
        [void]$process.Handle
        Wait-For { Test-Path -LiteralPath $result } "return to the previous version" 60
        Check ([IO.File]::ReadAllText($result) -like "Update failed: The installed version ended with an error*") "a version that does not start is noticed"
        Check ((Get-FileHash -LiteralPath $exe).Hash -eq $newHash) "the previous version is back"
        Wait-For { $app = Get-Process DesktopPlus -ErrorAction SilentlyContinue; $app -and (Get-Box $app.Id) } "message about the failed update" 30
        $app = Get-Process DesktopPlus; [void]$app.Handle
        $box = Get-Box $app.Id
        Check ([DPLife]::Texts($box) -like "*2.3.200*nicht starten*") "the person is told"
        Check ($process.WaitForExit(5000) -and $process.ExitCode -eq 0) "only one message appears"
        [void][DPLife]::PostMessage($box, 0x10, [IntPtr]::Zero, [IntPtr]::Zero)
        Wait-For { (Get-Named $app.Id "Bleibt") -ne [IntPtr]::Zero } "panel after the return"
        Stop-App $app
        Check ((Read-Settings).Windows[0].PanelTitle -eq "Bleibt") "the settings from before the update are back"
        $app = Start-App $exe
        Start-Sleep -Seconds 1
        Check (-not (Get-Box $app.Id)) "the message appears only once"
        Stop-App $app
    }
    "Input" {
        # Real mouse movements and key presses: dragging files, the global shortcuts and the tray menu.
        Reset-Data
        Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
        $shell = New-Object -ComObject Shell.Application
        $shell.MinimizeAll(); Start-Sleep -Seconds 1
        $folders = @{}
        foreach ($name in "Quelle", "Ziel", "Umzug", "Fenster") { $folders[$name] = Join-Path $work $name; New-Item -ItemType Directory -Path $folders[$name] | Out-Null }
        $file = Join-Path $folders.Quelle "Datei.txt"; $outside = Join-Path $folders.Fenster "Von aussen.txt"
        New-Sample $file; New-Sample $outside
        $fileHash = (Get-FileHash -LiteralPath $file).Hash; $outsideHash = (Get-FileHash -LiteralPath $outside).Hash
        function Same([string]$Path, [string]$Hash) { (Test-Path -LiteralPath $Path) -and (Get-FileHash -LiteralPath $Path -ErrorAction SilentlyContinue).Hash -eq $Hash }
        $left = 20
        $panels = foreach ($name in "Quelle", "Ziel", "Umzug") { @{ PanelTitle = $name; FolderPath = $folders[$name]; DefaultFolderPath = $folders[$name]; Left = $left; Top = 40; Width = 300; Height = 300 }; $left += 320 }
        $panels += @{ PanelTitle = "Liste"; PanelType = "List"; PinnedItems = @(); Left = 20; Top = 380; Width = 300; Height = 300 }
        Write-Settings @{ Language = "de"; CloseBehavior = "Minimize"; Windows = @($panels) }
        $app = Start-App $Executable
        # Closing the main window leaves the program running beside the clock.
        $main = Get-Named $app.Id "DesktopPlus"
        [void][DPLife]::PostMessage($main, 0x10, [IntPtr]::Zero, [IntPtr]::Zero)
        Wait-For { -not [DPLife]::IsWindowVisible($main) } "closed main window"
        Check (-not $app.HasExited) "closing the main window keeps the program running"
        function List([string]$Title) { [DPLife]::GetDlgItem((Get-Named $app.Id $Title), 100) }
        function Rows([string]$Title) { [int][DPLife]::Send((List $Title), 0x1004, [IntPtr]::Zero, [IntPtr]::Zero) }
        function First-Row([string]$Title) {
            $list = List $Title; $rect = [DPLife]::Bounds($list); $top = $rect.Top
            $header = [DPLife]::Send($list, 0x101F, [IntPtr]::Zero, [IntPtr]::Zero)
            if ($header -ne [IntPtr]::Zero -and [DPLife]::IsWindowVisible($header)) { $top = [DPLife]::Bounds($header).Bottom }
            @(($rect.Left + 50), ($top + 12))
        }
        function Middle([string]$Title) { $rect = [DPLife]::Bounds((List $Title)); @([int](($rect.Left + $rect.Right) / 2), ($rect.Bottom - 40)) }
        function Assert-At($Point, [IntPtr]$Window) {
            $found = [DPLife]::At($Point[0], $Point[1])
            if ($found -ne $Window) { throw "Another window is at $($Point -join ','): $([DPLife]::Describe($found))" }
        }
        # Keys are pressed once the drag is running, as people do it.
        function Drag($From, $To, [byte[]]$Keys = @()) {
            [DPLife]::Move($From[0], $From[1]); Start-Sleep -Milliseconds 200
            [DPLife]::Button($true); Start-Sleep -Milliseconds 150
            foreach ($step in 1..20) {
                [DPLife]::Move([int]($From[0] + ($To[0] - $From[0]) * $step / 20), [int]($From[1] + ($To[1] - $From[1]) * $step / 20)); Start-Sleep -Milliseconds 30
                if ($step -eq 10) { foreach ($key in $Keys) { [DPLife]::Key($key, $true) } }
            }
            Start-Sleep -Milliseconds 300
            [DPLife]::Button($false); Start-Sleep -Milliseconds 300
            foreach ($key in $Keys) { [DPLife]::Key($key, $false) }
        }
        function Drag-Panels([string]$Source, [string]$Target, [byte[]]$Keys = @()) {
            Wait-For { (Rows $Source) -eq 1 } "file in $Source"
            $from = First-Row $Source; $to = Middle $Target
            Assert-At $from (Get-Named $app.Id $Source); Assert-At $to (Get-Named $app.Id $Target)
            Drag $from $to $Keys
        }
        Drag-Panels "Quelle" "Ziel"
        Wait-For { Same (Join-Path $folders.Ziel "Datei.txt") $fileHash } "copy by dragging"
        Check (Same $file $fileHash) "dragging to another panel copies, the source stays"
        Drag-Panels "Quelle" "Ziel" @(0x11, 0x10)
        Wait-For { Test-Path -LiteralPath (Join-Path $folders.Ziel "Datei.txt.lnk") } "shortcut by dragging"
        Check ((New-Object -ComObject WScript.Shell).CreateShortcut((Join-Path $folders.Ziel "Datei.txt.lnk")).TargetPath -like "*\Quelle\Datei.txt" -and (Same $file $fileHash)) "dragging with Ctrl+Shift creates a shortcut"
        Drag-Panels "Quelle" "Umzug" @(0x10)
        $moved = Join-Path $folders.Umzug "Datei.txt"
        Wait-For { (Same $moved $fileHash) -and -not (Test-Path -LiteralPath $file) } "move by dragging"
        Check $true "dragging with Shift moves"
        Drag-Panels "Umzug" "Liste"
        Wait-For { (Rows "Liste") -eq 1 } "pinning by dragging"
        Check (Same $moved $fileHash) "dragging to a list pins the file, it stays where it is"

        Start-Process explorer.exe -ArgumentList "`"$($folders.Fenster)`""
        $script:window = $null
        Wait-For { $script:window = @($shell.Windows() | Where-Object { $_.LocationName -eq "Fenster" })[0]; $null -ne $script:window } "Explorer window" 40
        $window = $script:window
        $window.Left = 1000; $window.Top = 40; $window.Width = 860; $window.Height = 620
        $explorer = [IntPtr][long]$window.HWND
        $root = [Windows.Automation.AutomationElement]::FromHandle($explorer)
        function Find-Element([string]$Type, [string]$Name) {
            $condition = New-Object Windows.Automation.PropertyCondition([Windows.Automation.AutomationElement]::ControlTypeProperty, [Windows.Automation.ControlType]::$Type)
            $root.FindAll([Windows.Automation.TreeScope]::Descendants, $condition) | Where-Object { $_.Current.Name -like $Name } | Select-Object -First 1
        }
        $script:item = $null
        Wait-For { $script:item = Find-Element "ListItem" "Von aussen*"; $null -ne $script:item } "file in Explorer" 40
        Start-Sleep -Seconds 1
        $box = (Find-Element "ListItem" "Von aussen*").Current.BoundingRectangle
        $from = @([int]($box.Left + [Math]::Min(60, $box.Width / 2)), [int]($box.Top + $box.Height / 2)); $to = Middle "Quelle"
        Assert-At $from $explorer; Assert-At $to (Get-Named $app.Id "Quelle")
        Drag $from $to
        Wait-For { Same (Join-Path $folders.Quelle "Von aussen.txt") $outsideHash } "file from Explorer"
        Check (Same $outside $outsideHash) "dragging from Explorer to a panel copies, the source stays"
        $view = [DPLife]::Bounds($explorer); $to = @([int]($view.Left + ($view.Right - $view.Left) * 0.6), ($view.Bottom - 120)); $from = First-Row "Umzug"
        Assert-At $from (Get-Named $app.Id "Umzug"); Assert-At $to $explorer
        Drag $from $to @(0x11)
        Wait-For { Same (Join-Path $folders.Fenster "Datei.txt") $fileHash } "file in Explorer"
        Check (Same $moved $fileHash) "dragging from a panel to Explorer with Ctrl copies"

        function Press([byte[]]$Keys) { foreach ($key in $Keys) { [DPLife]::Key($key, $true); Start-Sleep -Milliseconds 40 } }
        function Release([byte[]]$Keys) { foreach ($key in $Keys) { [DPLife]::Key($key, $false); Start-Sleep -Milliseconds 40 } }
        $names = "Quelle", "Ziel", "Umzug", "Liste"
        function Shown { @($names | Where-Object { [DPLife]::IsWindowVisible((Get-Named $app.Id $_)) }).Count }
        $window.Left = 20; $window.Top = 40
        $panel = Get-Named $app.Id "Ziel"; $point = Middle "Ziel"
        Wait-For { [DPLife]::At($point[0], $point[1]) -eq $explorer } "Explorer in front of the panels"
        Press 0x11, 0x12, 0x46
        try { Wait-For { [DPLife]::At($point[0], $point[1]) -eq $panel } "panels in front" 5; Start-Sleep -Milliseconds 800; Wait-For { [DPLife]::At($point[0], $point[1]) -eq $panel } "panels still in front" 5; Check $true "holding Ctrl+Alt+F brings the panels to the front" }
        finally { Release 0x46, 0x12, 0x11 }
        Wait-For { [DPLife]::At($point[0], $point[1]) -eq $explorer } "panels back behind the window" 5
        Check $true "releasing Ctrl+Alt+F puts them back behind other windows"
        function Tap { Press 0x11, 0x12, 0x46; Release 0x46, 0x12, 0x11 }
        function Wait-Front([bool]$Panels, [string]$What) { $expected = if ($Panels) { $panel } else { $explorer }; Wait-For { [DPLife]::At($point[0], $point[1]) -eq $expected } $What 5 }
        Tap; Wait-Front $true "panels in front after a short press"
        Start-Sleep -Seconds 2; Wait-Front $true "panels that stay in front"
        Check $true "a short press of Ctrl+Alt+F leaves the panels in front"
        Tap; Wait-Front $false "panels back after the second press"
        Check $true "the second press puts them back"
        Tap; Wait-Front $true "panels in front again"; Start-Sleep -Seconds 1
        $bounds = [DPLife]::Bounds($explorer); $free = @([int](($bounds.Left + $bounds.Right) / 2), ($bounds.Top + 8))
        for ($x = $bounds.Left + 60; $x -lt $bounds.Right - 200; $x += 20) { if ([DPLife]::At($x, $free[1]) -eq $explorer) { $free[0] = $x; break } }
        Assert-At $free $explorer
        [DPLife]::Move($free[0], $free[1]); Start-Sleep -Milliseconds 100
        [DPLife]::Button($true); Start-Sleep -Milliseconds 60; [DPLife]::Button($false)
        Wait-Front $false "panels back after a click into the other window"
        Check $true "a click into another window puts them back"
        $window.Quit()
        Press 0x11, 0x12, 0x48; Release 0x48, 0x12, 0x11
        Wait-For { (Shown) -eq 0 } "hidden panels" 5
        Press 0x11, 0x12, 0x48; Release 0x48, 0x12, 0x11
        Wait-For { (Shown) -eq 4 } "shown panels" 5
        Check $true "Ctrl+Alt+H hides all panels and shows them again"

        # Windows may keep new icons in the overflow, so the click itself is sent as the message the taskbar would send.
        Check ([DPLife]::HasTrayIcon($main)) "the icon beside the clock is registered"
        function Pick-Tray([double]$Position) {
            [DPLife]::Move(900, 500)
            [void][DPLife]::PostMessage($main, 0x8001, [IntPtr]::Zero, [IntPtr]0x205)
            Wait-For { [DPLife]::Menu($app.Id) -ne [IntPtr]::Zero } "tray menu" 5
            Start-Sleep -Milliseconds 400
            $rect = [DPLife]::Bounds([DPLife]::Menu($app.Id))
            [DPLife]::Move([int](($rect.Left + $rect.Right) / 2), [int]($rect.Top + ($rect.Bottom - $rect.Top) * $Position)); Start-Sleep -Milliseconds 200
            [DPLife]::Button($true); Start-Sleep -Milliseconds 60; [DPLife]::Button($false)
        }
        # Five commands: open, show and hide, to the front, arrange, exit.
        Pick-Tray 0.3
        Wait-For { (Shown) -eq 0 } "panels hidden through the tray menu" 5
        Pick-Tray 0.3
        Wait-For { (Shown) -eq 4 } "panels shown through the tray menu" 5
        Check $true "the tray menu hides and shows the panels"
        $notes = Start-Process notepad -PassThru
        Wait-For { $notes.Refresh(); $notes.MainWindowHandle -ne [IntPtr]::Zero } "another program" 20
        $explorer = $notes.MainWindowHandle
        [void][DPLife]::SetWindowPos($explorer, [IntPtr]::Zero, 20, 40, 900, 640, 0x40)
        Wait-Front $false "another program in front of the panels"
        Pick-Tray 0.5
        Wait-Front $true "panels in front through the tray menu"
        Start-Sleep -Seconds 1; Wait-Front $true "panels that stay in front"
        Check $true "the tray menu brings the panels to the front"
        Tap; Wait-Front $false "panels back after the press"
        Stop-Process $notes
        Pick-Tray 0.9
        Check ($app.WaitForExit(15000) -and $app.ExitCode -eq 0) "the tray menu ends the program"
    }
    "Help" {
        # F1 and the problem report open the real browser. Nothing is sent to GitHub.
        Reset-Data
        $project = "https://github.com/MadGapun/OpenDesktop"
        Write-Settings @{ Language = "de"; CloseBehavior = "Exit"; Windows = @() }
        $app = Start-App $Executable
        $main = Get-Named $app.Id "DesktopPlus"
        # The command line of a browser shows the address that it was asked to open.
        function Get-Opened([string]$Address) { @(Get-CimInstance Win32_Process -Filter "Name='msedge.exe' OR Name='chrome.exe' OR Name='firefox.exe'" | Where-Object { "$($_.CommandLine)".Contains($Address) }).Count -gt 0 }
        function Close-Browser { Get-Process msedge, chrome, firefox -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue; Start-Sleep -Seconds 1 }
        function Press-F1 {
            $rect = [DPLife]::Bounds($main)
            [DPLife]::Move(($rect.Left + 200), ($rect.Top + 12)); Start-Sleep -Milliseconds 100
            [DPLife]::Button($true); Start-Sleep -Milliseconds 60; [DPLife]::Button($false); Start-Sleep -Milliseconds 400
            [DPLife]::Key(0x70, $true); Start-Sleep -Milliseconds 60; [DPLife]::Key(0x70, $false)
        }
        foreach ($entry in @(203, "Allgemein"), @(229, "Aussehen")) {
            Send-Command $app $entry[0]; Start-Sleep -Milliseconds 700
            Press-F1
            $address = "$project/wiki/$($entry[1])"
            Wait-For { Get-Opened $address } "browser with $address" 30
            Check ((Invoke-WebRequest $address).StatusCode -eq 200) "F1 opens the guide page $($entry[1]) in the browser, and the page exists"
            Close-Browser
        }
        Send-Command $app 232
        $caption = "Fehler melden $([char]0x2026)"
        Wait-For { [DPLife]::Child($main, $caption) -ne [IntPtr]::Zero } "button for reports"
        function Get-Box { ([DPLife]::Windows($app.Id).GetEnumerator() | Where-Object { $_.Key -like "#32770|*" } | Select-Object -First 1).Value }
        function Open-Report([int]$Answer) {
            [void][DPLife]::PostMessage([DPLife]::Child($main, $caption), 0xF5, [IntPtr]::Zero, [IntPtr]::Zero)
            Wait-For { Get-Box } "question before the report"
            [void][DPLife]::PostMessage((Get-Box), 0x111, [IntPtr]$Answer, [IntPtr]::Zero)
            Wait-For { -not (Get-Box) } "closed question"
        }
        Open-Report 7; Start-Sleep -Seconds 3
        Check (-not (Get-Opened "/issues/new")) "answering no opens nothing"
        Open-Report 6
        $form = "$project/issues/new?template=bug_report.yml&app_version=DesktopPlus%20M%20$ExpectedVersion&windows_version=Windows%20"
        Wait-For { Get-Opened $form } "browser with the report form" 30
        Check $true "the report form opens with the versions of the program and of Windows"
        # GitHub shows the form only after signing in and must keep the values until then.
        $target = [Uri]::UnescapeDataString((Invoke-WebRequest $form).BaseResponse.RequestMessage.RequestUri.AbsoluteUri)
        Write-Host "  GitHub leads to: $target"
        Check ($target -like "*login?return_to=*template=bug_report.yml*app_version=DesktopPlus*$ExpectedVersion*windows_version=*") "GitHub asks to sign in and keeps the values"
        Close-Browser
        Stop-App $app
        # Every language except German gets the English guide.
        foreach ($language in "en", "lv") {
            Write-Settings @{ Language = $language; CloseBehavior = "Exit"; Windows = @() }
            $app = Start-App $Executable
            $main = Get-Named $app.Id "DesktopPlus"
            foreach ($entry in @(203, "General"), @(232, "Guide")) {
                Send-Command $app $entry[0]; Start-Sleep -Milliseconds 700
                Press-F1
                $address = "$project/wiki/$($entry[1])"
                Wait-For { Get-Opened $address } "browser with $address" 30
                Check $true "F1 opens the English page $($entry[1]) with the language $language"
                Close-Browser
            }
            Stop-App $app
        }
    }
    "Pictures" {
        # Background pictures as they really appear on the screen, chosen in the design studio and through settings.
        Reset-Data
        Add-Type -AssemblyName System.Drawing
        (New-Object -ComObject Shell.Application).MinimizeAll(); Start-Sleep -Seconds 1
        $folder = Join-Path $work "Dateien"; New-Item -ItemType Directory -Path $folder | Out-Null; New-Sample (Join-Path $folder "Datei.txt")
        # Red, green, blue and yellow in the corners.
        $source = Join-Path $work "Bild gro${ss}.png"
        $image = New-Object Drawing.Bitmap 1200, 800; $graphics = [Drawing.Graphics]::FromImage($image)
        $corners = @(@("Red", 0, 0), @("Lime", 600, 0), @("Blue", 0, 400), @("Yellow", 600, 400))
        foreach ($corner in $corners) { $graphics.FillRectangle([Drawing.Brushes]::($corner[0]), $corner[1], $corner[2], 600, 400) }
        $graphics.Dispose(); $image.Save($source, [Drawing.Imaging.ImageFormat]::Png); $image.Dispose()
        $damaged = Join-Path $work "Kaputt.jpg"; [IO.File]::WriteAllText($damaged, "no picture")
        function New-Panel([string]$Title, [int]$Left, [int]$Top, $Picture) {
            $panel = @{ PanelTitle = $Title; FolderPath = $folder; DefaultFolderPath = $folder; ViewMode = "icons"; Left = $Left; Top = $Top; Width = 420; Height = 340 }
            if ($Picture) { $panel.BackgroundPicture = $Picture }
            $panel
        }
        Write-Settings @{ Language = "de"; CloseBehavior = "Minimize"; Windows = @(
            (New-Panel "Auswahl" 40 40 $null),
            (New-Panel "Gestreckt" 500 40 @{ Path = $source; Mode = "stretch"; Dim = 0 }),
            (New-Panel "Gedimmt" 960 40 @{ Path = $source; Mode = "stretch"; Dim = 50 }),
            (New-Panel "Ausschnitt" 40 420 @{ Path = $source; Mode = "section"; Dim = 0; Zoom = 300; Left = 100; Top = 100 }),
            (New-Panel "Gekachelt" 500 420 @{ Path = $source; Mode = "tile"; Dim = 0; Zoom = 100 }),
            (New-Panel "Kaputt" 960 420 @{ Path = $damaged; Mode = "stretch"; Dim = 0 }),
            (New-Panel "Farbe" 1420 420 $null)) }
        $app = Start-App $Executable
        $main = Get-Named $app.Id "DesktopPlus"
        function Hide-Main { [void][DPLife]::PostMessage($main, 0x10, [IntPtr]::Zero, [IntPtr]::Zero); Wait-For { -not [DPLife]::IsWindowVisible($main) } "closed main window"; [DPLife]::Move(1900, 900); Start-Sleep -Seconds 2 }
        $foreignTitles = "System Properties", "Performance Options"
        function Save-Screen([string]$Name) {
            # Fresh runners sometimes show a message about the paging file, and closing it opens "Performance Options".
            foreach ($i in 1..5) {
                $foreign = @($foreignTitles | ForEach-Object { [DPLife]::FindWindow("#32770", $_) } | Where-Object { $_ -ne [IntPtr]::Zero })
                if (-not $foreign) { break }
                $foreign | ForEach-Object { [void][DPLife]::PostMessage($_, 0x10, [IntPtr]::Zero, [IntPtr]::Zero) }; Start-Sleep -Seconds 1
            }
            $shot = New-Object Drawing.Bitmap 1920, 1080; $canvas = [Drawing.Graphics]::FromImage($shot); $canvas.CopyFromScreen(0, 0, 0, 0, $shot.Size); $canvas.Dispose()
            if ($LogPictures) {
                $stream = New-Object IO.MemoryStream; $shot.Save($stream, [Drawing.Imaging.ImageFormat]::Jpeg); $text = [Convert]::ToBase64String($stream.ToArray())
                for ($i = 0; $i -lt $text.Length; $i += 6000) { Write-Host "SHEET $Name $($text.Substring($i, [Math]::Min(6000, $text.Length - $i)))" }
            }
            $script:shot = $shot
        }
        function Near($Color, [int]$Red, [int]$Green, [int]$Blue) { [Math]::Abs($Color.R - $Red) -le 14 -and [Math]::Abs($Color.G - $Green) -le 14 -and [Math]::Abs($Color.B - $Blue) -le 14 }
        # A free place in a corner of the files area.
        function Corner([string]$Title, [string]$Side) {
            $window = Get-Named $app.Id $Title; $rect = [DPLife]::Bounds([DPLife]::GetDlgItem($window, 100))
            $x = if ($Side -like "*left") { $rect.Left + 20 } else { $rect.Right - 40 }; $y = if ($Side -like "top*") { $rect.Top + 60 } else { $rect.Bottom - 30 }
            if (([DPLife]::Describe([DPLife]::At($x, $y)) -split "\|")[1] -in $foreignTitles) { Save-Screen "again" }
            if ([DPLife]::At($x, $y) -ne $window) { throw "Another window covers ${Title}: $([DPLife]::Describe([DPLife]::At($x, $y)))" }
            $script:shot.GetPixel($x, $y)
        }
        function Colors([string]$Title) { "top right $((Corner $Title 'top right').Name), bottom left $((Corner $Title 'bottom left').Name), bottom right $((Corner $Title 'bottom right').Name)" }
        function Stretched([string]$Title) { (Near (Corner $Title "top right") 0 255 0) -and (Near (Corner $Title "bottom left") 0 0 255) -and (Near (Corner $Title "bottom right") 255 255 0) }
        Hide-Main; Save-Screen "panels"
        foreach ($title in "Gestreckt", "Gedimmt", "Ausschnitt", "Gekachelt", "Kaputt", "Farbe") { Write-Host "  ${title}: $(Colors $title)" }
        Check (Stretched "Gestreckt") "stretched: every corner of the picture is in its corner of the panel"
        $color = Corner "Farbe" "bottom right"
        Check (Near (Corner "Gedimmt" "bottom right") ([int]((255 + $color.R) / 2)) ([int]((255 + $color.G) / 2)) ([int]($color.B / 2))) "toned down: half picture, half panel color"
        Check ((Near (Corner "Ausschnitt" "top right") 255 255 0) -and (Near (Corner "Ausschnitt" "bottom left") 255 255 0)) "section: only the chosen corner is visible"
        $rect = [DPLife]::Bounds([DPLife]::GetDlgItem((Get-Named $app.Id "Gekachelt"), 100)); $changes = 0; $last = ""
        for ($x = $rect.Left + 10; $x -lt $rect.Right - 30; $x += 4) { $name = $script:shot.GetPixel($x, $rect.Bottom - 25).Name; if ($name -ne $last) { $changes++ }; $last = $name }
        Check ($changes -ge 3) "tiled: the picture repeats ($changes stripes in a row)"
        # A panel with a picture is never see-through, so it shows exactly the default color #11151F.
        Check (Near (Corner "Kaputt" "bottom right") 0x11 0x15 0x1F) "a damaged picture leaves the panel color"

        # Another size, collapsing and expanding, other panels in front.
        $window = Get-Named $app.Id "Gestreckt"
        [void][DPLife]::SetWindowPos($window, [IntPtr]::Zero, 500, 40, 440, 200, 0x14); Start-Sleep -Seconds 2; Save-Screen "small"
        Check (Stretched "Gestreckt") "the picture follows a new size"
        foreach ($i in 1..2) { [void][DPLife]::PostMessage($window, 0x111, [IntPtr]219, [IntPtr]::Zero); Start-Sleep -Seconds 1 }
        [DPLife]::Move(1900, 900); Start-Sleep -Seconds 1; Save-Screen "expanded"
        Check (Stretched "Gestreckt") "the picture is back after collapsing and expanding"

        # The way a person does it: design studio, panel, colors, picture, save.
        Send-Command $app 205; Send-Command $app 229
        $script:design = [IntPtr]::Zero
        Wait-For { $script:design = [DPLife]::ChildOfClass($main, "DesktopPlus.Rust.DesignStudio"); $script:design -ne [IntPtr]::Zero } "design studio"
        $design = $script:design
        function Choose($Combo, [int]$Index) { [void][DPLife]::Send($Combo, 0x14E, [IntPtr]$Index, [IntPtr]::Zero); [void][DPLife]::PostMessage([DPLife]::GetParent($Combo), 0x111, [IntPtr](0x10000 + [DPLife]::GetDlgCtrlID($Combo)), $Combo); Start-Sleep -Milliseconds 700 }
        Choose ([DPLife]::GetDlgItem($design, 810)) 1
        [void][DPLife]::PostMessage($design, 0x111, [IntPtr]702, [IntPtr]::Zero); Start-Sleep -Milliseconds 700
        $body = [DPLife]::GetDlgItem($design, 801)
        $mode = [DPLife]::GetDlgCtrlID([DPLife]::Child($body, "Hintergrund")) - 2000
        Check ($mode -ge 0) "the design studio offers a background for the panel"
        Choose ([DPLife]::GetDlgItem($body, 1000 + $mode)) 2
        [void][DPLife]::PostMessage([DPLife]::GetDlgItem($body, 3001 + $mode), 0xF5, [IntPtr]::Zero, [IntPtr]::Zero)
        function Get-Dialog { ([DPLife]::Windows($app.Id).GetEnumerator() | Where-Object { $_.Key -like "#32770|*" -and [DPLife]::IsWindowVisible($_.Value) } | Select-Object -First 1).Value }
        Wait-For { Get-Dialog } "window for choosing a picture"
        Start-Sleep -Seconds 2
        $dialog = Get-Dialog
        [void][DPLife]::SetText([DPLife]::GetDlgItem($dialog, 1148), 0xC, [IntPtr]::Zero, $source)
        [void][DPLife]::PostMessage([DPLife]::GetDlgItem($dialog, 1), 0xF5, [IntPtr]::Zero, [IntPtr]::Zero)
        Wait-For { [DPLife]::Value([DPLife]::GetDlgItem($body, 1001 + $mode)) -eq $source } "chosen picture in the field"
        [void][DPLife]::SetText([DPLife]::GetDlgItem($body, 1002 + $mode), 0xC, [IntPtr]::Zero, "0")
        Start-Sleep -Seconds 2; Save-Screen "studio"
        [void][DPLife]::PostMessage([DPLife]::GetDlgItem($design, 1), 0xF5, [IntPtr]::Zero, [IntPtr]::Zero)
        $pictures = Join-Path $data "Pictures"
        Wait-For { (Test-Path -LiteralPath $pictures) -and @(Get-ChildItem -LiteralPath $pictures -File).Count -eq 1 } "copy of the picture"
        Hide-Main; Save-Screen "chosen"
        Write-Host "  Auswahl: $(Colors 'Auswahl')"
        Check (Stretched "Auswahl") "a picture chosen in the design studio appears in the panel"
        Stop-App $app
        $copy = @(Get-ChildItem -LiteralPath $pictures -File)[0]
        Check ((Get-FileHash -LiteralPath $copy.FullName).Hash -eq (Get-FileHash -LiteralPath $source).Hash) "the program keeps an identical copy"
        Check (((Read-Settings).Windows | Where-Object PanelTitle -eq "Auswahl").BackgroundPicture.Path -eq $copy.FullName) "the panel uses the copy"
        Remove-Item -LiteralPath $source
        $app = Start-App $Executable; $main = Get-Named $app.Id "DesktopPlus"
        Hide-Main; Save-Screen "restarted"
        Check (Stretched "Auswahl") "the picture is still there after a restart without the original"
        Check ((Corner "Farbe" "bottom right").Name -eq $color.Name) "other panels keep their color"
        Stop-App $app
    }
    "Appearance" {
        Add-Type -AssemblyName System.Drawing
        # Real clicks on the lists of the design studio. The other suites set lists by message and cannot see
        # whether a list stays open or whether the program survives the click.
        Reset-Data
        (New-Object -ComObject Shell.Application).MinimizeAll(); Start-Sleep -Seconds 1
        $folder = Join-Path $work "Dateien"; New-Item -ItemType Directory -Path $folder | Out-Null; New-Sample (Join-Path $folder "Datei.txt")
        $left = 1200
        $panels = foreach ($name in "Eins", "Zwei") { @{ PanelTitle = $name; FolderPath = $folder; DefaultFolderPath = $folder; Left = $left; Top = 700; Width = 300; Height = 250 }; $left += 320 }
        Write-Settings @{ Language = "de"; CloseBehavior = "Minimize"; Windows = @($panels); Presets = @(@{ Name = "Wald"; Settings = @{ BackgroundColor = "#183029" } }, @{ Name = "Meer"; Settings = @{ BackgroundColor = "#102A3A" } }) }
        $app = Start-App $Executable
        $main = Get-Named $app.Id "DesktopPlus"
        Send-Command $app 205; Send-Command $app 229
        $script:design = [IntPtr]::Zero
        Wait-For { $script:design = [DPLife]::ChildOfClass($main, "DesktopPlus.Rust.DesignStudio"); $script:design -ne [IntPtr]::Zero } "design studio"
        $design = $script:design
        [void][DPLife]::SetWindowPos($main, [IntPtr](-1), 40, 20, 1100, 1000, 0x40); Start-Sleep -Seconds 1
        function Alive { if ($app.HasExited) { throw "DesktopPlus ended with code 0x$($app.ExitCode.ToString('X8'))" } }
        function Body { [DPLife]::GetDlgItem($design, 801) }
        function Show-Page([int]$Page) { [void][DPLife]::PostMessage($design, 0x111, [IntPtr](700 + $Page), [IntPtr]::Zero); Start-Sleep -Milliseconds 500 }
        function Click([int]$X, [int]$Y) { [DPLife]::Move($X, $Y); Start-Sleep -Milliseconds 40; [DPLife]::Button($true); Start-Sleep -Milliseconds 40; [DPLife]::Button($false) }
        function Is-Open($Combo) { [DPLife]::Send($Combo, 0x157, [IntPtr]::Zero, [IntPtr]::Zero) -ne [IntPtr]::Zero }
        function Click-List($Combo) {
            $rect = [DPLife]::Bounds($Combo); $x = [int](($rect.Left + $rect.Right) / 2); $y = [int](($rect.Top + $rect.Bottom) / 2)
            if ([DPLife]::At($x, $y) -ne $main) { throw "Another window covers the list: $([DPLife]::Describe([DPLife]::At($x, $y)))" }
            Click $x $y; Start-Sleep -Milliseconds 250; Alive
        }
        $script:again = 0
        function Click-Entry($Combo, [int]$Index) {
            Click-List $Combo
            if (-not (Is-Open $Combo)) { $script:again++; Click-List $Combo }
            if (-not (Is-Open $Combo)) { throw "The list did not open" }
            $list = [DPLife]::ListOf($Combo); $rect = [DPLife]::Bounds($list)
            $height = [int][DPLife]::Send($list, 0x1A1, [IntPtr]::Zero, [IntPtr]::Zero)
            $row = $Index - [int][DPLife]::Send($list, 0x18E, [IntPtr]::Zero, [IntPtr]::Zero)
            Click ([int](($rect.Left + $rect.Right) / 2)) ($rect.Top + 1 + $height * $row + [int]($height / 2))
            # Replacing the fields takes up to half a second here. The answer comes when they are in place.
            Start-Sleep -Milliseconds 150; [void][DPLife]::Responds($design); Alive
        }

        # Every list in view stays open at its first click. Each one takes the focus from the one before.
        Show-Page 2; Click-List ([DPLife]::GetDlgItem($design, 810)); [DPLife]::Key(0x1B, $true); [DPLife]::Key(0x1B, $false); Start-Sleep -Milliseconds 200
        $closed = @(); $clicked = 0
        foreach ($page in 0..4) {
            Show-Page $page; $area = [DPLife]::Bounds((Body))
            foreach ($id in @(811) + 1000..1040) {
                $combo = [DPLife]::GetDlgItem((Body), $id)
                if ($combo -eq [IntPtr]::Zero -or -not [DPLife]::IsWindowVisible($combo) -or [DPLife]::Describe($combo) -notlike "ComboBox|*") { continue }
                $rect = [DPLife]::Bounds($combo); if ($rect.Top -lt $area.Top -or $rect.Bottom -gt $area.Bottom) { continue }
                Click-List $combo; $clicked++
                if (Is-Open $combo) { [DPLife]::Key(0x1B, $true); [DPLife]::Key(0x1B, $false); Start-Sleep -Milliseconds 150 } else { $closed += "page $page, list $id" }
            }
        }
        Write-Host "  First clicks: $clicked, closed at once: $($closed.Count) $($closed -join '; ')"

        # The background color of the palettes Midnight and Daylight.
        function Has-Color([string]$Color) { foreach ($id in 1000..1040) { $field = [DPLife]::GetDlgItem((Body), $id); if ($field -ne [IntPtr]::Zero -and [DPLife]::Value($field) -eq $Color) { return $true } }; return $false }
        Show-Page 2
        foreach ($round in 1..50) {
            $index = 1 + $round % 2; $color = @("#11151F", "#F3F5F9")[$index - 1]
            Click-Entry ([DPLife]::GetDlgItem((Body), 811)) $index
            Wait-For { Alive; Has-Color $color } "colors of palette $index in round $round" 5
        }
        Check $true "choosing a palette with the mouse works 50 times in a row"
        foreach ($round in 1..20) {
            $index = @(1, 2, 0)[$round % 3]
            Click-Entry ([DPLife]::GetDlgItem($design, 810)) $index
            Wait-For { Alive; [int][DPLife]::Send([DPLife]::GetDlgItem($design, 810), 0x147, [IntPtr]::Zero, [IntPtr]::Zero) -eq $index } "panel $index in round $round" 5
        }
        Check $true "changing the panel with the mouse works 20 times in a row"
        Click-Entry ([DPLife]::GetDlgItem($design, 810)) 1; Start-Sleep -Milliseconds 300
        foreach ($round in 1..20) {
            $preset = [DPLife]::GetDlgCtrlID([DPLife]::Child((Body), "Design-Vorlage")) - 1000
            $index = 1 + $round % 2
            Click-Entry ([DPLife]::GetDlgItem((Body), $preset)) $index
            Wait-For { Alive; [int][DPLife]::Send([DPLife]::GetDlgItem((Body), $preset), 0x147, [IntPtr]::Zero, [IntPtr]::Zero) -eq $index } "preset $index in round $round" 5
        }
        Check $true "choosing a preset with the mouse works 20 times in a row"
        Write-Host "  Lists that needed a second click: $script:again"

        # Checked here, so that the log also shows whether the program survives choosing an entry.
        Check ($clicked -ge 8 -and -not $closed.Count) "every list in view stays open at the first click"

        # What was chosen arrives in the settings.
        Click-Entry ([DPLife]::GetDlgItem($design, 810)) 0; Start-Sleep -Milliseconds 300
        Click-Entry ([DPLife]::GetDlgItem((Body), 811)) 2; Start-Sleep -Milliseconds 300
        [void][DPLife]::PostMessage([DPLife]::GetDlgItem($design, 1), 0xF5, [IntPtr]::Zero, [IntPtr]::Zero)
        Wait-For { [IO.File]::ReadAllText($settingsFile) -like "*#F3F5F9*" } "saved colors"
        Check $true "the chosen palette is saved"
        Stop-App $app

        # The height that fits the contents shows every row.
        foreach ($number in 1..11) { New-Sample (Join-Path $folder "Liste $number.txt") }
        $personal = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"
        function Set-Transparency([int]$Value) {
            if (-not (Test-Path $personal)) { New-Item -Path $personal -Force | Out-Null }
            New-ItemProperty -Path $personal -Name "EnableTransparency" -Value $Value -PropertyType DWord -Force | Out-Null
            $name = [Runtime.InteropServices.Marshal]::StringToHGlobalUni("ImmersiveColorSet")
            [void][DPLife]::Send((Get-Named $app.Id "DesktopPlus"), 0x1A, [IntPtr]::Zero, $name); Start-Sleep -Seconds 1
        }
        Write-Settings @{ Language = "de"; CloseBehavior = "Minimize"; Appearance = @{ GlassMode = "frosted"; GlassOpacity = 40; BackgroundColor = "#F3F5F9"; TextColor = "#101010" }
            Windows = @(@{ PanelTitle = "Eins"; FolderPath = $folder; DefaultFolderPath = $folder; ViewMode = "details"; Left = 1200; Top = 40; Width = 420; Height = 300 }) }
        $app = Start-App $Executable
        $panel = Get-Named $app.Id "Eins"; $list = [DPLife]::GetDlgItem($panel, 100)
        Wait-For { [int][DPLife]::Send($list, 0x1004, [IntPtr]::Zero, [IntPtr]::Zero) -ge 12 } "files in the panel"
        # The command changes the width first and the height once the width fits.
        foreach ($time in 1..3) { [void][DPLife]::PostMessage($panel, 0x111, [IntPtr]243, [IntPtr]::Zero); Start-Sleep -Milliseconds 700 }
        $rows = [int][DPLife]::Send($list, 0x1004, [IntPtr]::Zero, [IntPtr]::Zero); $fits = [int][DPLife]::Send($list, 0x1028, [IntPtr]::Zero, [IntPtr]::Zero)
        $problems = @()
        Write-Host "  Rows: $rows, room for $fits, panel at $([DPLife]::Place($panel))"
        if ($fits -lt $rows -or $fits -gt $rows + 1) { $problems += "the fitted height has room for $fits of $rows rows" }

        # Without transparency effects Windows has no glass to show. The panel then keeps its color.
        Set-Transparency 0
        [void][DPLife]::SetWindowPos($panel, [IntPtr](-1), 1200, 40, 420, 800, 0x50); Start-Sleep -Seconds 1
        $bounds = [DPLife]::Bounds($panel)
        $bitmap = New-Object Drawing.Bitmap 1, 1; $graphics = [Drawing.Graphics]::FromImage($bitmap)
        $graphics.CopyFromScreen($bounds.Right - 60, $bounds.Bottom - 80, 0, 0, $bitmap.Size); $graphics.Dispose()
        $point = $bitmap.GetPixel(0, 0); Write-Host "  Panel without transparency effects: $($point.R), $($point.G), $($point.B)"
        if ([Math]::Abs($point.R - 0xF3) + [Math]::Abs($point.G - 0xF5) + [Math]::Abs($point.B - 0xF9) -gt 12) { $problems += "without transparency effects the panel loses its color" }
        Send-Command $app 205; Send-Command $app 229
        Wait-For { $script:design = [DPLife]::ChildOfClass((Get-Named $app.Id "DesktopPlus"), "DesktopPlus.Rust.DesignStudio"); $script:design -ne [IntPtr]::Zero } "design studio"
        $design = $script:design; Show-Page 1
        if ([DPLife]::Texts($design) -notlike "*Transparenzeffekte von Windows sind aus*") { $problems += "the page Glass does not mention the transparency effects" }
        Set-Transparency 1; Show-Page 0; Show-Page 1
        if ([DPLife]::Texts($design) -like "*Transparenzeffekte von Windows sind aus*") { $problems += "the page Glass still warns after the transparency effects are on" }
        Check (-not $problems.Count) "fitted height and glass without transparency effects $($problems -join '; ')"
        Stop-App $app
    }
    "Robust" {
        Reset-Data
        $folder = Join-Path $work "Panel"; New-Item -ItemType Directory -Path $folder | Out-Null; New-Sample (Join-Path $folder "Datei.txt")
        $panel = @{ PanelTitle = "Panel"; FolderPath = $folder; DefaultFolderPath = $folder; Left = 50; Top = 60; Width = 400; Height = 300 }
        # First start without any settings.
        $app = Start-App $Executable; Start-Sleep -Seconds 1; Stop-App $app
        Check (Test-Path -LiteralPath $settingsFile) "first start without settings works"
        # Missing folders and files, for example an unplugged drive.
        Write-Settings @{ Language = "de"; CloseBehavior = "Exit"; Windows = @($panel, @{ PanelTitle = "Fehlt"; FolderPath = "Q:\gibt es nicht"; DefaultFolderPath = "Q:\gibt es nicht"; Left = 500; Top = 60; Width = 400; Height = 300 }, @{ PanelTitle = "Liste"; PanelType = "List"; PinnedItems = @("C:\fehlt\weg.txt", (Join-Path $folder "Datei.txt")); Left = 50; Top = 400; Width = 400; Height = 200 }) }
        $app = Start-App $Executable
        Wait-For { (Get-Named $app.Id "Fehlt") -ne [IntPtr]::Zero -and (Get-Named $app.Id "Liste") -ne [IntPtr]::Zero } "panels with missing sources"
        Start-Sleep -Seconds 3
        Check ([DPLife]::Responds((Get-Named $app.Id "DesktopPlus"))) "missing folders and files do not stop the program"
        # The panel folder disappears while it is shown.
        Remove-Item -LiteralPath $folder -Recurse -Force; Start-Sleep -Seconds 3
        Check ([DPLife]::Responds((Get-Named $app.Id "Panel"))) "deleting a shown folder does not stop the program"
        New-Item -ItemType Directory -Path $folder | Out-Null; New-Sample (Join-Path $folder "Datei.txt")
        # A second start must not open a second copy.
        $second = Start-Process -FilePath $Executable -PassThru; [void]$second.Handle
        Check ($second.WaitForExit(10000) -and -not $app.HasExited) "a second start only activates the running program"
        Stop-App $app
        Check (@((Read-Settings).Windows).Count -eq 3) "panels with missing sources are kept in the settings"
        # Hard termination at any time must never damage the settings.
        Write-Settings @{ Language = "de"; CloseBehavior = "Exit"; Windows = @($panel) }
        foreach ($round in 1..15) {
            $app = Start-App $Executable
            Wait-For { (Get-Named $app.Id "Panel") -ne [IntPtr]::Zero } "panel in round $round"
            $window = Get-Named $app.Id "Panel"
            foreach ($step in 1..6) { [void][DPLife]::SetWindowPos($window, [IntPtr]::Zero, (60 + 7 * $step), (70 + $round), 0, 0, 0x15); [void][DPLife]::PostMessage((Get-Named $app.Id "DesktopPlus"), 0x113, [IntPtr]1, [IntPtr]::Zero); Start-Sleep -Milliseconds (4 * $round) }
            Stop-Process -Id $app.Id -Force; $app.WaitForExit()
            $saved = Read-Settings
            if (@($saved.Windows).Count -ne 1 -or $saved.Windows[0].PanelTitle -ne "Panel") { throw "Settings damaged in round $round" }
        }
        Check $true "15 hard terminations while saving: settings are always valid"
        # A backup tool or virus scanner that holds the file must not stop the windows.
        $app = Start-App $Executable
        Wait-For { (Get-Named $app.Id "Panel") -ne [IntPtr]::Zero } "panel"; Start-Sleep -Seconds 1
        $window = Get-Named $app.Id "Panel"; $slowest = 0
        foreach ($round in 1..5) {
            $lock = [IO.File]::Open($settingsFile, "Open", "Read", "None")
            [void][DPLife]::SetWindowPos($window, [IntPtr]::Zero, (100 + 20 * $round), 200, 0, 0, 0x15); [void][DPLife]::PostMessage((Get-Named $app.Id "DesktopPlus"), 0x113, [IntPtr]1, [IntPtr]::Zero)
            $held = [Diagnostics.Stopwatch]::StartNew(); Start-Sleep -Milliseconds 50
            while ($held.ElapsedMilliseconds -lt 600) { $answer = [Diagnostics.Stopwatch]::StartNew(); [void][DPLife]::Responds($window); $slowest = [Math]::Max($slowest, $answer.ElapsedMilliseconds); Start-Sleep -Milliseconds 10 }
            $lock.Dispose(); Start-Sleep -Milliseconds 700
        }
        Write-Host "  Slowest answer while another program holds the settings: $slowest ms"
        Check ($slowest -lt 250) "the windows answer while another program holds the settings"
        Check ((Read-Settings).Windows[0].Left -eq 200) "the last change is saved once the file is free"
        Stop-App $app
        # Damaged settings are replaced by the last good ones, never silently.
        $damaged = '{"Language":"de","Windows":[{"PanelTitle":"Wich'
        [IO.File]::WriteAllText($settingsFile, $damaged)
        $process = Start-Process -FilePath $Executable -PassThru; [void]$process.Handle
        Wait-For { $process.HasExited -or @([DPLife]::Windows($process.Id).Keys | Where-Object { $_ -like "#32770|*" }).Count } "message about damaged settings"
        Check (-not $process.HasExited) "damaged settings: a message is shown"
        $box = ([DPLife]::Windows($process.Id).GetEnumerator() | Where-Object { $_.Key -like "#32770|*" } | Select-Object -First 1).Value
        Write-Host "  Message: $([DPLife]::Texts($box).Trim() -replace '\s+', ' ')"
        [void][DPLife]::PostMessage($box, 0x10, [IntPtr]::Zero, [IntPtr]::Zero)
        Wait-For { (Get-Named $process.Id "Panel") -ne [IntPtr]::Zero } "panel after damaged settings"
        Check (@((Read-Settings).Windows).Count -eq 1) "damaged settings: the last good state is loaded"
        $kept = @(Get-ChildItem -LiteralPath $native -Filter "settings.damaged-*.json")
        Check ($kept.Count -eq 1 -and [IO.File]::ReadAllText($kept[0].FullName) -eq $damaged) "damaged settings: the damaged file is kept"
        Stop-App $process
    }
    "Storage" {
        # Another storage location, then an earlier version and back again. No file may
        # get lost or move by itself, and backups must work in both versions.
        $cloud = Join-Path $work "Cloud\DesktopPlus"
        $standard = $storage
        function Sort-With([string]$Program, [string[]]$Paths) {
            foreach ($path in $Paths) { New-Sample $path }
            $contents = Get-Contents @($desktop, $standard, $cloud)
            $app = Start-App $Program
            Send-Command $app 233
            Wait-For { -not @($Paths | Where-Object { Test-Path -LiteralPath $_ }).Count } "sorting" 40
            Start-Sleep -Seconds 2
            Stop-App $app
            $now = Get-Contents @($desktop, $standard, $cloud)
            foreach ($hash in $contents.Keys) {
                if (-not $now.ContainsKey($hash)) { throw "Lost: $($contents[$hash])" }
                foreach ($path in $contents[$hash]) { if ($Paths -notcontains $path -and $now[$hash] -notcontains $path) { throw "Moved by itself: $path" } }
            }
            return $now
        }
        function Files([string]$Name) { "$Name Text.pdf", "$Name Bild.jpg" | ForEach-Object { Join-Path $desktop $_ } }
        function Check-Place([string]$Root, [string]$Name) { (Test-Path -LiteralPath (Join-Path $Root "Dokumente\$Name Text.pdf")) -and @(Get-ChildItem -LiteralPath $Root -Recurse -File -Filter "$Name Bild.jpg").Count -eq 1 }
        foreach ($release in Get-ChildItem -Directory -LiteralPath $OlderDirectory) {
            $older = Join-Path $release.FullName "DesktopPlus.exe"
            Write-Host "With $($release.Name):"
            Reset-Data
            Remove-Item -LiteralPath $cloud -Recurse -Force -ErrorAction SilentlyContinue
            Get-ChildItem -LiteralPath $desktop -Force | Where-Object Name -ne "desktop.ini" | Remove-Item -Recurse -Force
            Write-Settings @{ Language = "de"; CloseBehavior = "Exit"; Windows = @() }
            [void](Sort-With $Executable (Files "Eins"))
            Check (Check-Place $standard "Eins") "files are first sorted into the standard folder"
            # The same setting that the button for the storage location saves.
            $settings = Read-Settings
            $settings | Add-Member -Force NoteProperty SortStorage @($cloud, $standard)
            $settings.Windows[0] | Add-Member -Force NoteProperty BackgroundPicture ([pscustomobject]@{ Path = "C:\Windows\Web\missing.jpg"; Mode = "tile"; Dim = 35 })
            [IO.File]::WriteAllText($settingsFile, ($settings | ConvertTo-Json -Depth 16), (New-Object Text.UTF8Encoding $false))
            [void](Sort-With $Executable (Files "Zwei"))
            Check ((Check-Place $cloud "Zwei") -and (Check-Place $standard "Eins")) "new files go to the chosen folder, earlier ones stay"
            # A film makes the earlier version add a panel of its own.
            $film = Join-Path $desktop "Drei Film.mp4"
            $now = Sort-With $older (@(Files "Drei") + $film)
            Check $true "the earlier version sorts, nothing is lost or moved by itself"
            Write-Host "  It sorts into: $(@($now.Values | ForEach-Object { $_ } | Where-Object { $_ -like '*Drei *' } | ForEach-Object { $_.Replace($work, '').Replace($env:LOCALAPPDATA, '') }) -join '; ')"
            Check ((Read-Settings).SortStorage[0] -eq $cloud) "the earlier version keeps the chosen folder in the settings"
            Check (@((Read-Settings).Windows | Where-Object { $_.BackgroundPicture.Mode -eq "tile" -and $_.BackgroundPicture.Dim -eq 35 }).Count -eq 1) "the earlier version keeps the background picture of a panel"
            $code = Restore-Newest $older
            Check ($code -eq 0 -and -not @(@(Files "Drei") + $film | Where-Object { -not (Test-Path -LiteralPath $_) }).Count) "a backup of the earlier version returns its files"
            Check ((Check-Place $cloud "Zwei") -and (Check-Place $standard "Eins")) "restoring there leaves the other files alone"
            [void](Sort-With $Executable (@(Files "Vier") + @(Files "Drei") + $film))
            Check ((Check-Place $cloud "Vier") -and (Check-Place $cloud "Drei") -and (Check-Place $cloud "Zwei") -and (Check-Place $standard "Eins")) "back in this version the chosen folder is used again"
            Check (@(Get-ChildItem -LiteralPath $cloud -Recurse -File -Filter "Drei Film.mp4").Count -eq 1) "also for the panel that the earlier version added"
            $archives = @(Get-ChildItem -LiteralPath $backups -Filter *.json)
            $first = @($archives | Where-Object { @(([IO.File]::ReadAllText($_.FullName) | ConvertFrom-Json).references | Where-Object path -eq (Files "Eins")[0]).Count })
            Check ($first.Count -ge 1) "the backup from before the first sort still exists"
            $archives | Where-Object FullName -ne $first[0].FullName | Remove-Item
            $before = Get-Contents @($desktop, $standard, $cloud)
            $code = Restore-Newest $Executable
            Check ($code -eq 0 -and -not @(Files "Eins" | Where-Object { -not (Test-Path -LiteralPath $_) }).Count) "the first backup returns the first files"
            $after = Get-Contents @($desktop, $standard, $cloud)
            Check (-not @($before.Keys | Where-Object { -not $after.ContainsKey($_) }).Count) "all $($before.Count) files still exist"
            Check ((Read-Settings).SortStorage -contains $cloud) "the restored settings still know the chosen folder"
        }
    }
    "Monitors" {
        # Another resolution is another arrangement, like a notebook without its dock.
        function Set-Screen([int]$Width, [int]$Height) { powershell -NoProfile -Command "Set-DisplayResolution -Width $Width -Height $Height -Force" | Out-Null; Start-Sleep -Seconds 5 }
        $folder = Join-Path $work "Panel"; New-Item -ItemType Directory -Path $folder | Out-Null; New-Sample (Join-Path $folder "Datei.txt")
        $far = "1450,650 400x300"
        function Start-Far([string]$Path) {
            Reset-Data
            Write-Settings @{ Language = "de"; CloseBehavior = "Exit"; Windows = @(@{ PanelTitle = "Fern"; FolderPath = $folder; DefaultFolderPath = $folder; Left = 1450; Top = 650; Width = 400; Height = 300; ExpandedHeight = 300 }) }
            $started = Start-App $Path
            Wait-For { (Get-Named $started.Id "Fern") -ne [IntPtr]::Zero } "panel"
            Start-Sleep -Seconds 2
            return $started
        }
        function Place($App) { [DPLife]::Place((Get-Named $App.Id "Fern")) }
        Set-Screen 1920 1080
        $app = Start-Far (Join-Path $OriginalDirectory "DesktopPlus.exe")
        Write-Host "  Original: $(Place $app)"; Set-Screen 1280 720; Write-Host "  Original, small screen: $(Place $app)"
        Stop-App $app
        $app = Start-App (Join-Path $OriginalDirectory "DesktopPlus.exe"); Start-Sleep -Seconds 2
        Set-Screen 1920 1080; Write-Host "  Original, restarted on the small screen, then back: $(Place $app)"
        Stop-App $app

        $app = Start-Far $Executable
        Check ((Place $app) -eq $far) "the panel is at the far corner"
        Set-Screen 1280 720
        $small = Place $app
        $left, $top = ($small -split " ")[0] -split "," | ForEach-Object { [int]$_ }
        Check ($left -ge 0 -and $left + 400 -le 1280 -and $top -ge 0 -and $top + 300 -le 720) "on a smaller screen the panel stays visible: $small"
        [void][DPLife]::SetWindowPos((Get-Named $app.Id "Fern"), [IntPtr]::Zero, 100, 120, 0, 0, 0x15)
        # The program notes the end of a move.
        [void][DPLife]::PostMessage((Get-Named $app.Id "Fern"), 0x232, [IntPtr]::Zero, [IntPtr]::Zero); Start-Sleep -Seconds 2
        Set-Screen 1920 1080
        Check ((Place $app) -eq $far) "back on the large screen it returns: $(Place $app)"
        Set-Screen 1280 720
        Check ((Place $app) -eq "100,120 400x300") "the small screen has its own place: $(Place $app)"
        Stop-App $app
        Set-Screen 1920 1080
        $app = Start-App $Executable; Start-Sleep -Seconds 2
        Check ((Place $app) -eq $far) "a start on the large screen uses its place: $(Place $app)"
        Stop-App $app
        $saved = Read-Settings
        Check ($saved.Windows[0].Left -eq 1450 -and @($saved.PanelPlaces).Count -eq 2) "both places are saved"
        # An earlier version ignores the additional places and keeps them.
        $app = Start-App (Join-Path $OriginalDirectory "DesktopPlus.exe"); Start-Sleep -Seconds 2
        Check ((Place $app) -eq $far) "the original still starts with these settings"
        Stop-App $app
        Check (@((Read-Settings).PanelPlaces).Count -eq 2) "the original keeps the additional places"
    }
    "Desktop" {
        # Real drags from the real desktop: what comes from there moves into the panel.
        Reset-Data
        Add-Type -AssemblyName System.Drawing
        $public = [Environment]::GetFolderPath("CommonDesktopDirectory")
        foreach ($place in $desktop, $public) { Get-ChildItem -LiteralPath $place -Force | Where-Object Name -ne "desktop.ini" | Remove-Item -Recurse -Force }
        $kept = Join-Path $storage ".DesktopItems"
        $shelf = Join-Path $work "Ablage"; New-Item -ItemType Directory -Path $shelf | Out-Null
        $shell = New-Object -ComObject WScript.Shell
        function New-Link([string]$Path) { $link = $shell.CreateShortcut($Path); $link.TargetPath = Join-Path $env:WINDIR "System32\notepad.exe"; $link.Description = [Guid]::NewGuid().ToString(); $link.Save(); (Get-FileHash -LiteralPath $Path).Hash }
        function Same([string]$Path, [string]$Hash) { (Test-Path -LiteralPath $Path) -and (Get-FileHash -LiteralPath $Path -ErrorAction SilentlyContinue).Hash -eq $Hash }
        $own = Join-Path $desktop "Eigenes.lnk"; $shared = Join-Path $public "Gemeinsam.lnk"; $stays = Join-Path $public "Bleibt.lnk"; $letter = Join-Path $desktop "Br${ae}f.txt"
        $ownHash = New-Link $own; $sharedHash = New-Link $shared; $staysHash = New-Link $stays
        New-Sample $letter; $letterHash = (Get-FileHash -LiteralPath $letter).Hash
        (New-Object -ComObject Shell.Application).MinimizeAll(); Start-Sleep -Seconds 1
        Write-Settings @{ Language = "de"; CloseBehavior = "Minimize"; Windows = @(
            @{ PanelTitle = "Programme"; PanelType = "List"; PinnedItems = @(); Left = 900; Top = 40; Width = 400; Height = 300 },
            @{ PanelTitle = "Ablage"; FolderPath = $shelf; DefaultFolderPath = $shelf; Left = 1340; Top = 40; Width = 400; Height = 300 }) }
        $app = Start-App $Executable
        function Hide-Main { $main = Get-Named $app.Id "DesktopPlus"; [void][DPLife]::PostMessage($main, 0x10, [IntPtr]::Zero, [IntPtr]::Zero); Wait-For { -not [DPLife]::IsWindowVisible($main) } "closed main window" }
        Hide-Main
        function List([string]$Title) { [DPLife]::GetDlgItem((Get-Named $app.Id $Title), 100) }
        function Rows([string]$Title) { [int][DPLife]::Send((List $Title), 0x1004, [IntPtr]::Zero, [IntPtr]::Zero) }
        function Panel-Command([string]$Title, [int]$Command) { [void][DPLife]::PostMessage((Get-Named $app.Id $Title), 0x111, [IntPtr]$Command, [IntPtr]::Zero) }
        function Middle([string]$Title) { $rect = [DPLife]::Bounds((List $Title)); @([int](($rect.Left + $rect.Right) / 2), ($rect.Bottom - 40)) }
        function First-Row([string]$Title) {
            $list = List $Title; $rect = [DPLife]::Bounds($list); $top = $rect.Top
            $header = [DPLife]::Send($list, 0x101F, [IntPtr]::Zero, [IntPtr]::Zero)
            if ($header -ne [IntPtr]::Zero -and [DPLife]::IsWindowVisible($header)) { $top = [DPLife]::Bounds($header).Bottom }
            @(($rect.Left + 50), ($top + 12))
        }
        function Select-First([string]$Title) {
            $list = List $Title
            foreach ($key in 0x28, 0x24, 0x20) {
                if ([int][DPLife]::Send($list, 0x1032, [IntPtr]::Zero, [IntPtr]::Zero) -eq 1) { break }
                foreach ($message in 0x100, 0x101) { [void][DPLife]::Send($list, $message, [IntPtr]$key, [IntPtr]::Zero) }
            }
            if ([int][DPLife]::Send($list, 0x1032, [IntPtr]::Zero, [IntPtr]::Zero) -ne 1) { throw "Nothing selected in $Title" }
        }
        function Get-Icon([string]$Name) { ([DPLife]::Icons().GetEnumerator() | Where-Object { $_.Key -like "$Name*" } | Select-Object -First 1).Value }
        function Drag($From, $To, [byte[]]$Keys = @()) {
            [DPLife]::Move($From[0], $From[1]); Start-Sleep -Milliseconds 200
            [DPLife]::Button($true); Start-Sleep -Milliseconds 150
            foreach ($step in 1..20) {
                [DPLife]::Move([int]($From[0] + ($To[0] - $From[0]) * $step / 20), [int]($From[1] + ($To[1] - $From[1]) * $step / 20)); Start-Sleep -Milliseconds 30
                if ($step -eq 10) { foreach ($key in $Keys) { [DPLife]::Key($key, $true) } }
            }
            Start-Sleep -Milliseconds 300
            [DPLife]::Button($false); Start-Sleep -Milliseconds 300
            foreach ($key in $Keys) { [DPLife]::Key($key, $false) }
        }
        # The runner sometimes shows a window of its own, such as System Properties.
        function Free-Desktop {
            $icons = @([DPLife]::Icons().Values)
            foreach ($y in 500, 600, 400, 300, 200) {
                foreach ($x in 600, 500, 700, 400, 800, 300) {
                    if ([DPLife]::Describe([DPLife]::At($x, $y)) -notmatch '^(Progman|WorkerW)\|') { continue }
                    if ($icons | Where-Object { $x -ge $_.Left -and $x -le $_.Right -and $y -ge $_.Top -and $y -le $_.Bottom }) { continue }
                    return @($x, $y)
                }
            }
            throw "No free place on the desktop"
        }
        function Drag-Icon([string]$Name, [string]$Panel, [byte[]]$Keys = @()) {
            try { Wait-For { Get-Icon $Name } "icon $Name on the desktop" 20 }
            catch { [DPLife]::Icons().GetEnumerator() | ForEach-Object { Write-Host "  Icon '$($_.Key)' at $($_.Value.Left),$($_.Value.Top)" }; throw }
            Start-Sleep -Seconds 1
            $box = Get-Icon $Name; $to = Middle $Panel
            $from = @([int](($box.Left + $box.Right) / 2), [int](($box.Top + $box.Bottom) / 2))
            if ([DPLife]::At($to[0], $to[1]) -ne (Get-Named $app.Id $Panel)) { throw "Panel $Panel is covered by $([DPLife]::Describe([DPLife]::At($to[0], $to[1])))" }
            Drag $from $to $Keys
        }
        function Answer([int]$Button, [string]$Text) {
            $script:box = $null
            Wait-For { $script:box = ([DPLife]::Windows($app.Id).GetEnumerator() | Where-Object { $_.Key -like "#32770|*" } | Select-Object -First 1).Value; $script:box } "question"
            $shown = [DPLife]::Texts($script:box)
            Check ($shown -like "*$Text*") "the question explains the desktop of all users: $($shown -replace '\s+', ' ')"
            [void][DPLife]::PostMessage($script:box, 0x111, [IntPtr]$Button, [IntPtr]::Zero)
        }

        # Windows: right-click on the desktop, View, Show desktop icons.
        function Get-Picture([IntPtr]$Window) {
            $rect = [DPLife]::Bounds($Window); $bitmap = New-Object Drawing.Bitmap ($rect.Right - $rect.Left - 40), 60
            $graphics = [Drawing.Graphics]::FromImage($bitmap); $graphics.CopyFromScreen($rect.Left + 20, $rect.Top + 10, 0, 0, $bitmap.Size); $graphics.Dispose()
            $bitmap
        }
        # The main window exists before the panels.
        foreach ($name in "Programme", "Ablage") { Wait-For { $panel = Get-Named $app.Id $name; $panel -ne [IntPtr]::Zero -and [DPLife]::IsWindowVisible($panel) } "panel $name" }
        Start-Sleep -Seconds 1
        $before = Get-Picture (Get-Named $app.Id "Programme")
        [void][DPLife]::Send([DPLife]::DesktopView(), 0x111, [IntPtr]0x7402, [IntPtr]::Zero)
        Wait-For { -not [DPLife]::IsWindowVisible([DPLife]::DesktopIcons()) } "hidden desktop icons"
        Start-Sleep -Seconds 2
        foreach ($name in "Programme", "Ablage") { $point = Middle $name; Check ([DPLife]::IsWindowVisible((Get-Named $app.Id $name)) -and [DPLife]::At($point[0], $point[1]) -eq (Get-Named $app.Id $name)) "panel $name stays visible while Windows hides the desktop icons" }
        $after = Get-Picture (Get-Named $app.Id "Programme"); $different = 0
        foreach ($x in 0..($before.Width - 1)) { foreach ($y in 0, 15, 30, 45) { if ([Math]::Abs($before.GetPixel($x, $y).G - $after.GetPixel($x, $y).G) -gt 40) { $different++ } } }
        Check ($different -lt $before.Width * 4 * 0.05) "the panel looks the same on the screen ($different different points)"
        [void][DPLife]::Send([DPLife]::DesktopView(), 0x111, [IntPtr]0x7402, [IntPtr]::Zero)
        Wait-For { [DPLife]::IsWindowVisible([DPLife]::DesktopIcons()) } "desktop icons are back"
        [void][DPLife]::Send([DPLife]::DesktopView(), 0x111, [IntPtr]0x7103, [IntPtr]::Zero)

        Drag-Icon "Eigenes" "Programme"
        Wait-For { (Rows "Programme") -eq 1 } "shortcut in the list"
        Wait-For { -not (Test-Path -LiteralPath $own) } "shortcut leaves the desktop"
        Check (Same (Join-Path $kept "Eigenes.lnk") $ownHash) "a shortcut dragged into a list disappears from the desktop and is kept unchanged"
        Wait-For { -not (Get-Icon "Eigenes") } "icon disappears"
        Check $true "its icon is gone from the desktop"
        Start-Sleep -Seconds 1
        Stop-App $app; $app = Start-App $Executable; Hide-Main
        Wait-For { (Rows "Programme") -eq 1 } "list after a restart"
        Check (-not (Test-Path -LiteralPath $own)) "it stays in the list after a restart"

        Select-First "Programme"; Panel-Command "Programme" 210
        Wait-For { Same $own $ownHash } "shortcut back on the desktop"
        Wait-For { (Rows "Programme") -eq 0 } "empty list"
        Check $true "removing it from the list puts it back on the desktop"

        Drag-Icon "Eigenes" "Programme" @(0x11)
        Wait-For { (Rows "Programme") -eq 1 } "reference in the list"
        Start-Sleep -Seconds 1
        Check (Same $own $ownHash) "dragging with Ctrl only adds a reference"
        Drag-Icon "Eigenes" "Programme"
        Wait-For { -not (Test-Path -LiteralPath $own) } "shortcut with an earlier reference"
        Start-Sleep -Seconds 1
        Check ((Rows "Programme") -eq 1) "an earlier reference follows, there is no second entry"

        # Back with the mouse, like any file.
        $from = First-Row "Programme"
        $to = Free-Desktop
        Drag $from $to
        try { Wait-For { Same $own $ownHash } "shortcut dragged back" }
        catch {
            Write-Host "  From $($from -join ','), rows $(Rows 'Programme'), list at $([DPLife]::Place((List 'Programme'))), selected $([DPLife]::Send((List 'Programme'), 0x1032, [IntPtr]::Zero, [IntPtr]::Zero))"
            Write-Host "  At the start $([DPLife]::Describe([DPLife]::At($from[0], $from[1]))), at the end $($to -join ',') $([DPLife]::Describe([DPLife]::At($to[0], $to[1])))"
            foreach ($entry in [DPLife]::Windows($app.Id).GetEnumerator()) { if ([DPLife]::IsWindowVisible($entry.Value)) { Write-Host "  Window $($entry.Key) at $([DPLife]::Place($entry.Value)): $([DPLife]::Texts($entry.Value) -replace '\s+', ' ')" } }
            Write-Host "  Files: $((Get-ChildItem -LiteralPath $desktop, $public, $kept, $shelf -Force).FullName -join '; ')"
            Write-Host "  Icons: $([DPLife]::Icons().Keys -join '; ')"
            Write-Host "  Entries: $(((Read-Settings).Windows | Where-Object PanelTitle -eq 'Programme').Tabs.PinnedItems -join '; ')"
            throw
        }
        Wait-For { (Rows "Programme") -eq 0 } "list after dragging back"
        Check (-not (Test-Path -LiteralPath (Join-Path $kept "Eigenes.lnk"))) "dragging it back to the desktop removes it from the list"
        Drag-Icon "Eigenes" "Programme"
        Wait-For { (Rows "Programme") -eq 1 -and -not (Test-Path -LiteralPath $own) } "shortcut in the list again"
        Select-First "Programme"; Panel-Command "Programme" 240
        Wait-For { (Same $own $ownHash) -and (Rows "Programme") -eq 0 } "command to put it back"
        Check $true "the menu puts it back on the desktop"

        Drag-Icon "Br${ae}f" "Ablage"
        Wait-For { -not (Test-Path -LiteralPath $letter) } "file leaves the desktop"
        Check (Same (Join-Path $shelf "Br${ae}f.txt") $letterHash) "a file dragged into a folder panel moves into that folder"

        Drag-Icon "Bleibt" "Programme"
        Answer 7 "alle Benutzer"
        Wait-For { (Rows "Programme") -eq 1 } "reference to the shared shortcut"
        Check (Same $stays $staysHash) "answering No keeps a shared shortcut on the desktop, the list refers to it"
        Drag-Icon "Gemeinsam" "Programme"
        Answer 6 "alle Benutzer"
        Wait-For { -not (Test-Path -LiteralPath $shared) } "shared shortcut leaves the desktop"
        Wait-For { (Rows "Programme") -eq 2 } "shared shortcut in the list"
        Check (Same (Join-Path $kept "Gemeinsam.lnk") $sharedHash) "answering Yes moves the shared shortcut"

        # An occupied name is never overwritten, and removing the panel returns everything.
        $newHash = New-Link (Join-Path $desktop "Gemeinsam.lnk")
        Panel-Command "Programme" 230
        Wait-For { Same (Join-Path $desktop "Gemeinsam (1).lnk") $sharedHash } "shortcut returned from the removed panel"
        Check (Same (Join-Path $desktop "Gemeinsam.lnk") $newHash) "removing the panel returns its items without overwriting anything"
        Check (Same $stays $staysHash) "an item that was only referred to is not touched"
        Stop-App $app

        # A crash between moving and saving must not hide anything.
        New-Item -ItemType Directory -Force -Path $kept | Out-Null
        $listedHash = New-Link (Join-Path $kept "Gelistet.lnk"); $lostHash = New-Link (Join-Path $kept "Verloren.lnk")
        Write-Settings @{ Language = "de"; CloseBehavior = "Exit"; Windows = @(@{ PanelTitle = "Programme"; PanelType = "List"; PinnedItems = @((Join-Path $kept "Gelistet.lnk")); Left = 900; Top = 40; Width = 400; Height = 300 }) }
        $app = Start-App $Executable
        Wait-For { Same (Join-Path $desktop "Verloren.lnk") $lostHash } "item without a list"
        Check (Same (Join-Path $kept "Gelistet.lnk") $listedHash) "an item that no list shows returns to the desktop at the start, listed ones stay"
        Stop-App $app
        foreach ($older in Get-ChildItem -LiteralPath $OlderDirectory -Directory) {
            $app = Start-App (Join-Path $older.FullName "DesktopPlus.exe")
            Wait-For { (Rows "Programme") -eq 1 } "list in version $($older.Name)"
            Stop-App $app
            Check (Same (Join-Path $kept "Gelistet.lnk") $listedHash) "version $($older.Name) shows the moved item"
        }
        $process = Start-Process -FilePath $Executable -ArgumentList "--configure-startup", "return-desktop-items" -PassThru -Wait
        Check ($process.ExitCode -eq 0 -and (Same (Join-Path $desktop "Gelistet.lnk") $listedHash)) "uninstalling returns the items to the desktop"
        Check (-not (Test-Path -LiteralPath $kept)) "nothing is left behind"

        # A collapsed panel that opens under the pointer also opens for an icon that is dragged over it.
        $note = Join-Path $desktop "Notiz.txt"; New-Sample $note; $noteHash = (Get-FileHash -LiteralPath $note).Hash
        Write-Settings @{ Language = "de"; CloseBehavior = "Minimize"; Windows = @(@{ PanelTitle = "Ablage"; FolderPath = $shelf; DefaultFolderPath = $shelf; ExpandOnHover = $true; IsCollapsed = $true; Left = 900; Top = 40; Width = 400; Height = 48; ExpandedHeight = 300 }) }
        $app = Start-App $Executable; Hide-Main
        function Height { $rect = [DPLife]::Bounds((Get-Named $app.Id "Ablage")); $rect.Bottom - $rect.Top }
        Wait-For { (Get-Named $app.Id "Ablage") -ne [IntPtr]::Zero } "collapsed panel"
        # Explorer sometimes shows a new file only after a refresh.
        Wait-For { [void][DPLife]::Send([DPLife]::DesktopView(), 0x111, [IntPtr]0x7103, [IntPtr]::Zero); Start-Sleep -Milliseconds 500; Get-Icon "Notiz" } "icon Notiz on the desktop" 40; Start-Sleep -Seconds 1
        Check ((Height) -lt 100) "the panel is collapsed"
        $box = Get-Icon "Notiz"; $from = @([int](($box.Left + $box.Right) / 2), [int](($box.Top + $box.Bottom) / 2)); $over = @(1100, 64)
        [DPLife]::Move($from[0], $from[1]); Start-Sleep -Milliseconds 200; [DPLife]::Button($true); Start-Sleep -Milliseconds 150
        foreach ($step in 1..20) { [DPLife]::Move([int]($from[0] + ($over[0] - $from[0]) * $step / 20), [int]($from[1] + ($over[1] - $from[1]) * $step / 20)); Start-Sleep -Milliseconds 30 }
        try { Wait-For { (Height) -gt 200 } "panel opens while an icon is over it" 5 }
        finally {
            foreach ($step in 1..10) { [DPLife]::Move($over[0], $over[1] + 15 * $step); Start-Sleep -Milliseconds 40 }
            Start-Sleep -Milliseconds 300; [DPLife]::Button($false)
        }
        Wait-For { -not (Test-Path -LiteralPath $note) } "file leaves the desktop"
        Check (Same (Join-Path $shelf "Notiz.txt") $noteHash) "a file dragged over a collapsed panel opens it and lands inside"
        [DPLife]::Move(600, 700)
        Wait-For { (Height) -lt 100 } "panel closes when the pointer leaves" 10
        Check $true "the panel closes again when the pointer leaves"
        Stop-App $app
    }
    "Layouts" {
        # Switching layouts without the main window: real key presses and real shortcuts on the desktop.
        Reset-Data
        (New-Object -ComObject Shell.Application).MinimizeAll(); Start-Sleep -Seconds 1
        $kept = Join-Path $storage ".DesktopItems"; New-Item -ItemType Directory -Force -Path $kept | Out-Null
        $item = Join-Path $kept "Behalten.txt"; New-Sample $item; $itemHash = (Get-FileHash -LiteralPath $item).Hash
        function New-Panel([string]$Title, [int]$Left) { @{ PanelId = [Guid]::NewGuid().ToString(); PanelTitle = $Title; FolderPath = $work; DefaultFolderPath = $work; Left = $Left; Top = 40; Width = 300; Height = 300 } }
        $office = @((New-Panel "Akten" 40), @{ PanelId = [Guid]::NewGuid().ToString(); PanelTitle = "Werkzeug"; PanelType = "List"; PinnedItems = @($item); Left = 360; Top = 40; Width = 300; Height = 300 })
        $private = @(New-Panel "Fotos" 700)
        Write-Settings @{ Language = "de"; CloseBehavior = "Minimize"; Windows = $office; ActiveLayout = "Arbeit"; Layouts = @(@{ Name = "Arbeit"; Panels = $office }, @{ Name = "Zu Hause"; Panels = $private; Hotkey = "Ctrl + Alt + 2" }) }
        $app = Start-App $Executable
        $main = Get-Named $app.Id "DesktopPlus"
        [void][DPLife]::PostMessage($main, 0x10, [IntPtr]::Zero, [IntPtr]::Zero)
        Wait-For { -not [DPLife]::IsWindowVisible($main) } "closed main window"
        function Shown([string[]]$Titles) {
            foreach ($title in "Akten", "Werkzeug", "Fotos") {
                $panel = Get-Named $app.Id $title
                if (($panel -ne [IntPtr]::Zero -and [DPLife]::IsWindowVisible($panel)) -ne ($Titles -contains $title)) { return $false }
            }
            return $true
        }
        function Press-Keys([byte[]]$Keys) {
            foreach ($key in $Keys) { [DPLife]::Key($key, $true); Start-Sleep -Milliseconds 40 }
            [Array]::Reverse($Keys)
            foreach ($key in $Keys) { [DPLife]::Key($key, $false); Start-Sleep -Milliseconds 40 }
        }
        Wait-For { Shown "Akten", "Werkzeug" } "first layout"
        Press-Keys 0x11, 0x12, 0x4C
        Wait-For { Shown "Fotos" } "next layout"
        Check (-not [DPLife]::IsWindowVisible($main)) "Ctrl+Alt+L shows the next layout, the main window stays closed"
        Start-Sleep -Seconds 2
        Check ((Get-FileHash -LiteralPath $item).Hash -eq $itemHash -and -not (Test-Path -LiteralPath (Join-Path $desktop "Behalten.txt"))) "an item of the other layout does not appear on the desktop"
        # A change belongs to the layout in which it was made.
        [void][DPLife]::SetWindowPos((Get-Named $app.Id "Fotos"), [IntPtr]::Zero, 900, 300, 0, 0, 0x15)
        Start-Sleep -Seconds 1
        Press-Keys 0x11, 0x12, 0x4C
        Wait-For { Shown "Akten", "Werkzeug" } "first layout again"
        Press-Keys 0x11, 0x12, 0x32
        Wait-For { Shown "Fotos" } "layout with its own keys"
        $place = [DPLife]::Bounds((Get-Named $app.Id "Fotos"))
        Check ($place.Left -eq 900 -and $place.Top -eq 300) "the layout's own keys show it with the moved panel ($($place.Left),$($place.Top))"
        Press-Keys 0x11, 0x12, 0x32; Start-Sleep -Seconds 1
        Check (Shown "Fotos") "the same keys again change nothing"
        Check (@(Get-ChildItem -LiteralPath $backups -Filter *.json -ErrorAction SilentlyContinue).Count -eq 0) "switching pushes out no backups"

        # The menu puts the shortcut on the desktop: the entry above the last one, then the first layout.
        Send-Command $app 226
        Wait-For { [DPLife]::Menu($app.Id) -ne [IntPtr]::Zero } "menu for layouts"
        Start-Sleep -Milliseconds 400
        foreach ($key in 0x26, 0x26, 0x0D) { Press-Keys $key; Start-Sleep -Milliseconds 100 }
        Start-Sleep -Milliseconds 700
        Wait-For { [DPLife]::Menu($app.Id) -ne [IntPtr]::Zero } "list of layouts"
        foreach ($key in 0x28, 0x0D) { Press-Keys $key; Start-Sleep -Milliseconds 100 }
        $link = Join-Path $desktop "Layout Arbeit.lnk"
        Wait-For { Test-Path -LiteralPath $link } "shortcut on the desktop"
        $shell = New-Object -ComObject WScript.Shell
        $target = $shell.CreateShortcut($link)
        Check ($target.TargetPath -eq $Executable -and $target.Arguments -eq '--layout "Arbeit"') "the menu puts a shortcut for the layout on the desktop ($($target.Arguments))"
        [void][DPLife]::PostMessage($main, 0x10, [IntPtr]::Zero, [IntPtr]::Zero)
        Wait-For { -not [DPLife]::IsWindowVisible($main) } "main window closed again"
        Invoke-Item -LiteralPath $link
        Wait-For { Shown "Akten", "Werkzeug" } "layout of the shortcut"
        Start-Sleep -Seconds 1
        Check (-not [DPLife]::IsWindowVisible($main) -and @(Get-Process DesktopPlus).Count -eq 1) "opening the shortcut switches the running program, no window opens"
        $second = $shell.CreateShortcut((Join-Path $desktop "Layout Zu Hause.lnk")); $second.TargetPath = $Executable; $second.Arguments = '--layout "Zu Hause"'; $second.Save()
        Stop-App $app
        Invoke-Item -LiteralPath (Join-Path $desktop "Layout Zu Hause.lnk")
        Wait-For { @(Get-Process DesktopPlus -ErrorAction SilentlyContinue).Count -eq 1 } "program started by the shortcut"
        $app = Get-Process DesktopPlus; [void]$app.Handle
        Wait-For { Shown "Fotos" } "layout after the start"
        Check (-not [DPLife]::IsWindowVisible((Get-Named $app.Id "DesktopPlus"))) "without the program running, the shortcut starts it with the layout and without a window"
        Check ((Get-FileHash -LiteralPath $item).Hash -eq $itemHash) "the item is still kept after a restart in the other layout"
        Stop-App $app
        # Automatic sorting would take them out of reach.
        $settings = Read-Settings
        Check ($settings.ActiveLayout -eq "Zu Hause" -and @($settings.Layouts).Count -eq 2) "the settings name the layout that is shown"
        $other = $shell.CreateShortcut((Join-Path $desktop "Anderes.lnk")); $other.TargetPath = "$env:WINDIR\System32\notepad.exe"; $other.Save()
        $app = Start-App $Executable
        Send-Command $app 233
        Wait-For { -not (Test-Path -LiteralPath (Join-Path $desktop "Anderes.lnk")) } "sorted shortcut" 60
        Start-Sleep -Seconds 1
        Check (Test-Path -LiteralPath $link) "sorting leaves the shortcut of a layout on the desktop"
        Stop-App $app
    }
    "Soak" {
        Reset-Data
        $large = Join-Path $work "Viele"; $busy = Join-Path $work "Betrieb"; $nested = Join-Path $work "Tief"
        New-Item -ItemType Directory -Path $large, $busy, $nested | Out-Null
        foreach ($number in 1..4000) { [IO.File]::WriteAllText((Join-Path $large ("Datei {0:0000}.txt" -f $number)), "x") }
        foreach ($outer in 1..40) { $sub = Join-Path $nested "Ordner $outer"; New-Item -ItemType Directory -Path $sub | Out-Null; foreach ($inner in 1..50) { [IO.File]::WriteAllText((Join-Path $sub "Eintrag $outer-$inner.txt"), "x") } }
        function Panel([string]$Title, [string]$Path, [string]$Mode, [int]$Left, [int]$Top) { @{ PanelTitle = $Title; FolderPath = $Path; DefaultFolderPath = $Path; ViewMode = $Mode; Left = $Left; Top = $Top; Width = 420; Height = 320; Tabs = @(@{ TabName = "$Title A"; FolderPath = $Path; DefaultFolderPath = $Path; ViewMode = $Mode }, @{ TabName = "$Title B"; FolderPath = $nested; DefaultFolderPath = $nested; ViewMode = "details" }) } }
        Add-Type -AssemblyName System.Drawing
        $picture = Join-Path $work "Bild.png"; $image = New-Object Drawing.Bitmap 1600, 1200; $image.Save($picture, [Drawing.Imaging.ImageFormat]::Png); $image.Dispose()
        $pictured = Panel "Symbole" $busy "icons" 20 360; $pictured.BackgroundPicture = @{ Path = $picture; Mode = "section"; Dim = 40; Zoom = 150 }
        Write-Settings @{ Language = "de"; CloseBehavior = "Exit"; Windows = @((Panel "Viele" $large "details" 20 20), (Panel "Betrieb" $busy "details" 460 20), $pictured, (Panel "Tief" $nested "details" 460 360)) }
        $app = Start-App $Executable
        Wait-For { (Get-Named $app.Id "Tief") -ne [IntPtr]::Zero } "panels"
        $main = Get-Named $app.Id "DesktopPlus"
        $panels = @("Viele", "Betrieb", "Symbole", "Tief" | ForEach-Object { Get-Named $app.Id $_ })
        function Sample { $app.Refresh(); [pscustomobject]@{ MB = [Math]::Round($app.PrivateMemorySize64 / 1MB, 1); Handles = $app.HandleCount; Gdi = [DPLife]::GetGuiResources($app.Handle, 0); User = [DPLife]::GetGuiResources($app.Handle, 1); Threads = $app.Threads.Count } }
        function Exercise([int]$Round) {
            foreach ($number in 1..25) { [IO.File]::WriteAllText((Join-Path $busy "Neu $number.txt"), "$Round") }
            foreach ($panel in $panels) {
                $tabs = [DPLife]::GetDlgItem($panel, 101)
                foreach ($key in 0x27, 0x25) { [void][DPLife]::PostMessage($tabs, 0x100, [IntPtr]$key, [IntPtr]::Zero); [void][DPLife]::PostMessage($tabs, 0x101, [IntPtr]$key, [IntPtr]::Zero); Start-Sleep -Milliseconds 60 }
                [void][DPLife]::PostMessage($panel, 0x111, [IntPtr]219, [IntPtr]::Zero); Start-Sleep -Milliseconds 80
                [void][DPLife]::PostMessage($panel, 0x111, [IntPtr]219, [IntPtr]::Zero)
            }
            $search = [DPLife]::GetDlgItem($panels[3], 102)
            [void][DPLife]::SetText($search, 0xC, [IntPtr]::Zero, "Eintrag $($Round % 40)-"); Start-Sleep -Milliseconds 200
            [void][DPLife]::SetText($search, 0xC, [IntPtr]::Zero, "")
            foreach ($number in 1..25) { Rename-Item -LiteralPath (Join-Path $busy "Neu $number.txt") -NewName "Alt $number.txt" }
            foreach ($page in 203, 229, 228, 245, 244) { [void][DPLife]::PostMessage($main, 0x111, [IntPtr]$page, [IntPtr]::Zero); Start-Sleep -Milliseconds 60 }
            foreach ($toggle in 1..2) { [void][DPLife]::PostMessage($main, 0x111, [IntPtr]202, [IntPtr]::Zero); Start-Sleep -Milliseconds 60 }
            Get-ChildItem -LiteralPath $busy -File | Remove-Item -Force
            if ($app.HasExited) { throw "DesktopPlus crashed in round $Round with code $($app.ExitCode)" }
            $answer = [Diagnostics.Stopwatch]::StartNew()
            if (-not [DPLife]::Responds($main)) {
                # Shows where the program waits, and whether it goes on by itself.
                $debugger = "${env:ProgramFiles(x86)}\Windows Kits\10\Debuggers\x64\cdb.exe"
                if (Test-Path $debugger) { & $debugger -pv -p $app.Id -y "$(Split-Path -Parent $app.Path);srv*C:\symbols*https://msdl.microsoft.com/download/symbols" -lines -c "~*kn 60;qd" 2>&1 | Out-Host }
                $recovered = $false
                foreach ($try in 1..12) { if ([DPLife]::Responds($main)) { $recovered = $true; break } }
                throw "DesktopPlus stopped responding in round $Round, went on by itself: $recovered, after $([Math]::Round($answer.Elapsed.TotalSeconds)) s"
            }
            if ($answer.ElapsedMilliseconds -gt 500) { Write-Host "  Slow answer in round ${Round}: $($answer.ElapsedMilliseconds) ms" }
        }
        foreach ($round in 1..25) { Exercise $round }
        Start-Sleep -Seconds 10
        $start = Sample
        Write-Host "  After warm-up: $($start | ConvertTo-Json -Compress)"
        $timer = [Diagnostics.Stopwatch]::StartNew(); $round = 25; $next = 1
        while ($timer.Elapsed.TotalMinutes -lt $Minutes) {
            $round++; Exercise $round
            if ($timer.Elapsed.TotalMinutes -ge $next) { Write-Host "  Minute ${next}, round ${round}: $(Sample | ConvertTo-Json -Compress)"; $next++ }
        }
        Start-Sleep -Seconds 15
        $end = Sample
        $cpu = $app.TotalProcessorTime.TotalMilliseconds; Start-Sleep -Seconds 10; $app.Refresh()
        $idle = ($app.TotalProcessorTime.TotalMilliseconds - $cpu) / 100
        Write-Host "  At the end:    $($end | ConvertTo-Json -Compress); idle CPU $([Math]::Round($idle, 2)) % of one core"
        if ($env:GITHUB_STEP_SUMMARY) { "Soak: $round rounds in $Minutes minutes, start $($start | ConvertTo-Json -Compress), end $($end | ConvertTo-Json -Compress), idle CPU $([Math]::Round($idle, 2)) %" | Add-Content $env:GITHUB_STEP_SUMMARY }
        Check ($end.Gdi -le $start.Gdi + 40) "no growing number of drawing objects"
        Check ($end.User -le $start.User + 40) "no growing number of windows"
        Check ($end.Handles -le $start.Handles + 100) "no growing number of handles"
        Check ($end.MB -le $start.MB + 40) "no growing memory use"
        Check ($idle -lt 3) "almost no processor use when idle"
        Stop-App $app
        Check $true "$round rounds without crash, normal exit"
    }
}
Write-Host "$Suite passed: $script:checks checks"
if ($env:GITHUB_STEP_SUMMARY) { "$Suite passed: $script:checks checks" | Add-Content $env:GITHUB_STEP_SUMMARY }
