# Opens, holds, folds and drags panels with real mouse input on the real desktop.
# Changes the desktop and AppData, so it only runs on disposable GitHub runners.
param([Parameter(Mandatory = $true)][string]$Executable)
$ErrorActionPreference = "Stop"
if ($env:GITHUB_ACTIONS -ne "true") { throw "This script changes user data and only runs on GitHub runners." }
$Executable = (Resolve-Path -LiteralPath $Executable).Path

Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class Pointer {
    [StructLayout(LayoutKind.Sequential)] public struct Rect { public int Left, Top, Right, Bottom; }
    [StructLayout(LayoutKind.Sequential)] public struct Point { public int X, Y; }
    delegate bool EnumProc(IntPtr window, IntPtr data);
    [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc callback, IntPtr data);
    [DllImport("user32.dll")] static extern bool EnumChildWindows(IntPtr parent, EnumProc callback, IntPtr data);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr window, out uint process);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetWindowText(IntPtr window, StringBuilder text, int length);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetClassName(IntPtr window, StringBuilder text, int length);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr window);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr window, out Rect rect);
    [DllImport("user32.dll")] public static extern IntPtr WindowFromPoint(Point point);
    [DllImport("user32.dll")] public static extern IntPtr GetAncestor(IntPtr window, uint flags);
    [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr window, uint message, IntPtr w, IntPtr l);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern void mouse_event(uint flags, int x, int y, int data, IntPtr extra);
    [DllImport("user32.dll")] public static extern void keybd_event(byte key, byte scan, uint flags, IntPtr extra);
    [DllImport("user32.dll")] public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr value);
    static string Text(IntPtr window) { var text = new StringBuilder(512); GetWindowText(window, text, 512); return text.ToString(); }
    public static string Class(IntPtr window) { var text = new StringBuilder(256); GetClassName(window, text, 256); return text.ToString(); }
    public static IntPtr Find(uint process, string title) {
        IntPtr found = IntPtr.Zero;
        EnumWindows((window, data) => { uint owner; GetWindowThreadProcessId(window, out owner);
            if (owner == process && Class(window) == "DesktopPlus.Rust.Window" && Text(window) == title) { found = window; return false; } return true; }, IntPtr.Zero);
        return found;
    }
    public static IntPtr DesktopIcons() {
        IntPtr found = IntPtr.Zero;
        EnumWindows((window, data) => {
            if (Class(window) == "Progman" || Class(window) == "WorkerW")
                EnumChildWindows(window, (child, more) => { if (Class(child) == "SysListView32") { found = child; return false; } return true; }, IntPtr.Zero);
            return found == IntPtr.Zero; }, IntPtr.Zero);
        return found;
    }
    [DllImport("user32.dll", EntryPoint="SendMessageW")] static extern IntPtr Send(IntPtr window, uint message, IntPtr w, IntPtr l);
    public static int SelectedIcons() { return (int)Send(DesktopIcons(), 0x1032, IntPtr.Zero, IntPtr.Zero); }
    public static int Icons() { return (int)Send(DesktopIcons(), 0x1004, IntPtr.Zero, IntPtr.Zero); }
    public static string ClassAt(int x, int y) { return Class(GetAncestor(WindowFromPoint(new Point { X = x, Y = y }), 2)); }
}
'@
[void][Pointer]::SetThreadDpiAwarenessContext([IntPtr](-4))

$script:app = $null
$script:failures = @()
$none = [IntPtr]::Zero
function Check([bool]$Condition, [string]$Description) {
    if ($Condition) { Write-Host "  ok  $Description" } else { $script:failures += $Description; Write-Host "  FOUND  $Description" -ForegroundColor Red }
}
function Test-Until([scriptblock]$Condition, [int]$Seconds = 5) {
    $timer = [Diagnostics.Stopwatch]::StartNew()
    while ($timer.Elapsed.TotalSeconds -lt $Seconds) { if (& $Condition) { return $true }; Start-Sleep -Milliseconds 50 }
    $false
}
function Move-Pointer([int]$X, [int]$Y) { [void][Pointer]::SetCursorPos($X, $Y); [Pointer]::mouse_event(1, 0, 0, 0, $none); Start-Sleep -Milliseconds 60 }
function Press { [Pointer]::mouse_event(2, 0, 0, 0, $none); Start-Sleep -Milliseconds 40 }
function Release { [Pointer]::mouse_event(4, 0, 0, 0, $none); Start-Sleep -Milliseconds 40 }
function Click-At([int]$X, [int]$Y, [int]$Times = 1) { Move-Pointer $X $Y; foreach ($i in 1..$Times) { Press; Release; Start-Sleep -Milliseconds 60 } }
function Leave { Move-Pointer 1200 800; Start-Sleep -Milliseconds 700 }
function Get-Area([string]$Title) { $r = New-Object Pointer+Rect; [void][Pointer]::GetWindowRect([Pointer]::Find($script:app.Id, $Title), [ref]$r); $r }
function Test-Open([string]$Title) { $r = Get-Area $Title; ($r.Bottom - $r.Top) -gt 200 }
function Check-State([bool]$Alpha, [bool]$Beta, [string]$Description) {
    [void](Test-Until { (Test-Open "Alpha") -eq $Alpha -and (Test-Open "Beta") -eq $Beta } 3)
    Start-Sleep -Milliseconds 400
    $state = "Alpha $(if (Test-Open 'Alpha') { 'open' } else { 'folded' }), Beta $(if (Test-Open 'Beta') { 'open' } else { 'folded' })"
    Check ((Test-Open "Alpha") -eq $Alpha -and (Test-Open "Beta") -eq $Beta) "$Description [$state]"
}
function Click-Title([string]$Title, [int]$Times = 1) { $r = Get-Area $Title; Click-At ($r.Left + 60) ($r.Top + 20) $Times }
function Double-ClickDesktop { Wait-NextPair; Click-At 1200 800 2 }
# Clicks of two steps must not form a double-click.
function Wait-NextPair { Start-Sleep -Milliseconds 800 }

$settingsFile = "$env:APPDATA\DesktopPlus\Native\settings.json"
[void](New-Item -ItemType Directory -Force -Path (Split-Path $settingsFile))
$script:foldOnDesktop = $true
$script:movement = "titlebar"
$script:lowerPlace = 840, 200
$script:grid = $null
function Start-App([switch]$Fresh) {
    if ($Fresh) {
        $panel = { param($Id, $Title, $Left, $Top) @{ PanelId = $Id; PanelTitle = $Title; PanelType = "List"; Left = $Left; Top = $Top; Width = 300; Height = 48; ExpandedHeight = 300; IsCollapsed = $true; ExpandOnHover = $true; MovementMode = $script:movement } }
        $settings = @{ Language = "de"; CloseBehavior = "Minimize"; FoldOnDesktopDoubleClick = $script:foldOnDesktop; Windows = @((& $panel "a" "Alpha" 500 200), (& $panel "b" "Beta" $script:lowerPlace[0] $script:lowerPlace[1])) }
        if ($script:grid) { $settings.PanelGrid = $script:grid }
        [IO.File]::WriteAllText($settingsFile, ($settings | ConvertTo-Json -Depth 6))
    }
    $script:app = Start-Process -FilePath $Executable -ArgumentList "--startup" -PassThru
    if (-not (Test-Until { [Pointer]::Find($script:app.Id, "Beta") -ne $none } 30)) { throw "The panels did not appear" }
    Start-Sleep -Milliseconds 1500
}
function Stop-App {
    [void][Pointer]::PostMessage([Pointer]::Find($script:app.Id, "DesktopPlus M"), 0x111, [IntPtr]204, $none)
    if (-not $script:app.WaitForExit(15000)) { throw "The program did not exit" }
}

[void](New-Item -ItemType Directory -Force -Path (Join-Path ([Environment]::GetFolderPath("Desktop")) "Testordner"))
(New-Object -ComObject Shell.Application).MinimizeAll()
Start-Sleep -Seconds 2
Start-App -Fresh
Leave
Write-Host "Desktop under the pointer: $([Pointer]::ClassAt(1200, 800))"
Check ([Pointer]::ClassAt(1200, 800) -in "Progman", "WorkerW") "the empty desktop is reachable"

Write-Host "Clicks on the title"
$alpha = Get-Area "Alpha"; Move-Pointer ($alpha.Left + 60) ($alpha.Top + 20); Check-State $true $false "unfolds under the pointer"
Leave; Check-State $false $false "folds when the pointer leaves"
Click-Title "Alpha"; Leave; Check-State $true $false "a click keeps it open"
$beta = Get-Area "Beta"; Move-Pointer ($beta.Left + 60) ($beta.Top + 20); Check-State $true $true "another one unfolds under the pointer"
Leave; Check-State $true $false "and only that one folds again"
Wait-NextPair; Click-Title "Alpha"; Check-State $false $false "the next click folds it under the pointer"
Leave; Wait-NextPair; Click-Title "Alpha" 2; Leave; Check-State $true $false "a double-click opens it like one click"
Wait-NextPair; Click-Title "Beta"; Leave; Check-State $false $true "another title takes its place"
Wait-NextPair; [Pointer]::keybd_event(0x11, 0, 0, $none); Click-Title "Alpha"; [Pointer]::keybd_event(0x11, 0, 2, $none)
Leave; Check-State $true $true "with Ctrl both stay open"

Write-Host "Clicks on the desktop"
Wait-NextPair; Click-At 1200 800; Check-State $true $true "one click changes nothing"
Wait-NextPair; Click-At 1200 800; Start-Sleep -Milliseconds 100; Click-At 1500 900; Check-State $true $true "two clicks in different places change nothing"
# An icon is where a click selects something.
$icon = $null
foreach ($y in 45, 145, 245) { if (-not $icon) { Wait-NextPair; Click-At 45 $y; Start-Sleep -Milliseconds 300; if ([Pointer]::SelectedIcons() -eq 1) { $icon = $y } } }
Check ($null -ne $icon) "an icon on the desktop was found [$([Pointer]::Icons()) icons]"
if ($icon) {
    Wait-NextPair; Click-At 45 $icon 2; Start-Sleep -Seconds 3
    Check-State $true $true "a double-click on an icon changes nothing"
    foreach ($window in @((New-Object -ComObject Shell.Application).Windows())) { $window.Quit() }
    Get-Process msedge, chrome, firefox -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
    Start-Sleep -Seconds 2
    Wait-NextPair; Click-At 1200 800; Start-Sleep -Milliseconds 300
    Check ([Pointer]::SelectedIcons() -eq 0) "a click on the empty desktop selects nothing"
}
Double-ClickDesktop; Check-State $false $false "a double-click on the empty desktop folds both"
Wait-NextPair; Click-Title "Alpha"; Leave; Double-ClickDesktop; Check-State $false $false "it works a second time"

Write-Host "Restart"
Wait-NextPair; Click-Title "Alpha"; Leave; Check-State $true $false "open before the restart"
Stop-App; Start-App; Leave; Check-State $false $false "folded after the restart"
$area = Get-Area "Alpha"; Check ($area.Left -eq 500 -and $area.Top -eq 200) "in its own place [$($area.Left), $($area.Top)]"
Stop-App

Write-Host "Switched off"
$script:foldOnDesktop = $false; Start-App -Fresh; Leave
Click-Title "Alpha"; Leave; Double-ClickDesktop; Check-State $true $false "the double-click on the desktop does nothing"
Wait-NextPair; Click-Title "Alpha"; Leave

Write-Host "Dragging"
function Drag([string]$Title, [int]$Left, [int]$Top, [switch]$Alt) {
    $r = Get-Area $Title; $x = $r.Left + 60; $y = $r.Top + 20
    Move-Pointer $x $y; Start-Sleep -Milliseconds 700
    if ($Alt) { [Pointer]::keybd_event(0x12, 0, 0, $none) }
    Press
    foreach ($i in 1..12) { Move-Pointer ([int]($x + ($Left - $r.Left) * $i / 12)) ([int]($y + ($Top - $r.Top) * $i / 12)) }
    Release
    if ($Alt) { [Pointer]::keybd_event(0x12, 0, 2, $none) }
    Leave; Wait-NextPair
}
function Check-Place([string]$Title, [int]$Left, [int]$Top, [string]$Description) { $r = Get-Area $Title; Check ($r.Left -eq $Left -and $r.Top -eq $Top) "$Description [$($r.Left), $($r.Top)]" }
Drag "Beta" 1000 500; Check-Place "Beta" 1000 500 "a panel moves freely where nothing is near"
Check (Test-Open "Beta") "it stays open after it was dragged"
Click-Title "Beta"; Leave
$header = (Get-Area "Alpha").Bottom
Drag "Beta" 507 ($header + 6); Check-Place "Beta" 500 $header "it snaps below the other one"
Click-Title "Beta"; Leave
Drag "Beta" 507 ($header + 6) -Alt; Check-Place "Beta" 507 ($header + 6) "with Alt it stays free"
Click-Title "Beta"; Leave
Drag "Beta" 8 400; Check-Place "Beta" 0 400 "it snaps to the edge of the screen"
Stop-App

Write-Host "Making room"
$script:lowerPlace = 500, 248; $script:foldOnDesktop = $true; Start-App -Fresh; Leave
$alpha = Get-Area "Alpha"; Move-Pointer ($alpha.Left + 60) ($alpha.Top + 20); Check-State $true $false "unfolds under the pointer"
Check-Place "Beta" 500 248 "and covers the panel below"
Leave; Wait-NextPair; Click-Title "Alpha"; Leave; Check-State $true $false "a click keeps it open"
Check-Place "Beta" 500 500 "and pushes the panel below down"
Wait-NextPair; Click-Title "Beta"; Leave; Wait-NextPair; Check-State $false $true "a click on the pushed panel opens that one"
Check-Place "Beta" 500 248 "and it returns to its own place"
Wait-NextPair; [Pointer]::keybd_event(0x11, 0, 0, $none); Click-Title "Alpha"; [Pointer]::keybd_event(0x11, 0, 2, $none)
Leave; Check-State $true $true "with Ctrl both stay open"
Check-Place "Beta" 500 500 "and lie below each other"
Double-ClickDesktop; Check-State $false $false "a double-click on the empty desktop folds both"
Check-Place "Beta" 500 248 "and brings the lower one back"
Wait-NextPair; Click-Title "Alpha"; Leave
Stop-App; Start-App; Leave; Check-State $false $false "folded after the restart"
Check-Place "Alpha" 500 200 "the upper one is in its own place"; Check-Place "Beta" 500 248 "the lower one, too"
Wait-NextPair; Click-Title "Alpha"; Leave
Drag "Beta" 1000 500; Check-Place "Beta" 1000 500 "a pushed panel can be dragged away"
Wait-NextPair; Click-Title "Alpha"; Leave; Check-Place "Beta" 1000 500 "and stays there"
Stop-App
$script:lowerPlace = 840, 200

Write-Host "Making room in a grid"
$script:grid = @{ Fold = $true; Gap = 8; PanelWidth = 300; Columns = 1; Corner = "TopLeft"; Keep = $true; Active = $true; Order = @("a", "b") }
Start-App -Fresh; Click-Title "Alpha"; Leave; Wait-NextPair; Click-Title "Alpha"; Leave; Wait-NextPair
Check-State $false $false "both are folded"
Check-Place "Alpha" 8 8 "the upper one is in its cell"; Check-Place "Beta" 8 64 "the lower one, too"
Click-Title "Alpha"; Leave; Start-Sleep -Seconds 2; Check-State $true $false "a click keeps it open"
Check-Place "Beta" 8 316 "and pushes the panel below down, where the grid leaves it"
Wait-NextPair; Click-Title "Beta"; Leave; Wait-NextPair; Check-State $false $true "a click on the pushed panel opens that one"
Check-Place "Beta" 8 64 "and it returns to its cell"
Wait-NextPair; Click-Title "Beta"; Leave; Wait-NextPair; Click-Title "Alpha"; Leave
Drag "Beta" 14 12; Start-Sleep -Seconds 1
Check-Place "Beta" 8 8 "a pushed panel can be dragged to the first cell"
Wait-NextPair; Double-ClickDesktop; Start-Sleep -Seconds 1; Check-State $false $false "a double-click on the empty desktop folds both"
Check-Place "Alpha" 8 64 "and both are in their cells"
Stop-App
$script:grid = $null

Write-Host "Fixed panels"
$script:movement = "locked"; Start-App -Fresh; Leave
Drag "Alpha" 700 500; Check-Place "Alpha" 500 200 "a fixed panel stays in its place"
Check-State $false $false "dragging it is not a click"
Click-Title "Alpha"; Leave; Check-State $true $false "a click keeps it open"
Wait-NextPair; Click-Title "Beta"; Leave; Check-State $false $true "another title takes its place"
Check (-not $script:app.HasExited) "the program is still running"
Stop-App

if ($script:failures) { throw "$($script:failures.Count) findings:`n$($script:failures -join "`n")" }
Write-Host "Everything as expected."
