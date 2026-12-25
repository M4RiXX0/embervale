[Setup]
AppId=Embervale.Desktop
AppName=Embervale
AppVersion={#GameVersion}
DefaultDirName={localappdata}\Programs\Embervale
DisableDirPage=yes
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
SetupIconFile=embervale.ico
UninstallDisplayIcon={app}\embervale.ico
Compression=lzma2/fast
SolidCompression=yes
WizardStyle=modern

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "polish"; MessagesFile: "compiler:Languages\Polish.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; Flags: unchecked

[Files]
Source: "{#Bundle}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs
Source: "embervale.ico"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{userprograms}\Embervale"; Filename: "{app}\embervale.exe"; IconFilename: "{app}\embervale.ico"; WorkingDir: "{app}"
Name: "{userdesktop}\Embervale"; Filename: "{app}\embervale.exe"; IconFilename: "{app}\embervale.ico"; WorkingDir: "{app}"; Tasks: desktopicon