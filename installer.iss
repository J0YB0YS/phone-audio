; Phone Audio installer. Installs for this user, no admin needed.
#ifndef AppVer
  #define AppVer "1.0.0"
#endif

[Setup]
AppId={{B5E2C7A1-4D3F-4B8E-9A61-7F0C2D9E5B34}
AppName=Phone Audio
AppVersion={#AppVer}
AppVerName=Phone Audio {#AppVer}
AppPublisher=Hooman
DefaultDirName={localappdata}\Programs\Phone Audio
DisableDirPage=yes
DisableProgramGroupPage=yes
DisableReadyPage=yes
PrivilegesRequired=lowest
OutputDir=dist
OutputBaseFilename=PhoneAudio-Setup
SetupIconFile=icons\icon.ico
UninstallDisplayIcon={app}\Phone Audio.exe
UninstallDisplayName=Phone Audio
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
CloseApplications=no

[Tasks]
Name: "desktopicon"; Description: "Add a desktop icon"; GroupDescription: "Shortcuts:"

[Files]
Source: "stage\Phone Audio.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Phone Audio"; Filename: "{app}\Phone Audio.exe"; AppUserModelID: "dev.hooman.phoneaudio"
Name: "{autodesktop}\Phone Audio"; Filename: "{app}\Phone Audio.exe"; Tasks: desktopicon; AppUserModelID: "dev.hooman.phoneaudio"

[Run]
Filename: "{app}\Phone Audio.exe"; Description: "Open Phone Audio"; Flags: nowait postinstall

[UninstallDelete]
Type: filesandordirs; Name: "{app}"

[Code]
procedure CloseApp();
var R: Integer;
begin
  Exec(ExpandConstant('{sys}\taskkill.exe'), '/F /IM "Phone Audio.exe"', '', SW_HIDE, ewWaitUntilTerminated, R);
  Sleep(500);
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  CloseApp();
  Result := '';
end;

function InitializeUninstall(): Boolean;
begin
  CloseApp();
  RegDeleteValue(HKEY_CURRENT_USER, 'Software\Microsoft\Windows\CurrentVersion\Run', 'Phone Audio');
  Result := True;
end;
