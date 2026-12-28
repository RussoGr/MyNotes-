#![cfg_attr(all(not(debug_assertions), windows), windows_subsystem = "windows")]
//! Instalador / actualizador / desinstalador de My Notepad, con la misma interfaz Material 3 de la app.

use slint::ComponentHandle;
use std::path::{Path, PathBuf};
use std::time::Duration;

include!(concat!(env!("OUT_DIR"), "/setup.rs"));

static PAYLOAD: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/payload.bin"));
const EXE: &str = "my-notepad.exe";
const APP_NAME: &str = "My Notepad";
const VERSION: &str = "1.0";

const ICONS: &[(&str, &[u8])] = &[
    ("docum3-cfg.ico", include_bytes!("../installer/iconos/docum3-cfg.ico") as &[u8]),
    ("docum3-conf.ico", include_bytes!("../installer/iconos/docum3-conf.ico") as &[u8]),
    ("docum3-csv.ico", include_bytes!("../installer/iconos/docum3-csv.ico") as &[u8]),
    ("docum3-diff.ico", include_bytes!("../installer/iconos/docum3-diff.ico") as &[u8]),
    ("docum3-eml.ico", include_bytes!("../installer/iconos/docum3-eml.ico") as &[u8]),
    ("docum3-env.ico", include_bytes!("../installer/iconos/docum3-env.ico") as &[u8]),
    ("docum3-ini.ico", include_bytes!("../installer/iconos/docum3-ini.ico") as &[u8]),
    ("docum3-json.ico", include_bytes!("../installer/iconos/docum3-json.ico") as &[u8]),
    ("docum3-lic.ico", include_bytes!("../installer/iconos/docum3-lic.ico") as &[u8]),
    ("docum3-log.ico", include_bytes!("../installer/iconos/docum3-log.ico") as &[u8]),
    ("docum3-md.ico", include_bytes!("../installer/iconos/docum3-md.ico") as &[u8]),
    ("docum3-nfo.ico", include_bytes!("../installer/iconos/docum3-nfo.ico") as &[u8]),
    ("docum3-sql.ico", include_bytes!("../installer/iconos/docum3-sql.ico") as &[u8]),
    ("docum3-srt.ico", include_bytes!("../installer/iconos/docum3-srt.ico") as &[u8]),
    ("docum3-tex.ico", include_bytes!("../installer/iconos/docum3-tex.ico") as &[u8]),
    ("docum3-toml.ico", include_bytes!("../installer/iconos/docum3-toml.ico") as &[u8]),
    ("docum3-txt.ico", include_bytes!("../installer/iconos/docum3-txt.ico") as &[u8]),
    ("docum3-xml.ico", include_bytes!("../installer/iconos/docum3-xml.ico") as &[u8]),
    ("docum3-yaml.ico", include_bytes!("../installer/iconos/docum3-yaml.ico") as &[u8])
];

// (extensión, icono, descripción)
const TYPES: &[(&str, &str, &str)] = &[
    ("txt", "txt", "Documento de texto"),
    ("md", "md", "Documento Markdown"),
    ("markdown", "md", "Documento Markdown"),
    ("json", "json", "Archivo JSON"),
    ("xml", "xml", "Archivo XML"),
    ("csv", "csv", "Archivo CSV"),
    ("log", "log", "Archivo de registro"),
    ("ini", "ini", "Archivo de configuración"),
    ("cfg", "cfg", "Archivo de configuración"),
    ("conf", "conf", "Archivo de configuración"),
    ("yaml", "yaml", "Archivo YAML"),
    ("yml", "yaml", "Archivo YAML"),
    ("toml", "toml", "Archivo TOML"),
    ("env", "env", "Archivo de entorno"),
    ("sql", "sql", "Script SQL"),
    ("diff", "diff", "Archivo de diferencias"),
    ("patch", "diff", "Archivo de diferencias"),
    ("srt", "srt", "Subtítulos"),
    ("nfo", "nfo", "Archivo de información"),
    ("tex", "tex", "Documento LaTeX"),
    ("eml", "eml", "Mensaje de correo"),
    ("lic", "lic", "Archivo de licencia"),
    ("js", "txt", "Archivo JavaScript"),
    ("py", "txt", "Archivo Python"),
    ("sh", "txt", "Script de shell"),
    ("html", "txt", "Archivo HTML"),
    ("css", "txt", "Archivo CSS"),
    ("bat", "txt", "Archivo por lotes")
];

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Install,
    Update,
    Uninstall,
}

fn install_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
    base.join("Programs").join("MyNotepad")
}

#[cfg(windows)]
fn hidden(cmd: &mut std::process::Command) -> &mut std::process::Command {
    use std::os::windows::process::CommandExt;
    cmd.creation_flags(0x0800_0000)
}
#[cfg(not(windows))]
fn hidden(cmd: &mut std::process::Command) -> &mut std::process::Command {
    cmd
}

fn run(program: &str, args: &[&str]) -> bool {
    hidden(std::process::Command::new(program).args(args)).status().map(|s| s.success()).unwrap_or(false)
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn write_reg(path: &Path, text: &str) -> std::io::Result<()> {
    // UTF-16 LE con BOM: lo entiende `reg import` con acentos
    let mut bytes: Vec<u8> = vec![0xFF, 0xFE];
    for u in text.replace('\n', "\r\n").encode_utf16() {
        bytes.extend_from_slice(&u.to_le_bytes());
    }
    std::fs::write(path, bytes)
}

fn reg_install(dir: &Path) -> String {
    let exe = esc(&dir.join(EXE).to_string_lossy());
    let icons = esc(&dir.join("iconos").to_string_lossy());
    let d = esc(&dir.to_string_lossy());
    let cu = "HKEY_CURRENT_USER\\Software\\Classes";
    let mut r = String::from("Windows Registry Editor Version 5.00\n\n");
    r += &format!("[{cu}\\Applications\\{EXE}]\n\"FriendlyAppName\"=\"{APP_NAME}\"\n\n");
    r += &format!("[{cu}\\Applications\\{EXE}\\DefaultIcon]\n@=\"{exe},0\"\n\n");
    r += &format!("[{cu}\\Applications\\{EXE}\\shell\\open\\command]\n@=\"\\\"{exe}\\\" \\\"%1\\\"\"\n\n");
    r += &format!("[{cu}\\Applications\\{EXE}\\SupportedTypes]\n");
    for (e, _, _) in TYPES {
        r += &format!("\".{e}\"=\"\"\n");
    }
    r += "\n";
    for (e, ic, desc) in TYPES {
        r += &format!("[{cu}\\MyNotepad.{e}]\n@=\"{desc} (.{e})\"\n\n");
        r += &format!("[{cu}\\MyNotepad.{e}\\DefaultIcon]\n@=\"{icons}\\\\docum3-{ic}.ico\"\n\n");
        r += &format!("[{cu}\\MyNotepad.{e}\\shell\\open\\command]\n@=\"\\\"{exe}\\\" \\\"%1\\\"\"\n\n");
        r += &format!("[{cu}\\.{e}\\OpenWithProgids]\n\"MyNotepad.{e}\"=hex(0):\n\n");
    }
    let un = esc(&dir.join("desinstalar.exe").to_string_lossy());
    r += "[HKEY_CURRENT_USER\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\MyNotepad]\n";
    r += &format!("\"DisplayName\"=\"{APP_NAME}\"\n\"DisplayIcon\"=\"{exe}\"\n\"DisplayVersion\"=\"{VERSION}\"\n\"Publisher\"=\"RussoGr\"\n");
    r += &format!("\"InstallLocation\"=\"{d}\"\n\"UninstallString\"=\"\\\"{un}\\\" --uninstall\"\n\"NoModify\"=dword:00000001\n\"NoRepair\"=dword:00000001\n");
    r
}

fn reg_uninstall() -> String {
    let cu = "HKEY_CURRENT_USER\\Software\\Classes";
    let mut r = String::from("Windows Registry Editor Version 5.00\n\n");
    r += &format!("[-{cu}\\Applications\\{EXE}]\n\n");
    for (e, _, _) in TYPES {
        r += &format!("[-{cu}\\MyNotepad.{e}]\n\n");
        r += &format!("[{cu}\\.{e}\\OpenWithProgids]\n\"MyNotepad.{e}\"=-\n\n");
    }
    r += "[-HKEY_CURRENT_USER\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\MyNotepad]\n";
    r
}

fn shortcut(lnk_expr: &str, exe: &Path, dir: &Path) {
    let q = |p: &Path| p.to_string_lossy().replace('\'', "''");
    let script = format!(
        "$w=New-Object -ComObject WScript.Shell; $s=$w.CreateShortcut({lnk}); $s.TargetPath='{exe}'; $s.WorkingDirectory='{dir}'; $s.IconLocation='{exe},0'; $s.Save()",
        lnk = lnk_expr,
        exe = q(exe),
        dir = q(dir)
    );
    run("powershell", &["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &script]);
}

const START_LNK: &str = "([Environment]::GetFolderPath('Programs')+'\\My Notepad.lnk')";
const DESK_LNK: &str = "([Environment]::GetFolderPath('Desktop')+'\\My Notepad.lnk')";

fn write_retry(path: &Path, data: &[u8]) -> Result<(), String> {
    let mut last = String::new();
    for _ in 0..30 {
        match std::fs::write(path, data) {
            Ok(_) => return Ok(()),
            Err(e) => {
                last = e.to_string();
                std::thread::sleep(Duration::from_millis(500));
            }
        }
    }
    Err(format!("No se pudo escribir {}: {last}", path.display()))
}

fn install(dir: &Path, desktop: bool, p: &dyn Fn(f32, &str)) -> Result<(), String> {
    if PAYLOAD.is_empty() {
        return Err("Este instalador no incluye el programa (compilación incompleta).".into());
    }
    p(0.05, "Cerrando My Notepad…");
    run("taskkill", &["/IM", EXE, "/F"]);
    p(0.12, "Preparando la carpeta…");
    std::fs::create_dir_all(dir.join("iconos")).map_err(|e| e.to_string())?;
    // restos de instalaciones anteriores (Inno Setup)
    let _ = std::fs::remove_file(dir.join("unins000.exe"));
    let _ = std::fs::remove_file(dir.join("unins000.dat"));
    run("reg", &["delete", "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\{B7C2A1E4-5D3F-4B8A-9E61-2F0C4A7D9B13}_is1", "/f"]);
    p(0.25, "Copiando el programa…");
    write_retry(&dir.join(EXE), PAYLOAD)?;
    p(0.5, "Copiando los iconos…");
    for (name, data) in ICONS {
        std::fs::write(dir.join("iconos").join(name), data).map_err(|e| e.to_string())?;
    }
    p(0.62, "Copiando el desinstalador…");
    if let Ok(me) = std::env::current_exe() {
        let target = dir.join("desinstalar.exe");
        if me != target {
            let _ = std::fs::remove_file(&target);
            std::fs::copy(me, target).map_err(|e| e.to_string())?;
        }
    }
    p(0.72, "Registrando los tipos de archivo…");
    let reg = std::env::temp_dir().join("my-notepad-instalar.reg");
    write_reg(&reg, &reg_install(dir)).map_err(|e| e.to_string())?;
    if !run("reg", &["import", &reg.to_string_lossy()]) {
        return Err("No se pudo escribir en el registro de Windows.".into());
    }
    let _ = std::fs::remove_file(&reg);
    p(0.88, "Creando los accesos directos…");
    let exe = dir.join(EXE);
    shortcut(START_LNK, &exe, dir);
    if desktop {
        shortcut(DESK_LNK, &exe, dir);
    }
    p(1.0, "Listo");
    Ok(())
}

static UNINSTALLED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// El desinstalador no puede borrarse a sí mismo mientras corre: al cerrarse lanza un script
/// que reintenta borrar la carpeta hasta que Windows suelta el archivo.
fn cleanup_later(dir: &Path) {
    if !UNINSTALLED.load(std::sync::atomic::Ordering::SeqCst) {
        return;
    }
    let d = dir.display();
    let bat = format!(
        "@echo off\r\nfor /L %%i in (1,1,30) do (\r\n  del /f /q \"{d}\\desinstalar.exe\" >nul 2>&1\r\n  rmdir /s /q \"{d}\" >nul 2>&1\r\n  if not exist \"{d}\" goto fin\r\n  ping -n 2 127.0.0.1 >nul\r\n)\r\n:fin\r\ndel \"%~f0\"\r\n"
    );
    let path = std::env::temp_dir().join("my-notepad-limpiar.bat");
    if std::fs::write(&path, bat).is_ok() {
        let _ = hidden(std::process::Command::new("cmd").args(["/C", &path.to_string_lossy()])).spawn();
    }
}

fn uninstall(dir: &Path, p: &dyn Fn(f32, &str)) -> Result<(), String> {
    p(0.1, "Cerrando My Notepad…");
    run("taskkill", &["/IM", EXE, "/F"]);
    p(0.35, "Quitando los accesos directos…");
    for l in [START_LNK, DESK_LNK] {
        run("powershell", &["-NoProfile", "-Command", &format!("Remove-Item {l} -ErrorAction SilentlyContinue")]);
    }
    p(0.6, "Limpiando el registro…");
    let reg = std::env::temp_dir().join("my-notepad-desinstalar.reg");
    write_reg(&reg, &reg_uninstall()).map_err(|e| e.to_string())?;
    run("reg", &["import", &reg.to_string_lossy()]);
    let _ = std::fs::remove_file(&reg);
    p(0.8, "Borrando los archivos…");
    let me = std::env::current_exe().ok();
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let path = e.path();
            if Some(&path) == me.as_ref() {
                continue;
            }
            if path.is_dir() {
                let _ = std::fs::remove_dir_all(&path);
            } else {
                let _ = std::fs::remove_file(&path);
            }
        }
    }
    UNINSTALLED.store(true, std::sync::atomic::Ordering::SeqCst);
    p(1.0, "Listo");
    Ok(())
}

/// En sistemas que no son Windows solo se simula, para poder probar la interfaz.
#[cfg(not(windows))]
fn simulate(p: &dyn Fn(f32, &str)) -> Result<(), String> {
    for (i, t) in ["Copiando el programa…", "Copiando los iconos…", "Registrando los tipos de archivo…", "Creando los accesos directos…"].iter().enumerate() {
        p(0.15 + i as f32 * 0.22, t);
        std::thread::sleep(Duration::from_millis(900));
    }
    p(1.0, "Listo");
    Ok(())
}

fn apply_theme(ui: &SetupWindow) {
    // misma paleta y modo que la app
    let base = if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from).map(|p| p.join("BlocDeNotas"))
    } else {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
            .map(|p| p.join("bloc-de-notas"))
    };
    if let Some(b) = base {
        if let Ok(s) = std::fs::read_to_string(b.join("datos.json")) {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&s) {
                let pal = ui.global::<Pal>();
                pal.set_mode(v["prefs"]["mode"].as_i64().unwrap_or(0) as i32);
                pal.set_palette(v["prefs"]["palette"].as_i64().unwrap_or(0) as i32);
            }
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let up = |a: &String| a.to_uppercase();
    let is_uninstaller = std::env::current_exe()
        .ok()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_lowercase().starts_with("desinstalar")))
        .unwrap_or(false);
    let mode = if is_uninstaller || args.iter().any(|a| a == "--uninstall") {
        Mode::Uninstall
    } else if args.iter().any(|a| a == "--update" || up(a).starts_with("/SILENT") || up(a).starts_with("/VERYSILENT")) {
        Mode::Update
    } else {
        Mode::Install
    };
    let dir = install_dir();

    let ui = SetupWindow::new().expect("no se pudo crear la ventana");
    apply_theme(&ui);
    ui.set_uninstall(mode == Mode::Uninstall);
    ui.set_update(mode == Mode::Update);
    ui.set_dir(dir.to_string_lossy().to_string().into());

    let weak = ui.as_weak();
    let start = move || {
        let Some(ui) = weak.upgrade() else { return };
        ui.set_page(1);
        ui.set_progress(0.02);
        let desktop = ui.get_desktop() && mode == Mode::Install;
        let dir = install_dir();
        let w = ui.as_weak();
        std::thread::spawn(move || {
            let report = {
                let w = w.clone();
                move |f: f32, t: &str| {
                    let t = t.to_string();
                    let _ = w.upgrade_in_event_loop(move |ui| {
                        ui.set_progress(f);
                        ui.set_status(t.into());
                    });
                }
            };
            #[cfg(windows)]
            let res = if mode == Mode::Uninstall { uninstall(&dir, &report) } else { install(&dir, desktop, &report) };
            #[cfg(not(windows))]
            let res = {
                let _ = (&dir, desktop);
                simulate(&report)
            };
            let _ = w.upgrade_in_event_loop(move |ui| match res {
                Ok(()) => {
                    ui.set_message(
                        match mode {
                            Mode::Uninstall => "My Notepad se quitó de tu equipo. Tus notas siguen guardadas.",
                            Mode::Update => "Ya tienes la versión más reciente. My Notepad se abrirá de nuevo.",
                            Mode::Install => "My Notepad está instalado. Lo encuentras en el menú Inicio.",
                        }
                        .into(),
                    );
                    if mode == Mode::Update {
                        ui.set_launch(true);
                    }
                    ui.set_page(2);
                    if mode == Mode::Update {
                        ui.invoke_finish();
                    }
                }
                Err(e) => {
                    ui.set_message(e.into());
                    ui.set_page(3);
                }
            });
        });
    };
    let s2 = start.clone();
    ui.on_start(move || s2());
    let weak = ui.as_weak();
    ui.on_finish(move || {
        if let Some(ui) = weak.upgrade() {
            if mode != Mode::Uninstall && ui.get_launch() {
                let _ = std::process::Command::new(install_dir().join(EXE)).spawn();
            }
            cleanup_later(&install_dir());
            let _ = ui.hide();
        }
    });
    let weak = ui.as_weak();
    ui.on_close(move || {
        if let Some(ui) = weak.upgrade() {
            cleanup_later(&install_dir());
            let _ = ui.hide();
        }
    });
    if mode == Mode::Update {
        start();
    }
    ui.run().expect("error en la interfaz");
}
