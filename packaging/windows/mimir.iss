; YggChat per-user installer (Inno Setup 6). Built by .github/workflows/release.yml:
;   ISCC /DVersion=1.0.0 /DTag=v1.0.0 /DSourceDir=<dir with yggchat-desktop.exe, ffmpeg.exe, licenses> packaging\windows\mimir.iss
; The mimir:// keys and the AppUserModelID match what src/platform/mod.rs writes at runtime; uninstall removes them.
; The user's data dir is not touched.
#ifndef Version
  #define Version "0.0.0"
#endif
#ifndef Tag
  #define Tag "v" + Version
#endif
#ifndef SourceDir
  #define SourceDir "..\..\dist\yggchat-desktop"
#endif

[Setup]
AppId=YggChat.Desktop
AppName=YggChat
AppVersion={#Version}
AppPublisher=b-r-a-v-e-o-n-e
AppPublisherURL=https://github.com/b-r-a-v-e-o-n-e/yggchat-desktop
VersionInfoVersion={#Version}
PrivilegesRequired=lowest
DefaultDirName={userpf}\YggChat
DisableProgramGroupPage=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
SetupIconFile=mimir.ico
UninstallDisplayIcon={app}\mimir.ico
UninstallDisplayName=YggChat
OutputDir=.
OutputBaseFilename=yggchat-desktop-{#Tag}-windows-x86_64-setup
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "ru"; MessagesFile: "compiler:Languages\Russian.isl"

[Files]
Source: "{#SourceDir}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs
Source: "mimir.ico"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
; The AppUserModelID is the one our toasts use (platform::notify::APP_ID): Windows shows them as «YggChat».
Name: "{userprograms}\YggChat"; Filename: "{app}\yggchat-desktop.exe"; IconFilename: "{app}\mimir.ico"; AppUserModelID: "YggChat.Desktop"

[Registry]
Root: HKCU; Subkey: "Software\Classes\mimir"; ValueType: string; ValueData: "URL:YggChat link"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\mimir"; ValueType: string; ValueName: "URL Protocol"; ValueData: ""
Root: HKCU; Subkey: "Software\Classes\mimir\DefaultIcon"; ValueType: string; ValueData: """{app}\yggchat-desktop.exe"",0"
Root: HKCU; Subkey: "Software\Classes\mimir\shell\open\command"; ValueType: string; ValueData: """{app}\yggchat-desktop.exe"" ""%1"""
Root: HKCU; Subkey: "Software\Classes\AppUserModelId\YggChat.Desktop"; ValueType: string; ValueName: "DisplayName"; ValueData: "YggChat"; Flags: uninsdeletekey

[Run]
Filename: "{app}\yggchat-desktop.exe"; Description: "{cm:LaunchProgram,YggChat}"; Flags: nowait postinstall skipifsilent

[UninstallDelete]
; Left behind by the self-updater (src/platform/update.rs).
Type: files; Name: "{app}\yggchat-desktop.exe.old"
Type: files; Name: "{app}\yggchat-desktop.exe.new"
Type: files; Name: "{app}\yggchat-desktop.exe.download"
