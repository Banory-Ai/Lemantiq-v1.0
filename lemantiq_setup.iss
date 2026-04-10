[Setup]
AppName=Lemantiq
AppVersion=1.0.0
AppPublisher=Lemantiq Project
AppPublisherURL=https://lemantiq.com/
DefaultDirName={autopf}\Lemantiq
DefaultGroupName=Lemantiq
OutputDir=Output
OutputBaseFilename=Lemantiq_Setup_v1.0.0
SetupIconFile=assets\lemantiq.ico
Compression=lzma2/ultra64
SolidCompression=yes
ArchitecturesAllowed=x64
ArchitecturesInstallIn64BitMode=x64
PrivilegesRequired=lowest

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
; Main compiled executable
Source: "target\release\lemantiq-gui.exe"; DestDir: "{app}"; Flags: ignoreversion
; All supporting DLLs (pdfium.dll, DirectML.dll, etc.)
Source: "target\release\*.dll"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist

[Icons]
Name: "{group}\Lemantiq"; Filename: "{app}\lemantiq-gui.exe"; IconFilename: "{app}\lemantiq-gui.exe"
Name: "{group}\{cm:UninstallProgram,Lemantiq}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\Lemantiq"; Filename: "{app}\lemantiq-gui.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\lemantiq-gui.exe"; Description: "{cm:LaunchProgram,Lemantiq}"; Flags: nowait postinstall skipifsilent
