; Instalador de Bloc de notas (Inno Setup 6)
#define AppName "Bloc de notas"
#define AppVersion "1.0.0"
#define AppExe "bloc-de-notas.exe"

[Setup]
AppId={{B7C2A1E4-5D3F-4B8A-9E61-2F0C4A7D9B13}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher=RussoGr
DefaultDirName={autopf}\BlocDeNotas
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
OutputDir=..\salida
OutputBaseFilename=Instalar-Bloc-de-notas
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

[Run]
Filename: "{app}\{#AppExe}"; Description: "Abrir {#AppName}"; Flags: nowait postinstall skipifsilent
