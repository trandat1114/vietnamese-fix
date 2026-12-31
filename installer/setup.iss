; Built by scripts\package.ps1, which passes Version.
#define Exe "vietnamese-fix.exe"

[Setup]
AppId={{6E0B8B0D-5C1B-4B55-9E57-3F6C1C0F9A21}
AppName=VietnameseFix
AppVersion={#Version}
AppVerName=VietnameseFix {#Version}
AppPublisher=Trần Phú Đạt
VersionInfoVersion={#Version}
DefaultDirName={localappdata}\Programs\VietnameseFix
; For this user only, so no administrator rights are needed.
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
DisableProgramGroupPage=yes
DisableDirPage=yes
CloseApplications=no
SetupIconFile=icon.ico
UninstallDisplayIcon={app}\icon.ico
WizardStyle=modern
Compression=lzma2
SolidCompression=yes
OutputDir=..\target\installer
OutputBaseFilename=VietnameseFix-{#Version}-setup

[Tasks]
; An update leaves the choice made in the tray menu alone.
Name: startup; Description: "Khởi động cùng Windows"; GroupDescription: "Tùy chọn:"; Check: FirstInstall

[Files]
Source: "..\target\release\{#Exe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "icon.ico"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\VietnameseFix"; Filename: "{app}\{#Exe}"; IconFilename: "{app}\icon.ico"

[Registry]
; The same value that the tray menu writes.
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "VietnameseFix"; ValueData: """{app}\{#Exe}"""; Tasks: startup
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "VietnameseFix"; Flags: uninsdeletevalue dontcreatekey

[Run]
Filename: "{app}\{#Exe}"; Description: "Chạy VietnameseFix"; Flags: nowait postinstall

[UninstallRun]
Filename: "{app}\{#Exe}"; Parameters: "--quit"; RunOnceId: "quit"

[Code]
var
  IsFirst: Boolean;

function InitializeSetup: Boolean;
begin
  IsFirst := not RegKeyExists(HKCU,
    'Software\Microsoft\Windows\CurrentVersion\Uninstall\{6E0B8B0D-5C1B-4B55-9E57-3F6C1C0F9A21}_is1');
  Result := True;
end;

function FirstInstall: Boolean;
begin
  Result := IsFirst;
end;

{ Closes a running copy, wherever it was started from, so that its file can be replaced. }
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Code: Integer;
begin
  ExtractTemporaryFile('{#Exe}');
  Exec(ExpandConstant('{tmp}\{#Exe}'), '--quit', '', SW_HIDE, ewWaitUntilTerminated, Code);
  Result := '';
end;
