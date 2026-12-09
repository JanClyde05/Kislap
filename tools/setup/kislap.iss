; The installer of Kislap: one Setup.exe that puts the program in the user's own programs
; folder, without asking for an administrator, with a shortcut in the Start menu and, if
; wanted, on the desktop; it makes .kislap files open with Kislap, and it can be removed
; from Settings like any other program. Made by tools\make_setup.ps1 with Inno Setup 6.

; What is packed is said by tools\make_setup.ps1: its version, the program itself and the
; name of the installer. Without that, it is the program in target\release.
#ifndef AppVersion
  #define AppVersion "0.1.12"
#endif
#ifndef Program
  #define Program "..\..\target\release\kislap.exe"
#endif
#ifndef OutputName
  #define OutputName "Kislap-Setup"
#endif

[Setup]
AppId={{B6F0C7E2-5B0E-4E6B-9C55-4B49534C4150}
AppName=Kislap
AppVersion={#AppVersion}
AppVerName=Kislap {#AppVersion}
AppPublisher=Jan Clyde Talosig
AppPublisherURL=https://www.facebook.com/profile.php?id=61586341401672
AppCopyright=Copyright (C) 2026 Jan Clyde Talosig
VersionInfoVersion={#AppVersion}.0
VersionInfoDescription=Kislap: a live circuit lab
DefaultDirName={autopf}\Kislap
DisableProgramGroupPage=yes
DisableDirPage=auto
PrivilegesRequired=lowest
OutputDir=..\..\dist\setup
OutputBaseFilename={#OutputName}
SetupIconFile=..\..\assets\logo\kislap.ico
UninstallDisplayIcon={app}\kislap.exe
UninstallDisplayName=Kislap
WizardStyle=modern
WizardImageFile=wizard.bmp
WizardSmallImageFile=wizard-small.bmp
Compression=lzma2/max
SolidCompression=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
ChangesAssociations=yes

[Messages]
WelcomeLabel2=This puts Kislap, a live circuit lab, on your computer.%n%nIt was created by Jan Clyde Talosig for the students of JIECEP - CSU. It needs no administrator and no internet, and it costs nothing.

[Tasks]
Name: "desktopicon"; Description: "Put Kislap on the desktop"; GroupDescription: "Shortcuts:"

[Files]
Source: "{#Program}"; DestDir: "{app}"; DestName: "kislap.exe"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Kislap"; Filename: "{app}\kislap.exe"; Comment: "A live circuit lab"
Name: "{autodesktop}\Kislap"; Filename: "{app}\kislap.exe"; Comment: "A live circuit lab"; Tasks: desktopicon

[Registry]
Root: HKA; Subkey: "Software\Classes\.kislap"; ValueType: string; ValueData: "Kislap.Circuit"; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Kislap.Circuit"; ValueType: string; ValueData: "Kislap circuit"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\Kislap.Circuit\DefaultIcon"; ValueType: string; ValueData: "{app}\kislap.exe,0"
Root: HKA; Subkey: "Software\Classes\Kislap.Circuit\shell\open\command"; ValueType: string; ValueData: """{app}\kislap.exe"" ""%1"""

[Run]
Filename: "{app}\kislap.exe"; Description: "Open Kislap now"; Flags: nowait postinstall skipifsilent
