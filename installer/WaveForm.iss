; WaveForm: the app, its engine, the program that times lyrics and their own ffmpeg, installed for the current
; user (no administrator rights), so the app can update itself silently and the engine can write
; its settings, looks and videos beside itself.
#define AppName "WaveForm"
#define ExeName "WaveForm.exe"
#ifndef AppVersion
#define AppVersion "0.0.0.0"
#endif
#ifndef SourceDir
#define SourceDir "..\ui\target\publish\WaveForm"
#endif
#ifndef OutputDir
#define OutputDir "..\artifacts"
#endif

[Setup]
AppId={{CDB32D2B-8009-4F78-81FF-B4CC48F9D486}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher=StaticTrapeze
AppPublisherURL=https://github.com/rockenrooster/WaveForm
DefaultDirName={localappdata}\Programs\{#AppName}
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
OutputDir={#OutputDir}
OutputBaseFilename=WaveForm-Setup
SetupIconFile=..\ui\assets\WaveForm.ico
UninstallDisplayIcon={app}\{#ExeName}
LicenseFile=..\LICENSE
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
CloseApplications=yes
; python.exe: the engine of the versions before this one, which an update may find at work.
CloseApplicationsFilter={#ExeName},waveform-engine.exe,waveform-speech.exe,python.exe,ffmpeg.exe
RestartApplications=no
VersionInfoVersion={#AppVersion}
VersionInfoCompany=StaticTrapeze
VersionInfoDescription={#AppName} Setup
VersionInfoProductName={#AppName}
VersionInfoProductVersion={#AppVersion}

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; GroupDescription: "Additional icons:"; Flags: checkedonce

[InstallDelete]
; The program's own folders are replaced whole, so a file a new version no longer has (a retired
; scene, an old package) cannot linger. user.json, looks.json, state.json and output\ are the
; owner's and are never touched.
Type: filesandordirs; Name: "{app}\shaders"
Type: filesandordirs; Name: "{app}\runtime"
; What the Python engine of earlier versions had: itself, and its analyses and covers (caches: made again when needed).
Type: filesandordirs; Name: "{app}\stviz"
Type: files; Name: "{app}\requirements.txt"
Type: filesandordirs; Name: "{app}\.cache\analysis"
Type: filesandordirs; Name: "{app}\.cache\covers"

[Files]
Source: "{#SourceDir}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{autoprograms}\{#AppName}"; Filename: "{app}\{#ExeName}"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#ExeName}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#ExeName}"; Description: "Launch {#AppName}"; Flags: nowait postinstall skipifsilent
Filename: "{app}\{#ExeName}"; Flags: nowait skipifnotsilent

[UninstallDelete]
; What the engine wrote that is not the owner's: its caches.
Type: filesandordirs; Name: "{app}\runtime"
Type: filesandordirs; Name: "{app}\.cache"
