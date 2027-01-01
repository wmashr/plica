#define AppVersion "1.1.9"
[Setup]
AppId=com.wmashr.plica
AppName=Plica
AppVersion={#AppVersion}
AppPublisher=wmashr
AppPublisherURL=https://wmashr.github.io/plica/
AppSupportURL=https://github.com/wmashr/plica/issues
DefaultDirName={localappdata}\Programs\Plica
DefaultGroupName=Plica
DisableProgramGroupPage=yes
DisableDirPage=no
DisableWelcomePage=no
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
WizardStyle=modern
SetupIconFile=..\..\apps\desktop\src-tauri\icons\icon.ico
UninstallDisplayIcon={app}\Plica.exe
OutputDir=..\..
OutputBaseFilename=Plica-Setup
Compression=lzma2
SolidCompression=yes
ChangesAssociations=yes
VersionInfoVersion={#AppVersion}.0
CloseApplications=yes
RestartApplications=no

[Messages]
WelcomeLabel1=Welcome to Plica
WelcomeLabel2=Read PDFs in a small native window or open Studio to edit and organize pages.%n%nSetup installs Plica for your Windows account. Compact and Studio use Microsoft Edge WebView2.%n%nMade by wmashr, based on Paperbat by Vijay Brara and contributors.
FinishedHeadingLabel=Plica is ready
FinishedLabel=Open a PDF to start reading in Mini. Press Esc for Studio or F3 for Compact.

[Tasks]
Name: "desktopicon"; Description: "Create a &desktop shortcut"; GroupDescription: "Shortcuts"
Name: "studioicon"; Description: "Add a separate &Studio shortcut to Start"; GroupDescription: "Shortcuts"; Flags: unchecked
Name: "openwith"; Description: "Show Plica in the PDF &Open with menu"; GroupDescription: "PDF files"

[Files]
Source: "..\..\Plica.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}"; DestName: "Paperbat-LICENSE.txt"; Flags: ignoreversion

[Icons]
Name: "{userprograms}\Plica"; Filename: "{app}\Plica.exe"
Name: "{userdesktop}\Plica"; Filename: "{app}\Plica.exe"; Tasks: desktopicon
Name: "{userprograms}\Plica Studio"; Filename: "{app}\Plica.exe"; Parameters: "--studio"; Tasks: studioicon

[Registry]
Root: HKCU; Subkey: "Software\Classes\Plica.Reader"; ValueType: string; ValueData: "Plica PDF Document"; Flags: uninsdeletekey; Tasks: openwith
Root: HKCU; Subkey: "Software\Classes\Plica.Reader\DefaultIcon"; ValueType: string; ValueData: """{app}\Plica.exe"",0"; Tasks: openwith
Root: HKCU; Subkey: "Software\Classes\Plica.Reader\shell\open\command"; ValueType: string; ValueData: """{app}\Plica.exe"" ""%1"""; Tasks: openwith
Root: HKCU; Subkey: "Software\Classes\.pdf\OpenWithProgids"; ValueType: string; ValueName: "Plica.Reader"; ValueData: ""; Flags: uninsdeletevalue; Tasks: openwith

[Run]
Filename: "{app}\Plica.exe"; Description: "Launch Plica"; Flags: nowait postinstall skipifsilent
