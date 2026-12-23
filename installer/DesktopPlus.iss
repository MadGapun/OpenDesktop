; Visible name of this edition. Folders and file names keep the original name,
; so this setup replaces an installation of the original and can be replaced by it.
#define MyAppName "DesktopPlus M"
#define MyFileName "DesktopPlus"
#define MyAppExeName "DesktopPlus.exe"

#ifndef MyAppVersion
  #define MyAppVersion "1.0.0"
#endif

#ifndef MyPublishDir
  #define MyPublishDir "..\\artifacts\\publish\\win-x64"
#endif

#ifndef MyOutputDir
  #define MyOutputDir "..\\artifacts\\installer"
#endif

[Setup]
AppId={{9797F778-02C2-472B-AED5-9480B6DC93AE}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
DefaultDirName={localappdata}\Programs\{#MyFileName}
UsePreviousAppDir=no
DefaultGroupName={#MyFileName}
UninstallDisplayIcon={app}\{#MyAppExeName}
OutputDir={#MyOutputDir}
OutputBaseFilename={#MyFileName}-Setup-{#MyAppVersion}
Compression=lzma
SolidCompression=yes
WizardStyle=modern
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
; The program is started again by an entry under [Run].
RestartApplications=no

[Languages]
Name: "german"; MessagesFile: "compiler:Languages\German.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[CustomMessages]
german.UninstallRestoreBackup=Es sind Backups von DesktopPlus M vorhanden. Möchten Sie vor der Deinstallation ein Backup wiederherstellen?%n%nSie können anschließend ein Backup auswählen. Einstellungen und gesicherte Desktop-Elemente werden wiederhergestellt; danach wird DesktopPlus M deinstalliert. Die Backup-Archive bleiben erhalten.%n%nJa: Backup auswählen und wiederherstellen%nNein: Ohne Wiederherstellung deinstallieren%nAbbrechen: Deinstallation abbrechen
english.UninstallRestoreBackup=DesktopPlus M backups are available. Would you like to restore a backup before uninstalling?%n%nYou can choose a backup next. Settings and backed-up desktop items will be restored, then DesktopPlus M will be uninstalled. Backup archives will be kept.%n%nYes: Choose and restore a backup%nNo: Uninstall without restoring%nCancel: Cancel uninstall
german.UninstallItemsKept=Einige Symbole konnten nicht auf den Desktop zurückgelegt werden. Sie liegen weiterhin im Speicherort von DesktopPlus M, normalerweise hier:%n%n%1
english.UninstallItemsKept=Some icons could not be returned to the desktop. They are still in the storage location of DesktopPlus M, usually here:%n%n%1
german.UninstallRestoreFailed=Die Wiederherstellung konnte nicht abgeschlossen werden. Die Deinstallation wurde abgebrochen. Ihre Backups bleiben erhalten.
english.UninstallRestoreFailed=The restore could not be completed. Uninstall has been cancelled. Your backups are kept.
german.UninstallRestoreAppRunning=Bitte beenden Sie DesktopPlus M vollständig (auch im Infobereich) und starten Sie die Deinstallation erneut, um ein Backup wiederherzustellen.
english.UninstallRestoreAppRunning=Please exit DesktopPlus M completely (including the system tray) and start uninstall again to restore a backup.

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#MyPublishDir}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[InstallDelete]
; Shortcuts of the original would otherwise remain beside the new ones.
Type: files; Name: "{group}\{#MyFileName}.lnk"
Type: files; Name: "{group}\{cm:UninstallProgram,{#MyFileName}}.lnk"
Type: files; Name: "{autodesktop}\{#MyFileName}.lnk"; Tasks: desktopicon

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"
Name: "{group}\{cm:UninstallProgram,{#MyAppName}}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent
Filename: "{app}\{#MyAppExeName}"; Parameters: "--startup"; Flags: nowait skipifnotsilent; Check: WasRunning

[Code]
const
  StartupRunRegistryKey = 'Software\Microsoft\Windows\CurrentVersion\Run';
  StartupApprovedRunRegistryKey = 'Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run';
  StartupRunRegistryValue = 'DesktopPlus';
  StartupTaskName = 'DesktopPlus Startup';
  SettingsFileName = 'DesktopPlus_Settings.json';
  RunningMutex = 'Local\DesktopPlus.Native';
  WindowClass = 'DesktopPlus.Rust.Window';
  WM_COMMAND = $0111;
  ExitCommand = 204;

var
  StartupEntryExistsBeforeInstall: Boolean;
  StartupShouldBeEnabledAfterInstall: Boolean;
  ProgramWasRunning: Boolean;

function WasRunning(): Boolean;
begin
  Result := ProgramWasRunning;
end;

{ Sends the same command as "Exit" in the tray menu. Versions up to 2.3.101 only
  hide when they are asked to close, so Setup could not replace them. }
function CloseProgram(): Boolean;
var
  Window: HWND;
  Attempt: Integer;
begin
  Result := not CheckForMutexes(RunningMutex);
  if Result then Exit;
  Window := FindWindowByClassName(WindowClass);
  if Window <> 0 then PostMessage(Window, WM_COMMAND, ExitCommand, 0);
  for Attempt := 1 to 60 do
  begin
    Sleep(250);
    if not CheckForMutexes(RunningMutex) then
    begin
      { The process ends shortly after it has released its lock. }
      Sleep(500);
      Result := True;
      Exit;
    end;
  end;
  Log('The program did not end by itself.');
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  Result := '';
  ProgramWasRunning := CheckForMutexes(RunningMutex);
  { If a dialog is open there, Windows asks next, and Setup reports the rest. }
  CloseProgram();
end;

function HasStartupTask(): Boolean;
var
  Scheduler, Folder, Task: Variant;
begin
  Result := False;
  try
    Scheduler := CreateOleObject('Schedule.Service');
    Scheduler.Connect();
    Folder := Scheduler.GetFolder('\');
    Task := Folder.GetTask(StartupTaskName);
    Result := Task.Enabled;
  except
    Log('No accessible DesktopPlus startup task.');
  end;
end;

procedure ConfigureStartup(Enabled: Boolean);
var
  Arguments: string;
  ResultCode: Integer;
begin
  Arguments := '--configure-startup disable';
  if Enabled then Arguments := '--configure-startup enable';
  if not Exec(ExpandConstant('{app}\{#MyAppExeName}'), Arguments,
    ExpandConstant('{app}'), SW_HIDE, ewWaitUntilTerminated, ResultCode) then
    RaiseException('Could not run DesktopPlus startup configuration.');
  if ResultCode <> 0 then
    RaiseException('Could not update the DesktopPlus startup task.');
end;

function NormalizeSettingsJson(Input: string): string;
begin
  Result := Lowercase(Input);
  StringChangeEx(Result, ' ', '', True);
  StringChangeEx(Result, #9, '', True);
  StringChangeEx(Result, #13, '', True);
  StringChangeEx(Result, #10, '', True);
end;

function TryReadStartWithWindowsFromSettings(var StartWithWindowsEnabled: Boolean): Boolean;
var
  SettingsPath: string;
  JsonText: AnsiString;
  Normalized: string;
begin
  Result := False;
  StartWithWindowsEnabled := False;
  SettingsPath := ExpandConstant('{userappdata}') + '\' + SettingsFileName;
  if FileExists(ExpandConstant('{userappdata}\DesktopPlus\Native\settings.json')) then
  begin
    SettingsPath := ExpandConstant('{userappdata}\DesktopPlus\Native\settings.json');
  end;

  if not FileExists(SettingsPath) then
  begin
    Exit;
  end;

  if not LoadStringFromFile(SettingsPath, JsonText) then
  begin
    Exit;
  end;

  Normalized := NormalizeSettingsJson(string(JsonText));
  if Pos('"startwithwindows":true', Normalized) > 0 then
  begin
    StartWithWindowsEnabled := True;
    Result := True;
    Exit;
  end;

  if Pos('"startwithwindows":false', Normalized) > 0 then
  begin
    StartWithWindowsEnabled := False;
    Result := True;
    Exit;
  end;
end;

function InitializeSetup(): Boolean;
var
  ExistingStartupValue: string;
  SettingsStartupEnabled: Boolean;
  HasSettingsValue: Boolean;
begin
  StartupEntryExistsBeforeInstall := RegQueryStringValue(
    HKEY_CURRENT_USER,
    StartupRunRegistryKey,
    StartupRunRegistryValue,
    ExistingStartupValue
  ) and (Trim(ExistingStartupValue) <> '');

  HasSettingsValue := TryReadStartWithWindowsFromSettings(SettingsStartupEnabled);
  if HasSettingsValue then
  begin
    StartupShouldBeEnabledAfterInstall := SettingsStartupEnabled;
  end
  else
  begin
    StartupShouldBeEnabledAfterInstall := StartupEntryExistsBeforeInstall or HasStartupTask();
  end;

  Result := True;
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssPostInstall then
  begin
    ConfigureStartup(StartupShouldBeEnabledAfterInstall);
  end;
end;

function HasUninstallBackups(): Boolean;
var
  FindRec: TFindRec;
begin
  Result := False;
  if FindFirst(ExpandConstant('{localappdata}\DesktopPlus\Native\Backups\*.json'), FindRec) then
  begin
    try
      repeat
        if (FindRec.Attributes and FILE_ATTRIBUTE_DIRECTORY) = 0 then
        begin
          Result := True;
          Exit;
        end;
      until not FindNext(FindRec);
    finally
      FindClose(FindRec);
    end;
  end;
  if FindFirst(ExpandConstant('{localappdata}\DesktopPlus\Backups\DesktopPlus-backup-*.zip'), FindRec) then
  begin
    try
      repeat
        if (FindRec.Attributes and FILE_ATTRIBUTE_DIRECTORY) = 0 then
        begin
          Result := True;
          Exit;
        end;
      until not FindNext(FindRec);
    finally
      FindClose(FindRec);
    end;
  end;
end;

procedure OfferUninstallBackupRestore();
var
  Choice: Integer;
  ResultCode: Integer;
begin
  if UninstallSilent or not HasUninstallBackups() then
  begin
    Exit;
  end;

  Choice := MsgBox(CustomMessage('UninstallRestoreBackup'), mbConfirmation, MB_YESNOCANCEL);
  if Choice = IDCANCEL then
  begin
    Abort;
  end;
  if Choice <> IDYES then
  begin
    Exit;
  end;

  if not Exec(ExpandConstant('{app}\{#MyAppExeName}'),
    '--restore-before-uninstall --language=' + ActiveLanguage(),
    ExpandConstant('{app}'), SW_SHOWNORMAL, ewWaitUntilTerminated, ResultCode) then
  begin
    MsgBox(CustomMessage('UninstallRestoreFailed'), mbError, MB_OK);
    Abort;
  end;
  if ResultCode = 3 then
  begin
    MsgBox(CustomMessage('UninstallRestoreAppRunning'), mbInformation, MB_OK);
    Abort;
  end;
  if ResultCode <> 0 then
  begin
    if ResultCode <> 2 then
    begin
      MsgBox(CustomMessage('UninstallRestoreFailed'), mbError, MB_OK);
    end;
    Abort;
  end;
end;

{ Icons that were dragged into a list lie in the storage folder of the program. }
procedure ReturnDesktopItems();
var
  ResultCode: Integer;
  Folder: String;
begin
  if not Exec(ExpandConstant('{app}\{#MyAppExeName}'), '--configure-startup return-desktop-items',
    ExpandConstant('{app}'), SW_HIDE, ewWaitUntilTerminated, ResultCode) then
  begin
    ResultCode := 1;
  end;
  { An earlier version of the program does not know the command and returns 1. }
  Folder := ExpandConstant('{localappdata}\DesktopPlus\AutoSortStorage\.DesktopItems');
  if (ResultCode <> 0) and ((ResultCode <> 1) or DirExists(Folder)) and not UninstallSilent then
  begin
    MsgBox(FmtMessage(CustomMessage('UninstallItemsKept'), [Folder]), mbInformation, MB_OK);
  end;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usUninstall then
  begin
    CloseProgram();
    OfferUninstallBackupRestore();
    ReturnDesktopItems();
    ConfigureStartup(False);
  end;
  if CurUninstallStep = usPostUninstall then
  begin
    RegDeleteValue(HKEY_CURRENT_USER, StartupRunRegistryKey, StartupRunRegistryValue);
    RegDeleteValue(HKEY_CURRENT_USER, StartupApprovedRunRegistryKey, StartupRunRegistryValue);
  end;
end;
