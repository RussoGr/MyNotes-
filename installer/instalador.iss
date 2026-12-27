; Instalador de Bloc de notas (Inno Setup 6)
#define AppName "My Notepad"
#define AppVersion "1.0.0"
#define AppExe "my-notepad.exe"

[Setup]
AppId={{B7C2A1E4-5D3F-4B8A-9E61-2F0C4A7D9B13}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher=RussoGr
DefaultDirName={autopf}\MyNotepad
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
OutputDir=..\salida
OutputBaseFilename=Instalar-My-Notepad
SetupIconFile=icono.ico
UninstallDisplayIcon={app}\{#AppExe}
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ArchitecturesInstallIn64BitMode=x64compatible

[Languages]
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"

[Tasks]
Name: "desktopicon"; Description: "Crear un acceso directo en el escritorio"; GroupDescription: "Accesos directos:"

[Files]
Source: "..\target\release\{#AppExe}"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#AppName}"; Filename: "{app}\{#AppExe}"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExe}"; Tasks: desktopicon

[InstallDelete]
Type: files; Name: "{app}\bloc-de-notas.exe"
Type: files; Name: "{autoprograms}\Bloc de notas.lnk"
Type: files; Name: "{autodesktop}\Bloc de notas.lnk"

[Run]
Filename: "{app}\{#AppExe}"; Description: "Abrir {#AppName}"; Flags: nowait postinstall
