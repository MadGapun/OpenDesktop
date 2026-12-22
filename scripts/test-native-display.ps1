param([string]$Executable='target/debug/DesktopPlus.exe',[switch]$HoverOnly,[switch]$Original)
$ErrorActionPreference='Stop'
# -Original compares with the unchanged program. Its known faults, which this
# edition fixes, are reported there without hiding any other difference.
function Known-Fault([scriptblock]$Check,[string]$Fault) {
    try {& $Check} catch {if (-not $Original) {throw};Write-Host "KNOWN FAULT OF THE ORIGINAL: $Fault. $($_.Exception.Message)"}
}
$repo=Split-Path -Parent $PSScriptRoot
$Executable=(Resolve-Path -LiteralPath $Executable).Path
$run=Join-Path $repo ('artifacts/display-tests/'+[guid]::NewGuid().ToString('N'))
$icons=Join-Path $run 'shortcuts';$photos=Join-Path $run 'photos';$details=Join-Path $run 'details'
New-Item -ItemType Directory -Force -Path $icons,$photos,$details | Out-Null
Add-Type -AssemblyName System.Drawing
# Two icon resolutions with different colors verify that the shell loads the
# real high-resolution resource, rather than a generic or enlarged 16px icon.
$pngs=@()
foreach ($size in @(16,256)) {
    $bitmap=New-Object Drawing.Bitmap $size,$size
    $graphics=[Drawing.Graphics]::FromImage($bitmap)
    $graphics.Clear($(if ($size -eq 256) {[Drawing.Color]::FromArgb(40,180,90)} else {[Drawing.Color]::Red}))
    $stream=New-Object IO.MemoryStream
    $bitmap.Save($stream,[Drawing.Imaging.ImageFormat]::Png)
    $pngs+=,@{Size=$size;Bytes=$stream.ToArray()}
    $graphics.Dispose();$bitmap.Dispose();$stream.Dispose()
}
$ico=Join-Path $run 'original.ico';$stream=[IO.File]::Create($ico);$writer=New-Object IO.BinaryWriter $stream
try {
    $writer.Write([uint16]0);$writer.Write([uint16]1);$writer.Write([uint16]2);$offset=38
    foreach ($png in $pngs) {
        $writer.Write([byte]($png.Size % 256));$writer.Write([byte]($png.Size % 256));$writer.Write([byte]0);$writer.Write([byte]0)
        $writer.Write([uint16]1);$writer.Write([uint16]32);$writer.Write([uint32]$png.Bytes.Length);$writer.Write([uint32]$offset);$offset+=$png.Bytes.Length
    }
    foreach ($png in $pngs) {$writer.Write([byte[]]$png.Bytes)}
} finally {$writer.Dispose();$stream.Dispose()}
$shell=New-Object -ComObject WScript.Shell
$link=$shell.CreateShortcut((Join-Path $icons '00 Application with a name on two lines.lnk'));$link.TargetPath=Join-Path $env:WINDIR 'System32/notepad.exe';$link.IconLocation="$ico,0";$link.Save()
[void][Runtime.InteropServices.Marshal]::FinalReleaseComObject($link);[void][Runtime.InteropServices.Marshal]::FinalReleaseComObject($shell)
foreach ($i in 1..29) {[IO.File]::WriteAllText((Join-Path $icons ('{0:D2} Game.url' -f $i)),"[InternetShortcut]`r`nURL=https://example.invalid/$i`r`nIconFile=$ico`r`nIconIndex=0`r`n")}
foreach ($i in 1..80) {[IO.File]::WriteAllText((Join-Path $details ('Document {0:D2}.txt' -f $i)),'Display fixture')}
$bitmap=New-Object Drawing.Bitmap 2048,2048;$graphics=[Drawing.Graphics]::FromImage($bitmap);$graphics.Clear([Drawing.Color]::SteelBlue)
$graphics.DrawEllipse([Drawing.Pens]::White,200,200,1600,1600);$bitmap.Save((Join-Path $photos 'Photo.png'),[Drawing.Imaging.ImageFormat]::Png);$graphics.Dispose();$bitmap.Dispose()
$settings=Join-Path $run 'settings.json';$report=Join-Path $run 'report.json'
# Glass would mix the desktop into the pixels that are compared below.
@{ Language='de';CloseBehavior='Exit';Appearance=@{GlassMode='solid'};Windows=@(
    @{PanelTitle='Display icons';FolderPath=$icons;DefaultFolderPath=$icons;ViewMode='icons';SearchVisibilityMode='button';Left=40;Top=80;Width=420;Height=480},
    @{PanelTitle='Display details';FolderPath=$details;DefaultFolderPath=$details;ViewMode='details';Left=600;Top=80;Width=620;Height=480},
    @{PanelTitle='Display photos';FolderPath=$photos;DefaultFolderPath=$photos;ViewMode='photos';Left=1250;Top=80;Width=500;Height=500}
)} | ConvertTo-Json -Depth 8 | Set-Content -LiteralPath $settings -Encoding UTF8
Add-Type -ReferencedAssemblies System.Drawing @'
using System;using System.Text;using System.Runtime.InteropServices;using System.Collections.Generic;
public static class DPDisplayTest {
 public delegate bool CB(IntPtr h,IntPtr l);
 [DllImport("user32.dll")]static extern bool EnumWindows(CB cb,IntPtr l);
 [DllImport("user32.dll")]static extern uint GetWindowThreadProcessId(IntPtr h,out uint p);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)]static extern int GetWindowText(IntPtr h,StringBuilder t,int n);
 [DllImport("user32.dll")]public static extern IntPtr GetDlgItem(IntPtr h,int id);
 [DllImport("user32.dll",CharSet=CharSet.Unicode,EntryPoint="SendMessageW")]public static extern IntPtr Send(IntPtr h,uint msg,IntPtr w,IntPtr l);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)]public static extern bool PostMessage(IntPtr h,uint msg,IntPtr w,IntPtr l);
 [DllImport("user32.dll")]public static extern bool ShowWindow(IntPtr h,int cmd);
 [DllImport("user32.dll")]public static extern bool IsWindowVisible(IntPtr h);
 [DllImport("user32.dll")]public static extern bool GetWindowRect(IntPtr h,out Rect r);
 [DllImport("user32.dll")]public static extern bool PrintWindow(IntPtr h,IntPtr dc,uint flags);
 [DllImport("user32.dll")]public static extern bool SetWindowPos(IntPtr h,IntPtr z,int x,int y,int cx,int cy,uint flags);
 [DllImport("user32.dll")]public static extern bool SetForegroundWindow(IntPtr h);
 [DllImport("user32.dll")]public static extern bool GetCursorPos(out Point p);
 [DllImport("user32.dll")]public static extern bool SetCursorPos(int x,int y);
 [DllImport("user32.dll")]public static extern bool GetScrollInfo(IntPtr h,int bar,ref Scroll info);
 [DllImport("user32.dll")]public static extern bool GetScrollBarInfo(IntPtr h,int bar,ref Bar info);
 [DllImport("user32.dll")]static extern IntPtr WindowFromPoint(Point p);
 [DllImport("user32.dll")]static extern IntPtr GetAncestor(IntPtr h,uint flags);
 [StructLayout(LayoutKind.Sequential)]public struct Rect{public int Left,Top,Right,Bottom;}
 [StructLayout(LayoutKind.Sequential)]public struct Point{public int X,Y;}
 [StructLayout(LayoutKind.Sequential)]public struct Scroll{public uint Size,Mask;public int Min,Max;public uint Page;public int Pos,Track;}
 [StructLayout(LayoutKind.Sequential)]public struct Bar{public uint Size;public Rect Area;public int Button,ThumbTop,ThumbBottom,Reserved;[MarshalAs(UnmanagedType.ByValArray,SizeConst=6)]public uint[] State;}
 public static Dictionary<string,IntPtr> Windows(int pid){var a=new Dictionary<string,IntPtr>();EnumWindows((h,l)=>{uint p;GetWindowThreadProcessId(h,out p);if(p==pid){var t=new StringBuilder(512);GetWindowText(h,t,512);if(t.Length>0)a[t.ToString()=="DesktopPlus M"?"DesktopPlus":t.ToString()]=h;}return true;},IntPtr.Zero);return a;}
 static string Map(System.Drawing.Bitmap bitmap){
  var text=new StringBuilder();
  for(int y=0;y<bitmap.Height;y++){text.Append("\n    ");for(int x=0;x<bitmap.Width;x++)text.Append(Light(bitmap.GetPixel(x,y)).ToString("X2")).Append(' ');}
  return text.ToString();
 }
 static int Light(System.Drawing.Color c){return (c.R+c.G+c.B)/3;}
 public static int[] HoverFrames(IntPtr control,Rect area,bool green,string failureImage) {
  Rect window;GetWindowRect(control,out window);
  IntPtr root=GetAncestor(control,2);
  SetWindowPos(root,new IntPtr(-1),0,0,0,0,0x43);
  SetCursorPos(window.Right+8,window.Top+8);
  System.Threading.Thread.Sleep(220);
  using(var bitmap=new System.Drawing.Bitmap(area.Right-area.Left,area.Bottom-area.Top))
  using(var graphics=System.Drawing.Graphics.FromImage(bitmap)) {
   string rest="";int baseline=0,minimum=int.MaxValue,contrast=0;
   for(int frame=0;frame<97;frame++) {
    if(frame>0 && (frame-1)%12==0) {
     bool inside=((frame-1)/12)%2==0;
     SetCursorPos(inside?(area.Left+area.Right)/2:window.Right+8,inside?(area.Top+area.Bottom)/2:window.Top+8);
    }
    // Sample existing screen pixels during interrupted transitions. PrintWindow
    // or a forced repaint would hide the incomplete frames being tested.
    var center=new Point{X=(area.Left+area.Right)/2,Y=(area.Top+area.Bottom)/2};
    if(GetAncestor(WindowFromPoint(center),2)!=root)
     throw new Exception("Hover test window is covered by another window; rerun without overlapping UI tests.");
    graphics.CopyFromScreen(area.Left,area.Top,0,0,bitmap.Size);
    int ink=0;
    // Icons are recognized by their contrast, independent of the theme colors.
    // This point lies inside the button but beside its icon.
    int surface=Light(bitmap.GetPixel(bitmap.Width/2,3)),brightest=0;
    for(int x=0;x<bitmap.Width;x++)for(int y=0;y<bitmap.Height;y++)brightest=Math.Max(brightest,Light(bitmap.GetPixel(x,y)));
    // Count the strokes without their soft edges: those blend into the brighter
    // hover surface although the icon is complete.
    if(frame==0)contrast=brightest-surface;
    for(int x=0;x<bitmap.Width;x++)for(int y=0;y<bitmap.Height;y++) {
     var p=bitmap.GetPixel(x,y);
     if(green?p.G>150&&p.R<70&&p.B<120:Light(p)>surface+contrast/2)ink++;
    }
    if(frame==0&&!green)Console.WriteLine("  at rest: surface "+surface+", brightest "+brightest+", icon pixels "+ink);
    if(frame==0){baseline=ink;rest=Map(bitmap);}
    minimum=Math.Min(minimum,ink);
    if(baseline<8 || !green && contrast<40 || ink<baseline*0.8) {
     bitmap.Save(failureImage,System.Drawing.Imaging.ImageFormat.Png);
     throw new Exception("Hover lost icon pixels at frame "+frame+": "+ink+" / "+baseline+". Brightness at rest:"+(green?"":rest+"\n  now:"+Map(bitmap)));
    }
    System.Threading.Thread.Sleep(4);
   }
   return new[]{baseline,minimum,96};
  }
 }
}
'@
function Wait-For([scriptblock]$Test,[string]$Description) {$timer=[Diagnostics.Stopwatch]::StartNew();while (-not (& $Test)) {if ($timer.ElapsedMilliseconds -gt 6000) {throw "Timed out: $Description. $script:detail"};Start-Sleep -Milliseconds 50}}
function Bounds([IntPtr]$h) {$r=New-Object DPDisplayTest+Rect;[void][DPDisplayTest]::GetWindowRect($h,[ref]$r);return $r}
function Width([IntPtr]$h) {$r=Bounds $h;return $r.Right-$r.Left}
function Height([IntPtr]$h) {$r=Bounds $h;return $r.Bottom-$r.Top}
function Scroll([IntPtr]$h,[int]$axis=1) {$s=New-Object DPDisplayTest+Scroll;$s.Size=28;$s.Mask=0x17;[void][DPDisplayTest]::GetScrollInfo($h,$axis,[ref]$s);return $s}
function Zoom([IntPtr]$h,[int]$steps) {$delta=($steps*120)-band 0xFFFF;[void][DPDisplayTest]::Send($h,0x20A,[IntPtr](($delta -shl 16)-bor 8),[IntPtr]::Zero)}
function Cell([IntPtr]$h) {$spacing=[DPDisplayTest]::Send($h,0x1033,[IntPtr]::Zero,[IntPtr]::Zero).ToInt64();return @(($spacing -band 0xFFFF),(($spacing -shr 16) -band 0xFFFF))}
# Cells fill the row and may be up to half wider than their minimum. The height only follows the zoom.
function Zoomed([IntPtr]$h,[int]$minimum,[double]$factor) {$cell=Cell $h;$script:detail="cell $($cell -join 'x'), height at 100 percent $script:cellHeight";return $cell[0] -ge $minimum*$factor -and $cell[0] -le $minimum*$factor*1.5 -and [Math]::Abs($cell[1]-$script:cellHeight*$factor) -le 3}
function State([IntPtr]$h) {
    $scroll=Scroll $h;$area=Bounds $h
    $selected=@();$index=-1;while (($index=[DPDisplayTest]::Send($h,0x100C,[IntPtr]$index,[IntPtr]2).ToInt32()) -ge 0) {$selected+=$index}
    return "selected [$($selected -join ',')], scroll $($scroll.Pos) of $($scroll.Min)-$($scroll.Max) page $($scroll.Page), list $($area.Right-$area.Left)x$($area.Bottom-$area.Top), cell $((Cell $h) -join 'x')"
}
function Capture([IntPtr]$h,[string]$name) {$r=Bounds $h;$b=New-Object Drawing.Bitmap ($r.Right-$r.Left),($r.Bottom-$r.Top);$g=[Drawing.Graphics]::FromImage($b);$dc=$g.GetHdc();try{[void][DPDisplayTest]::PrintWindow($h,$dc,2)}finally{$g.ReleaseHdc($dc)};$b.Save((Join-Path $run $name),[Drawing.Imaging.ImageFormat]::Png);$g.Dispose();$b.Dispose()}
$process=Start-Process -FilePath $Executable -ArgumentList @('--settings',('"'+$settings+'"'),'--smoke-test',('"'+$report+'"')) -WindowStyle Hidden -PassThru
$cursor=New-Object DPDisplayTest+Point;[void][DPDisplayTest]::GetCursorPos([ref]$cursor)
try {
    Wait-For {([DPDisplayTest]::Windows($process.Id)).ContainsKey('Display photos')} 'windows'
    $windows=[DPDisplayTest]::Windows($process.Id);$panel=$windows['Display icons'];$list=[DPDisplayTest]::GetDlgItem($panel,100)
    [void][DPDisplayTest]::ShowWindow($windows['DesktopPlus'],0)
    foreach ($name in @('Display icons','Display details','Display photos')) {[void][DPDisplayTest]::ShowWindow($windows[$name],4)}
    Wait-For {[DPDisplayTest]::Send($list,0x1004,[IntPtr]::Zero,[IntPtr]::Zero).ToInt32() -eq 30} 'shortcut listing'
    Known-Fault {Wait-For {
        Capture $panel 'icons-100.png'
        $bitmap=[Drawing.Bitmap]::FromFile((Join-Path $run 'icons-100.png'));$green=@(0,0);$red=@(0,0)
        try {foreach ($x in 20..195) {foreach ($y in 60..120) {$p=$bitmap.GetPixel($x,$y);if ($p.G -gt 150 -and $p.R -lt 70 -and $p.B -lt 120){$green[[int]($x -ge 110)]++};if ($p.R -gt 200 -and $p.G -lt 60 -and $p.B -lt 60){$red[[int]($x -ge 110)]++}}}
            # Coarse picture of the second icon, to tell a generic icon from an empty place.
            $picture=(60,68,76,84,92,100,108,116 | ForEach-Object {$y=$_;(110,118,126,134,142,150,158,166,174,182,190 | ForEach-Object {'{0:X6}' -f ($bitmap.GetPixel($_,$y).ToArgb() -band 0xFFFFFF)}) -join ' '}) -join "`n    "}finally{$bitmap.Dispose()}
        $script:detail="high resolution pixels $($green -join '/'), low resolution pixels $($red -join '/') (application/URL). URL icon:`n    $picture"
        $green[0] -gt 200 -and $green[1] -gt 200
    } 'high resolution application and URL shortcut icons'} 'internet shortcuts can show a wrong icon'
    $script:detail=''
    [void][DPDisplayTest]::SetWindowPos($panel,[IntPtr](-1),0,0,0,0,0x43)
    [void][DPDisplayTest]::SetForegroundWindow($panel)
    $hoverResults=@();$hoverErrors=@()
    foreach ($id in @(214,219,231)) {
        $button=[DPDisplayTest]::GetDlgItem($panel,$id)
        try {$samples=[DPDisplayTest]::HoverFrames($button,(Bounds $button),$false,(Join-Path $run "hover-button-$id-failure.png"))} catch {$hoverErrors+="Button ${id}: $($_.Exception.InnerException.Message)";continue}
        $hoverResults+=@{control=$id;baseline=$samples[0];minimum=$samples[1];frames=$samples[2]}
    }
    if ($hoverErrors.Count) {throw ($hoverErrors -join "`n")}
    # Pointing at the search button turns it into the search field, leaving turns it back.
    $searchButton=[DPDisplayTest]::GetDlgItem($panel,239);$searchField=[DPDisplayTest]::GetDlgItem($panel,102)
    foreach ($cycle in 1..3) {
        Wait-For {[DPDisplayTest]::IsWindowVisible($searchButton) -and -not [DPDisplayTest]::IsWindowVisible($searchField)} "search button at rest (cycle $cycle)"
        $button=Bounds $searchButton
        [void][DPDisplayTest]::SetCursorPos([int](($button.Left+$button.Right)/2),[int](($button.Top+$button.Bottom)/2))
        Wait-For {[DPDisplayTest]::IsWindowVisible($searchField) -and -not [DPDisplayTest]::IsWindowVisible($searchButton) -and (Width $searchField) -gt 100} "search field opens under the pointer (cycle $cycle)"
        [void][DPDisplayTest]::SetCursorPos(($button.Left-300),($button.Top+200))
    }
    Wait-For {[DPDisplayTest]::IsWindowVisible($searchButton)} 'search button after leaving'
    $area=Bounds $list;$area.Left+=20;$area.Top+=8;$area.Right=$area.Left+60;$area.Bottom=$area.Top+52
    $samples=[DPDisplayTest]::HoverFrames($list,$area,$true,(Join-Path $run 'hover-file-icon-failure.png'))
    $hoverResults+=@{control='file-icon';baseline=$samples[0];minimum=$samples[1];frames=$samples[2]}
    $hoverResults | ConvertTo-Json | Set-Content -LiteralPath (Join-Path $run 'hover-frames.json') -Encoding UTF8
    [void][DPDisplayTest]::SetWindowPos($panel,[IntPtr](-2),0,0,0,0,0x13)
    if ($HoverOnly) {
        Write-Host "Native hover passed: $(Join-Path $run 'hover-frames.json')"
        return
    }
    $grip=[DPDisplayTest]::GetDlgItem($panel,242)
    if ($grip -eq [IntPtr]::Zero) {throw 'Resize grip is missing'}
    $handle=Bounds $grip;$dragX=$handle.Left+10;$dragY=$handle.Top+10
    [void][DPDisplayTest]::SetCursorPos($dragX,$dragY)
    [void][DPDisplayTest]::Send($grip,0x201,[IntPtr]1,[IntPtr]::Zero)
    [void][DPDisplayTest]::SetCursorPos(($dragX+30),($dragY+20))
    [void][DPDisplayTest]::Send($grip,0x200,[IntPtr]1,[IntPtr]::Zero)
    [void][DPDisplayTest]::Send($grip,0x202,[IntPtr]::Zero,[IntPtr]::Zero)
    Wait-For {(Width $panel) -eq 450 -and (Height $panel) -eq 500} 'manual resize grip drag'
    [void][DPDisplayTest]::Send($grip,0x203,[IntPtr]1,[IntPtr]::Zero)
    Wait-For {(Width $panel) -lt 450} 'first double-click fits width'
    $fittedWidth=Width $panel
    Known-Fault {
        [void][DPDisplayTest]::Send($grip,0x203,[IntPtr]1,[IntPtr]::Zero)
        Wait-For {$script:detail="width $fittedWidth, then $(Width $panel); height $(Height $panel)";(Height $panel) -gt 500} 'second double-click fits height'
        if ((Width $panel) -ne $fittedWidth) {throw 'Repeated fit changed the already fitted width'}
    } 'every further double-click can correct the width by a pixel, so the height is never fitted'
    if ((Height $panel) -le 500) {
        [void][DPDisplayTest]::SetWindowPos($panel,[IntPtr]::Zero,0,0,(Width $panel),900,0x16)
    }
    $script:detail=''
    Capture $panel 'fit-content.png'
    $script:cellHeight=(Cell $list)[1]
    Zoom $list 100
    Wait-For {Zoomed $list 100 2} '200 percent icon zoom'
    $script:detail=''
    Start-Sleep -Milliseconds 300
    Capture $panel 'icons-200.png'
    $middle=[int]((Cell $list)[0]/2)
    # At 200 percent the name is drawn from 102 to 182. Record which heights select
    # the item; the middle of both lines must.
    $selecting=@(foreach ($y in 106,114,122,130,138,146,154,162,170,178) {
        foreach ($click in 214,$y) {
            [void][DPDisplayTest]::PostMessage($list,0x201,[IntPtr]1,[IntPtr](($click -shl 16)-bor $middle))
            [void][DPDisplayTest]::PostMessage($list,0x202,[IntPtr]::Zero,[IntPtr](($click -shl 16)-bor $middle))
            Start-Sleep -Milliseconds 60
        }
        if ([DPDisplayTest]::Send($list,0x100C,[IntPtr](-1),[IntPtr]2).ToInt32() -eq 0) {$y}
    })
    Write-Host "  name selects its item at: $($selecting -join ', '); $(State $list)"
    foreach ($y in 122,162) {if ($selecting -notcontains $y) {throw "Text line at $y does not select its item"}}
    $before=(Scroll $list).Pos
    [void][DPDisplayTest]::Send($list,0x20A,[IntPtr](0xFF880000L),[IntPtr]::Zero)
    Wait-For {$script:detail="from $before, $(State $list)";(Scroll $list).Pos -gt $before} 'ordinary mouse wheel scrolls'
    [void][DPDisplayTest]::SetWindowPos($panel,[IntPtr](-1),0,0,0,0,0x43);[void][DPDisplayTest]::SetForegroundWindow($panel)
    $bar=New-Object DPDisplayTest+Bar;$bar.Size=[Runtime.InteropServices.Marshal]::SizeOf($bar)
    [void][DPDisplayTest]::GetScrollBarInfo($list,-5,[ref]$bar)
    $x=[int](($bar.Area.Left+$bar.Area.Right)/2);$y=$bar.Area.Top+[int](($bar.ThumbTop+$bar.ThumbBottom)/2)
    [void][DPDisplayTest]::SetCursorPos($x,$y);[void][DPDisplayTest]::Send($list,0xA1,[IntPtr]7,[IntPtr](($y -shl 16)-bor $x))
    $before=(Scroll $list).Pos
    [void][DPDisplayTest]::SetCursorPos($x,$bar.Area.Bottom-20);[void][DPDisplayTest]::Send($list,0x200,[IntPtr]1,[IntPtr]::Zero)
    [void][DPDisplayTest]::Send($list,0x202,[IntPtr]::Zero,[IntPtr]::Zero)
    Wait-For {$script:detail="from $before, $(State $list)";(Scroll $list).Pos -gt $before} 'scrollbar thumb drag'
    $script:detail=''
    Capture $panel 'scrollbar.png'
    Zoom $list -100
    Wait-For {Zoomed $list 100 0.7} '70 percent zoom lower limit'
    $script:detail=''
    Zoom $list 100
    $detailsList=[DPDisplayTest]::GetDlgItem($windows['Display details'],100)
    $baseWidth=[DPDisplayTest]::Send($detailsList,0x101D,[IntPtr]::Zero,[IntPtr]::Zero).ToInt32()
    Zoom $detailsList 20
    Wait-For {[DPDisplayTest]::Send($detailsList,0x101D,[IntPtr]::Zero,[IntPtr]::Zero).ToInt32() -eq 2*$baseWidth} 'details zoom scales column layout'
    $photosList=[DPDisplayTest]::GetDlgItem($windows['Display photos'],100);$script:cellHeight=(Cell $photosList)[1];Zoom $photosList 20
    Wait-For {Zoomed $photosList 216 2} 'photo zoom'
    $script:detail=''
    Start-Sleep -Milliseconds 400
    Capture $windows['Display details'] 'details-200.png';Capture $windows['Display photos'] 'photos-200.png'
    [void][DPDisplayTest]::Send($windows['DesktopPlus'],0x113,[IntPtr]1,[IntPtr]::Zero)
    Wait-For {(Get-Content $settings -Raw | ConvertFrom-Json).Windows[0].Zoom -eq 2.0} 'persisted panel zoom'
    [void][DPDisplayTest]::PostMessage($windows['DesktopPlus'],0x113,[IntPtr]3,[IntPtr]::Zero)
    if (-not $process.WaitForExit(10000)) {throw 'Smoke shutdown timed out'}
    $result=Get-Content $report -Raw | ConvertFrom-Json
    if ($result.errors.Count -or $result.text_renderer -ne 'DirectWrite') {throw 'Native rendering error'}
    if ($result.active_animations -ne 0) {throw 'Visible rows and scrollbar animations did not settle'}
    if (($result.panels | Where-Object title -eq 'Display icons').image_pixels -ne 96 -or ($result.panels | Where-Object title -eq 'Display photos').image_pixels -ne 384) {throw 'Images did not request the physical zoom resolution'}
    Write-Host "Native display passed: $report"
} finally {
    [void][DPDisplayTest]::SetCursorPos($cursor.X,$cursor.Y)
    if (-not $process.HasExited) {Stop-Process -Id $process.Id -Force}
    $process.Dispose()
}
