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
ChangesAssociations=yes
ArchitecturesInstallIn64BitMode=x64compatible

[Languages]
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"

[Tasks]
Name: "desktopicon"; Description: "Crear un acceso directo en el escritorio"; GroupDescription: "Accesos directos:"

[Files]
Source: "..\target\release\{#AppExe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "iconos\*.ico"; DestDir: "{app}\iconos"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#AppName}"; Filename: "{app}\{#AppExe}"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExe}"; Tasks: desktopicon

[Registry]
Root: HKA; Subkey: "Software\Classes\Applications\my-notepad.exe"; ValueType: string; ValueName: "FriendlyAppName"; ValueData: "{#AppName}"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\Applications\my-notepad.exe\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExe}"" ""%1"""
Root: HKA; Subkey: "Software\Classes\Applications\my-notepad.exe\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\{#AppExe},0"
Root: HKA; Subkey: "Software\Classes\Applications\my-notepad.exe\SupportedTypes"; ValueType: string; ValueName: ".txt"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\.txt\OpenWithList\my-notepad.exe"; ValueType: none; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\Applications\my-notepad.exe\SupportedTypes"; ValueType: string; ValueName: ".md"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\.md\OpenWithList\my-notepad.exe"; ValueType: none; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\Applications\my-notepad.exe\SupportedTypes"; ValueType: string; ValueName: ".log"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\.log\OpenWithList\my-notepad.exe"; ValueType: none; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\Applications\my-notepad.exe\SupportedTypes"; ValueType: string; ValueName: ".json"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\.json\OpenWithList\my-notepad.exe"; ValueType: none; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\Applications\my-notepad.exe\SupportedTypes"; ValueType: string; ValueName: ".js"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\.js\OpenWithList\my-notepad.exe"; ValueType: none; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\Applications\my-notepad.exe\SupportedTypes"; ValueType: string; ValueName: ".py"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\.py\OpenWithList\my-notepad.exe"; ValueType: none; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\Applications\my-notepad.exe\SupportedTypes"; ValueType: string; ValueName: ".sh"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\.sh\OpenWithList\my-notepad.exe"; ValueType: none; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\Applications\my-notepad.exe\SupportedTypes"; ValueType: string; ValueName: ".html"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\.html\OpenWithList\my-notepad.exe"; ValueType: none; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\Applications\my-notepad.exe\SupportedTypes"; ValueType: string; ValueName: ".css"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\.css\OpenWithList\my-notepad.exe"; ValueType: none; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\Applications\my-notepad.exe\SupportedTypes"; ValueType: string; ValueName: ".csv"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\.csv\OpenWithList\my-notepad.exe"; ValueType: none; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\Applications\my-notepad.exe\SupportedTypes"; ValueType: string; ValueName: ".ini"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\.ini\OpenWithList\my-notepad.exe"; ValueType: none; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\Applications\my-notepad.exe\SupportedTypes"; ValueType: string; ValueName: ".xml"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\.xml\OpenWithList\my-notepad.exe"; ValueType: none; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\Applications\my-notepad.exe\SupportedTypes"; ValueType: string; ValueName: ".yml"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\.yml\OpenWithList\my-notepad.exe"; ValueType: none; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\Applications\my-notepad.exe\SupportedTypes"; ValueType: string; ValueName: ".yaml"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\.yaml\OpenWithList\my-notepad.exe"; ValueType: none; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\Applications\my-notepad.exe\SupportedTypes"; ValueType: string; ValueName: ".cfg"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\.cfg\OpenWithList\my-notepad.exe"; ValueType: none; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\Applications\my-notepad.exe\SupportedTypes"; ValueType: string; ValueName: ".bat"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\.bat\OpenWithList\my-notepad.exe"; ValueType: none; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\MyNotepad.txt"; ValueType: string; ValueName: ""; ValueData: "Documento de texto (.txt)"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\MyNotepad.txt\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\iconos\docum3-txt.ico"
Root: HKA; Subkey: "Software\Classes\MyNotepad.txt\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExe}"" ""%1"""
Root: HKA; Subkey: "Software\Classes\.txt\OpenWithProgids"; ValueType: string; ValueName: "MyNotepad.txt"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\my-notepad.exe\SupportedTypes"; ValueType: string; ValueName: ".txt"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\MyNotepad.md"; ValueType: string; ValueName: ""; ValueData: "Documento Markdown (.md)"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\MyNotepad.md\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\iconos\docum3-md.ico"
Root: HKA; Subkey: "Software\Classes\MyNotepad.md\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExe}"" ""%1"""
Root: HKA; Subkey: "Software\Classes\.md\OpenWithProgids"; ValueType: string; ValueName: "MyNotepad.md"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\my-notepad.exe\SupportedTypes"; ValueType: string; ValueName: ".md"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\MyNotepad.markdown"; ValueType: string; ValueName: ""; ValueData: "Documento Markdown (.markdown)"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\MyNotepad.markdown\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\iconos\docum3-md.ico"
Root: HKA; Subkey: "Software\Classes\MyNotepad.markdown\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExe}"" ""%1"""
Root: HKA; Subkey: "Software\Classes\.markdown\OpenWithProgids"; ValueType: string; ValueName: "MyNotepad.markdown"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\my-notepad.exe\SupportedTypes"; ValueType: string; ValueName: ".markdown"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\MyNotepad.json"; ValueType: string; ValueName: ""; ValueData: "Archivo JSON (.json)"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\MyNotepad.json\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\iconos\docum3-json.ico"
Root: HKA; Subkey: "Software\Classes\MyNotepad.json\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExe}"" ""%1"""
Root: HKA; Subkey: "Software\Classes\.json\OpenWithProgids"; ValueType: string; ValueName: "MyNotepad.json"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\my-notepad.exe\SupportedTypes"; ValueType: string; ValueName: ".json"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\MyNotepad.xml"; ValueType: string; ValueName: ""; ValueData: "Archivo XML (.xml)"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\MyNotepad.xml\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\iconos\docum3-xml.ico"
Root: HKA; Subkey: "Software\Classes\MyNotepad.xml\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExe}"" ""%1"""
Root: HKA; Subkey: "Software\Classes\.xml\OpenWithProgids"; ValueType: string; ValueName: "MyNotepad.xml"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\my-notepad.exe\SupportedTypes"; ValueType: string; ValueName: ".xml"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\MyNotepad.csv"; ValueType: string; ValueName: ""; ValueData: "Archivo CSV (.csv)"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\MyNotepad.csv\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\iconos\docum3-csv.ico"
Root: HKA; Subkey: "Software\Classes\MyNotepad.csv\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExe}"" ""%1"""
Root: HKA; Subkey: "Software\Classes\.csv\OpenWithProgids"; ValueType: string; ValueName: "MyNotepad.csv"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\my-notepad.exe\SupportedTypes"; ValueType: string; ValueName: ".csv"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\MyNotepad.log"; ValueType: string; ValueName: ""; ValueData: "Archivo de registro (.log)"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\MyNotepad.log\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\iconos\docum3-log.ico"
Root: HKA; Subkey: "Software\Classes\MyNotepad.log\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExe}"" ""%1"""
Root: HKA; Subkey: "Software\Classes\.log\OpenWithProgids"; ValueType: string; ValueName: "MyNotepad.log"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\my-notepad.exe\SupportedTypes"; ValueType: string; ValueName: ".log"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\MyNotepad.ini"; ValueType: string; ValueName: ""; ValueData: "Archivo de configuración (.ini)"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\MyNotepad.ini\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\iconos\docum3-ini.ico"
Root: HKA; Subkey: "Software\Classes\MyNotepad.ini\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExe}"" ""%1"""
Root: HKA; Subkey: "Software\Classes\.ini\OpenWithProgids"; ValueType: string; ValueName: "MyNotepad.ini"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\my-notepad.exe\SupportedTypes"; ValueType: string; ValueName: ".ini"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\MyNotepad.cfg"; ValueType: string; ValueName: ""; ValueData: "Archivo de configuración (.cfg)"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\MyNotepad.cfg\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\iconos\docum3-cfg.ico"
Root: HKA; Subkey: "Software\Classes\MyNotepad.cfg\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExe}"" ""%1"""
Root: HKA; Subkey: "Software\Classes\.cfg\OpenWithProgids"; ValueType: string; ValueName: "MyNotepad.cfg"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\my-notepad.exe\SupportedTypes"; ValueType: string; ValueName: ".cfg"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\MyNotepad.conf"; ValueType: string; ValueName: ""; ValueData: "Archivo de configuración (.conf)"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\MyNotepad.conf\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\iconos\docum3-conf.ico"
Root: HKA; Subkey: "Software\Classes\MyNotepad.conf\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExe}"" ""%1"""
Root: HKA; Subkey: "Software\Classes\.conf\OpenWithProgids"; ValueType: string; ValueName: "MyNotepad.conf"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\my-notepad.exe\SupportedTypes"; ValueType: string; ValueName: ".conf"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\MyNotepad.yaml"; ValueType: string; ValueName: ""; ValueData: "Archivo YAML (.yaml)"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\MyNotepad.yaml\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\iconos\docum3-yaml.ico"
Root: HKA; Subkey: "Software\Classes\MyNotepad.yaml\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExe}"" ""%1"""
Root: HKA; Subkey: "Software\Classes\.yaml\OpenWithProgids"; ValueType: string; ValueName: "MyNotepad.yaml"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\my-notepad.exe\SupportedTypes"; ValueType: string; ValueName: ".yaml"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\MyNotepad.yml"; ValueType: string; ValueName: ""; ValueData: "Archivo YAML (.yml)"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\MyNotepad.yml\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\iconos\docum3-yaml.ico"
Root: HKA; Subkey: "Software\Classes\MyNotepad.yml\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExe}"" ""%1"""
Root: HKA; Subkey: "Software\Classes\.yml\OpenWithProgids"; ValueType: string; ValueName: "MyNotepad.yml"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\my-notepad.exe\SupportedTypes"; ValueType: string; ValueName: ".yml"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\MyNotepad.toml"; ValueType: string; ValueName: ""; ValueData: "Archivo TOML (.toml)"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\MyNotepad.toml\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\iconos\docum3-toml.ico"
Root: HKA; Subkey: "Software\Classes\MyNotepad.toml\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExe}"" ""%1"""
Root: HKA; Subkey: "Software\Classes\.toml\OpenWithProgids"; ValueType: string; ValueName: "MyNotepad.toml"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\my-notepad.exe\SupportedTypes"; ValueType: string; ValueName: ".toml"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\MyNotepad.env"; ValueType: string; ValueName: ""; ValueData: "Archivo de entorno (.env)"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\MyNotepad.env\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\iconos\docum3-env.ico"
Root: HKA; Subkey: "Software\Classes\MyNotepad.env\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExe}"" ""%1"""
Root: HKA; Subkey: "Software\Classes\.env\OpenWithProgids"; ValueType: string; ValueName: "MyNotepad.env"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\my-notepad.exe\SupportedTypes"; ValueType: string; ValueName: ".env"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\MyNotepad.sql"; ValueType: string; ValueName: ""; ValueData: "Script SQL (.sql)"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\MyNotepad.sql\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\iconos\docum3-sql.ico"
Root: HKA; Subkey: "Software\Classes\MyNotepad.sql\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExe}"" ""%1"""
Root: HKA; Subkey: "Software\Classes\.sql\OpenWithProgids"; ValueType: string; ValueName: "MyNotepad.sql"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\my-notepad.exe\SupportedTypes"; ValueType: string; ValueName: ".sql"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\MyNotepad.diff"; ValueType: string; ValueName: ""; ValueData: "Archivo de diferencias (.diff)"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\MyNotepad.diff\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\iconos\docum3-diff.ico"
Root: HKA; Subkey: "Software\Classes\MyNotepad.diff\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExe}"" ""%1"""
Root: HKA; Subkey: "Software\Classes\.diff\OpenWithProgids"; ValueType: string; ValueName: "MyNotepad.diff"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\my-notepad.exe\SupportedTypes"; ValueType: string; ValueName: ".diff"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\MyNotepad.patch"; ValueType: string; ValueName: ""; ValueData: "Archivo de diferencias (.patch)"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\MyNotepad.patch\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\iconos\docum3-diff.ico"
Root: HKA; Subkey: "Software\Classes\MyNotepad.patch\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExe}"" ""%1"""
Root: HKA; Subkey: "Software\Classes\.patch\OpenWithProgids"; ValueType: string; ValueName: "MyNotepad.patch"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\my-notepad.exe\SupportedTypes"; ValueType: string; ValueName: ".patch"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\MyNotepad.srt"; ValueType: string; ValueName: ""; ValueData: "Subtítulos (.srt)"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\MyNotepad.srt\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\iconos\docum3-srt.ico"
Root: HKA; Subkey: "Software\Classes\MyNotepad.srt\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExe}"" ""%1"""
Root: HKA; Subkey: "Software\Classes\.srt\OpenWithProgids"; ValueType: string; ValueName: "MyNotepad.srt"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\my-notepad.exe\SupportedTypes"; ValueType: string; ValueName: ".srt"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\MyNotepad.nfo"; ValueType: string; ValueName: ""; ValueData: "Archivo de información (.nfo)"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\MyNotepad.nfo\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\iconos\docum3-nfo.ico"
Root: HKA; Subkey: "Software\Classes\MyNotepad.nfo\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExe}"" ""%1"""
Root: HKA; Subkey: "Software\Classes\.nfo\OpenWithProgids"; ValueType: string; ValueName: "MyNotepad.nfo"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\my-notepad.exe\SupportedTypes"; ValueType: string; ValueName: ".nfo"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\MyNotepad.tex"; ValueType: string; ValueName: ""; ValueData: "Documento LaTeX (.tex)"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\MyNotepad.tex\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\iconos\docum3-tex.ico"
Root: HKA; Subkey: "Software\Classes\MyNotepad.tex\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExe}"" ""%1"""
Root: HKA; Subkey: "Software\Classes\.tex\OpenWithProgids"; ValueType: string; ValueName: "MyNotepad.tex"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\my-notepad.exe\SupportedTypes"; ValueType: string; ValueName: ".tex"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\MyNotepad.eml"; ValueType: string; ValueName: ""; ValueData: "Mensaje de correo (.eml)"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\MyNotepad.eml\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\iconos\docum3-eml.ico"
Root: HKA; Subkey: "Software\Classes\MyNotepad.eml\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExe}"" ""%1"""
Root: HKA; Subkey: "Software\Classes\.eml\OpenWithProgids"; ValueType: string; ValueName: "MyNotepad.eml"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\my-notepad.exe\SupportedTypes"; ValueType: string; ValueName: ".eml"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\MyNotepad.lic"; ValueType: string; ValueName: ""; ValueData: "Archivo de licencia (.lic)"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\MyNotepad.lic\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\iconos\docum3-lic.ico"
Root: HKA; Subkey: "Software\Classes\MyNotepad.lic\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExe}"" ""%1"""
Root: HKA; Subkey: "Software\Classes\.lic\OpenWithProgids"; ValueType: string; ValueName: "MyNotepad.lic"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\my-notepad.exe\SupportedTypes"; ValueType: string; ValueName: ".lic"; ValueData: ""

[InstallDelete]
Type: files; Name: "{app}\bloc-de-notas.exe"
Type: files; Name: "{autoprograms}\Bloc de notas.lnk"
Type: files; Name: "{autodesktop}\Bloc de notas.lnk"

[Run]
Filename: "{app}\{#AppExe}"; Description: "Abrir {#AppName}"; Flags: nowait postinstall
Filename: "ms-settings:defaultapps"; Description: "Abrir Configuración para elegir My Notepad como programa predeterminado"; Flags: shellexec nowait postinstall unchecked
