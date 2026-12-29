; One file that installs SONIQ with its whole sound library, for the current user, without administrator rights.
#define Version GetEnv('SONIQ_VERSION')
[Setup]
AppId={{5B0C3F57-7C0E-4B7E-9C55-3A6C1F0D50A1}
AppName=SONIQ
AppVersion={#Version}
AppVerName=SONIQ {#Version}
AppPublisher=SONIQ
AppPublisherURL=https://github.com/MeivinBemiktzat/SONIQ
VersionInfoVersion={#Version}
PrivilegesRequired=lowest
DefaultDirName={autopf}\SONIQ
DisableProgramGroupPage=yes
DisableDirPage=no
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
OutputDir=..\out
OutputBaseFilename=SONIQ-Setup-{#Version}
SetupIconFile=..\host\icon.ico
UninstallDisplayIcon={app}\soniq.exe
UninstallDisplayName=SONIQ
WizardStyle=modern
WizardSmallImageFile=..\branding\setup.bmp
Compression=lzma2/fast
SolidCompression=no
CloseApplications=force
[Languages]
Name: "he"; MessagesFile: "compiler:Languages\Hebrew.isl"
[Tasks]
Name: "desktop"; Description: "{cm:CreateDesktopIcon}"
[InstallDelete]
; a newer library replaces the previous one completely
Type: filesandordirs; Name: "{app}\library"
[Files]
Source: "..\target\release\soniq.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\library\i\*.opus"; DestDir: "{app}\library\i"; Flags: recursesubdirs ignoreversion nocompression
Source: "..\library\s\*.opus"; DestDir: "{app}\library\s"; Flags: recursesubdirs ignoreversion nocompression
Source: "..\library\CREDITS.md"; DestDir: "{app}\library"; Flags: ignoreversion
[Icons]
Name: "{autoprograms}\SONIQ"; Filename: "{app}\soniq.exe"
Name: "{autodesktop}\SONIQ"; Filename: "{app}\soniq.exe"; Tasks: desktop
[Run]
Filename: "{app}\soniq.exe"; Description: "{cm:LaunchProgram,SONIQ}"; Flags: nowait postinstall skipifsilent
[UninstallRun]
Filename: "{sys}\taskkill.exe"; Parameters: "/f /im soniq.exe"; Flags: runhidden; RunOnceId: "stop"
