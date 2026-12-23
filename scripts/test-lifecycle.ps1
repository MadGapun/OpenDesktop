# End-to-end checks with the real program, real files and the real installer.
# They change the desktop, AppData and installed programs, so they only run on
# disposable GitHub runners.
param(
    [Parameter(Mandatory = $true)][ValidateSet("Sort", "History", "Install", "UpdateOriginal", "Update", "Versions", "Soak", "Robust", "Eject", "Monitors")][string]$Suite,
    [string]$Executable = "",
    [string]$Installer = "",
    [string]$OriginalDirectory = "",
    [string]$ExpectedVersion = "",
    [string]$ExpectedExecutable = "",
    [int]$Minutes = 8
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
    [DllImport("user32.dll")] static extern IntPtr SendMessageTimeout(IntPtr window, uint message, IntPtr w, IntPtr l, uint flags, uint timeout, out IntPtr result);
    [DllImport("user32.dll")] public static extern uint GetGuiResources(IntPtr process, uint kind);
    [StructLayout(LayoutKind.Sequential)] struct Area { public int Left, Top, Right, Bottom; }
    [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr window, out Area area);
    public static string Place(IntPtr window) { Area area; GetWindowRect(window, out area); return area.Left + "," + area.Top + " " + (area.Right - area.Left) + "x" + (area.Bottom - area.Top); }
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
        # A file with the same name already exists at the destination.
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
            Check (Test-Path -LiteralPath (Join-Path $storage "Folders\Mein Ordner\Unterordner\Tief.txt")) "sorting: folders move with their contents"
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
        Check (Test-Path -LiteralPath (Join-Path $storage "Documents\Erste Datei.pdf")) "the first file still exists in the storage folder"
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
        $p = Start-Process -FilePath $uninstaller -ArgumentList $silent -PassThru -Wait
        Wait-For { -not (Test-Path -LiteralPath $exe) } "removing the program"
        Start-Sleep -Seconds 2
        Check (-not (Test-Path -LiteralPath $target) -or @(Get-ChildItem -LiteralPath $target -Recurse -File).Count -eq 0) "uninstalling leaves no program files"
        Check (@(Entries).Count -eq 0) "uninstalling removes the entry under Apps"
        Check (-not (Get-ScheduledTask -TaskName "DesktopPlus Startup" -ErrorAction SilentlyContinue)) "uninstalling removes the startup task"
        Check (Test-Path -LiteralPath (Join-Path $folder "Datei.txt")) "uninstalling keeps the user's files"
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
        # The previous release of this edition updates itself to the published one.
        Reset-Data
        $exe = Join-Path $work "DesktopPlus.exe"; Copy-Item -LiteralPath $Executable -Destination $exe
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
        $box = Get-Box $app.Id
        Check ([DPLife]::Texts($box) -like "*Automatische Updates werden dabei ausgeschaltet*") "the question names the change to automatic updates"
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
    "Soak" {
        Reset-Data
        $large = Join-Path $work "Viele"; $busy = Join-Path $work "Betrieb"; $nested = Join-Path $work "Tief"
        New-Item -ItemType Directory -Path $large, $busy, $nested | Out-Null
        foreach ($number in 1..4000) { [IO.File]::WriteAllText((Join-Path $large ("Datei {0:0000}.txt" -f $number)), "x") }
        foreach ($outer in 1..40) { $sub = Join-Path $nested "Ordner $outer"; New-Item -ItemType Directory -Path $sub | Out-Null; foreach ($inner in 1..50) { [IO.File]::WriteAllText((Join-Path $sub "Eintrag $outer-$inner.txt"), "x") } }
        function Panel([string]$Title, [string]$Path, [string]$Mode, [int]$Left, [int]$Top) { @{ PanelTitle = $Title; FolderPath = $Path; DefaultFolderPath = $Path; ViewMode = $Mode; Left = $Left; Top = $Top; Width = 420; Height = 320; Tabs = @(@{ TabName = "$Title A"; FolderPath = $Path; DefaultFolderPath = $Path; ViewMode = $Mode }, @{ TabName = "$Title B"; FolderPath = $nested; DefaultFolderPath = $nested; ViewMode = "details" }) } }
        Write-Settings @{ Language = "de"; CloseBehavior = "Exit"; Windows = @((Panel "Viele" $large "details" 20 20), (Panel "Betrieb" $busy "details" 460 20), (Panel "Symbole" $busy "icons" 20 360), (Panel "Tief" $nested "details" 460 360)) }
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
            if (-not [DPLife]::Responds($main)) { throw "DesktopPlus stopped responding in round $Round" }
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
