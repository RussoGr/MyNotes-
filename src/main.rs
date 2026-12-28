#![cfg_attr(all(not(debug_assertions), windows), windows_subsystem = "windows")]

mod tokens;

use serde::{Deserialize, Serialize};
use slint::{ComponentHandle, ModelRc, SharedString, Timer, TimerMode, VecModel};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

slint::include_modules!();

const TRASH_DAYS: i64 = 30;
const MAX_HL_CHARS: usize = 60_000;
const MAX_HL_LINES: usize = 2_500;

// ───────────────────────── Datos ─────────────────────────
#[derive(Serialize, Deserialize, Clone, Default)]
struct Note {
    id: i32,
    name: String,
    text: String,
    path: Option<String>,
    saved: String,
    updated: i64,
}

#[derive(Serialize, Deserialize, Clone)]
struct Trashed {
    note: Note,
    deleted: i64,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
struct Prefs {
    mode: i32,
    opacity: f32,
    narrow: bool,
    code: bool,
    palette: i32,
    github_token: Option<String>,
    win_w: f32,
    win_h: f32,
    maximized: bool,
    blur: bool,
}
impl Default for Prefs {
    fn default() -> Self {
        Prefs { mode: 0, opacity: 0.96, narrow: false, code: false, palette: 0, github_token: None, win_w: 0.0, win_h: 0.0, maximized: false, blur: false }
    }
}

#[derive(Serialize, Deserialize, Default)]
struct Data {
    next_id: i32,
    notes: Vec<Note>,
    trash: Vec<Trashed>,
    #[serde(default)]
    prefs: Prefs,
}

#[derive(Clone, Copy, PartialEq)]
enum Pending {
    None,
    Close(i32),
    Quit,
}

#[derive(Clone, Copy, PartialEq)]
enum ToastAct {
    None,
    Undo(i32),
}

struct State {
    data: Data,
    tabs: Vec<i32>,
    active: Option<i32>,
    search: String,
    view: i32,
    pending: Pending,
    toast: ToastAct,
    armed: Option<i32>,
    armed_all: bool,
    find: String,
    cursor: usize,
    installer: Option<PathBuf>,
}

struct App {
    ui: slint::Weak<AppWindow>,
    st: RefCell<State>,
    t_persist: Timer,
    t_toast: Timer,
    t_arm: Timer,
    t_blur: Timer,
    tabs_m: Rc<VecModel<TabItem>>,
    notes_m: Rc<VecModel<NoteRow>>,
    trash_m: Rc<VecModel<TrashRow>>,
}

/// Actualiza un modelo en su sitio (por id) para que los elementos conserven su estado y animaciones.
fn sync_model<T: Clone + PartialEq + 'static>(m: &VecModel<T>, new: Vec<T>, id: impl Fn(&T) -> i32) {
    use slint::Model;
    let ids: Vec<i32> = new.iter().map(&id).collect();
    let mut i = m.row_count();
    while i > 0 {
        i -= 1;
        if let Some(r) = m.row_data(i) {
            if !ids.contains(&id(&r)) {
                m.remove(i);
            }
        }
    }
    for (i, row) in new.into_iter().enumerate() {
        let same_id = m.row_data(i).map(|r| id(&r) == id(&row)).unwrap_or(false);
        if same_id {
            if m.row_data(i).as_ref() != Some(&row) {
                m.set_row_data(i, row);
            }
        } else if i < m.row_count() {
            // el orden cambió: se inserta; las filas sobrantes se recortan al final
            m.insert(i, row);
        } else {
            m.push(row);
        }
    }
    // limpieza de posibles duplicados por reordenamientos
    let mut j = 0;
    while j < m.row_count() {
        if j >= ids.len() {
            m.remove(j);
            continue;
        }
        j += 1;
    }
}

// ───────────────────────── Utilidades ─────────────────────────
fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

fn civil(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}

fn date_label(ts: i64) -> String {
    let diff = now().div_euclid(86_400) - ts.div_euclid(86_400);
    match diff {
        i64::MIN..=0 => "Hoy".into(),
        1 => "Ayer".into(),
        _ => {
            let (y, m, d) = civil(ts.div_euclid(86_400));
            format!("{:02}/{:02}/{}", d, m, y)
        }
    }
}

fn title_of(n: &Note) -> String {
    if !n.name.is_empty() {
        return n.name.clone();
    }
    for l in n.text.lines() {
        let t = l.trim();
        if !t.is_empty() {
            return t.chars().take(40).collect();
        }
    }
    "Nueva nota".into()
}

fn preview_of(n: &Note) -> String {
    let mut it = n.text.lines().map(|l| l.trim()).filter(|l| !l.is_empty());
    if n.name.is_empty() {
        it.next();
    }
    it.next().map(|l| l.chars().take(60).collect()).unwrap_or_default()
}

fn is_dirty(n: &Note) -> bool {
    n.text != n.saved
}

fn data_file() -> PathBuf {
    let base = if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
    }
    .unwrap_or_else(|| PathBuf::from("."));
    let dir = base.join(if cfg!(windows) { "BlocDeNotas" } else { "bloc-de-notas" });
    let _ = std::fs::create_dir_all(&dir);
    dir.join("datos.json")
}

fn load_data() -> Data {
    let mut d: Data = std::fs::read_to_string(data_file())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    let t = now();
    d.trash.retain(|x| t - x.deleted < TRASH_DAYS * 86_400);
    d.notes.retain(|n| !n.text.is_empty() || n.path.is_some());
    let max = d.notes.iter().map(|n| n.id).chain(d.trash.iter().map(|x| x.note.id)).max().unwrap_or(0);
    d.next_id = d.next_id.max(max + 1);
    d
}

fn sh(s: impl Into<String>) -> SharedString {
    SharedString::from(s.into())
}

/// Pide a Windows 11 que redondee la ventana (así el difuminado respeta las esquinas).
#[cfg(windows)]
fn round_corners(h: &slint::WindowHandle) {
    use slint::raw_window_handle_06::{HasWindowHandle, RawWindowHandle};
    #[link(name = "dwmapi")]
    extern "system" {
        fn DwmSetWindowAttribute(hwnd: *mut std::ffi::c_void, attr: u32, value: *const std::ffi::c_void, size: u32) -> i32;
    }
    if let Ok(wh) = h.window_handle() {
        if let RawWindowHandle::Win32(w) = wh.as_raw() {
            let pref: u32 = 2; // DWMWCP_ROUND
            unsafe {
                DwmSetWindowAttribute(w.hwnd.get() as *mut std::ffi::c_void, 33, &pref as *const u32 as *const std::ffi::c_void, 4);
            }
        }
    }
}
#[cfg(not(windows))]
fn round_corners(_h: &slint::WindowHandle) {}

// ───────────────────────── Actualizaciones ─────────────────────────
const REPO: &str = "RussoGr/Gnotepad";
const BUILD_SHA: &str = match option_env!("GITHUB_SHA") {
    Some(s) => s,
    None => "dev",
};
static LATEST: std::sync::Mutex<Option<(String, u64)>> = std::sync::Mutex::new(None);

fn http_get(url: &str, token: &Option<String>, accept: &str) -> Result<ureq::Response, String> {
    let mut r = ureq::get(url).set("User-Agent", "my-notepad").set("Accept", accept);
    if let Some(t) = token {
        r = r.set("Authorization", &format!("Bearer {t}"));
    }
    r.call().map_err(|e| match e {
        ureq::Error::Status(404, _) => "No se encontró la versión publicada. Si el repositorio es privado, hazlo público o agrega un token.".to_string(),
        ureq::Error::Status(c, _) => format!("GitHub respondió con el código {c}."),
        e => format!("Sin conexión: {e}"),
    })
}

fn fetch_latest(token: &Option<String>) -> Result<(String, u64), String> {
    let url = format!("https://api.github.com/repos/{REPO}/releases/tags/latest");
    let body = http_get(&url, token, "application/vnd.github+json")?.into_string().map_err(|e| e.to_string())?;
    let v: serde_json::Value = serde_json::from_str(&body).map_err(|e| e.to_string())?;
    let sha = v["body"].as_str().unwrap_or("").trim().to_string();
    let id = v["assets"]
        .as_array()
        .and_then(|a| a.iter().find(|x| x["name"].as_str().map_or(false, |n| n.starts_with("Instalar"))))
        .and_then(|x| x["id"].as_u64())
        .ok_or("La versión publicada no tiene instalador.")?;
    Ok((sha, id))
}

fn download_installer(id: u64, token: &Option<String>) -> Result<PathBuf, String> {
    let url = format!("https://api.github.com/repos/{REPO}/releases/assets/{id}");
    let resp = http_get(&url, token, "application/octet-stream")?;
    let path = std::env::temp_dir().join("Instalar-My-Notepad.exe");
    let mut f = std::fs::File::create(&path).map_err(|e| e.to_string())?;
    std::io::copy(&mut resp.into_reader(), &mut f).map_err(|e| e.to_string())?;
    Ok(path)
}

fn short(s: &str) -> &str {
    &s[..s.len().min(7)]
}

// ───────────────────────── Lógica ─────────────────────────
impl App {
    fn ui(&self) -> AppWindow {
        self.ui.upgrade().expect("ventana")
    }

    fn note(&self, id: i32) -> Option<Note> {
        self.st.borrow().data.notes.iter().find(|n| n.id == id).cloned()
    }

    fn schedule_persist(self: &Rc<Self>) {
        let me = self.clone();
        self.t_persist.start(TimerMode::SingleShot, Duration::from_millis(1200), move || me.persist());
    }

    fn persist(&self) {
        let st = self.st.borrow();
        let mut d = Data { next_id: st.data.next_id, notes: vec![], trash: st.data.trash.clone(), prefs: st.data.prefs.clone() };
        d.notes = st
            .data
            .notes
            .iter()
            .filter(|n| !n.text.is_empty() || n.path.is_some())
            .cloned()
            .collect();
        if let Ok(s) = serde_json::to_string(&d) {
            let f = data_file();
            let tmp = f.with_extension("tmp");
            if std::fs::write(&tmp, s).is_ok() {
                let _ = std::fs::rename(&tmp, &f);
            }
        }
    }

    // ---- refrescos de interfaz ----
    fn refresh_lists(&self) {
        let ui = self.ui();
        let st = self.st.borrow();
        let tabs: Vec<TabItem> = st
            .tabs
            .iter()
            .filter_map(|id| st.data.notes.iter().find(|n| n.id == *id))
            .map(|n| TabItem { id: n.id, title: sh(title_of(n)), dirty: is_dirty(n) && !n.text.is_empty() })
            .collect();
        sync_model(&self.tabs_m, tabs, |t| t.id);
        let ai = st.active.and_then(|a| st.tabs.iter().position(|t| *t == a)).map(|p| p as i32).unwrap_or(-1);
        ui.set_active_tab(ai);

        let q = st.search.to_lowercase();
        let mut notes: Vec<&Note> = st
            .data
            .notes
            .iter()
            .filter(|n| !n.text.is_empty() || n.path.is_some())
            .filter(|n| q.is_empty() || title_of(n).to_lowercase().contains(&q) || n.text.to_lowercase().contains(&q))
            .collect();
        notes.sort_by(|a, b| b.updated.cmp(&a.updated));
        let rows: Vec<NoteRow> = notes
            .into_iter()
            .map(|n| NoteRow {
                id: n.id,
                title: sh(title_of(n)),
                preview: sh(preview_of(n)),
                date: sh(date_label(n.updated)),
                active: st.active == Some(n.id),
            })
            .collect();
        sync_model(&self.notes_m, rows, |t| t.id);

        let t = now();
        let mut tr: Vec<&Trashed> = st
            .data
            .trash
            .iter()
            .filter(|x| q.is_empty() || title_of(&x.note).to_lowercase().contains(&q) || x.note.text.to_lowercase().contains(&q))
            .collect();
        tr.sort_by(|a, b| b.deleted.cmp(&a.deleted));
        let rows: Vec<TrashRow> = tr
            .into_iter()
            .map(|x| {
                let left = (TRASH_DAYS - (t - x.deleted) / 86_400).max(1);
                TrashRow {
                    id: x.note.id,
                    title: sh(title_of(&x.note)),
                    left: sh(format!("Se elimina en {} {}", left, if left == 1 { "día" } else { "días" })),
                    armed: st.armed == Some(x.note.id),
                }
            })
            .collect();
        sync_model(&self.trash_m, rows, |t| t.id);
        ui.set_trash_armed_all(st.armed_all);
    }

    fn refresh_meta(&self) {
        let ui = self.ui();
        let st = self.st.borrow();
        let n = st.active.and_then(|a| st.data.notes.iter().find(|n| n.id == a));
        match n {
            None => {
                ui.set_has_doc(false);
                ui.set_doc_title(sh(""));
                ui.set_doc_subtitle(sh(""));
                ui.set_status_left(sh(""));
                ui.set_status_right(sh(""));
            }
            Some(n) => {
                ui.set_has_doc(true);
                ui.set_doc_title(sh(title_of(n)));
                let sub = if n.path.is_some() {
                    if is_dirty(n) { "Modificado" } else { "" }
                } else if !n.text.is_empty() {
                    "Sin guardar"
                } else {
                    ""
                };
                ui.set_doc_subtitle(sh(sub));
                let lines = if n.text.is_empty() { 0 } else { n.text.split('\n').count() };
                let words = n.text.split_whitespace().count();
                let chars = n.text.chars().count();
                ui.set_status_left(sh(format!(
                    "{} {} · {} {} · {} {}",
                    lines, if lines == 1 { "línea" } else { "líneas" },
                    words, if words == 1 { "palabra" } else { "palabras" },
                    chars, if chars == 1 { "carácter" } else { "caracteres" }
                )));
                let off = st.cursor.min(n.text.len());
                let off = (0..=off).rev().find(|i| n.text.is_char_boundary(*i)).unwrap_or(0);
                let before = &n.text[..off];
                let line = before.matches('\n').count() + 1;
                let col = before.rsplit('\n').next().map(|l| l.chars().count()).unwrap_or(0) + 1;
                ui.set_status_right(sh(format!("Lín {}, Col {}", line, col)));
            }
        }
    }

    fn retokenize(&self) {
        let ui = self.ui();
        let st = self.st.borrow();
        let text = st.active.and_then(|a| st.data.notes.iter().find(|n| n.id == a)).map(|n| n.text.as_str()).unwrap_or("");
        if !st.data.prefs.code || text.chars().count() > MAX_HL_CHARS || text.matches('\n').count() > MAX_HL_LINES {
            ui.set_hl_ready(false);
            ui.set_lines(ModelRc::new(VecModel::from(Vec::<LineRow>::new())));
            return;
        }
        let rows: Vec<LineRow> = tokens::highlight(text)
            .into_iter()
            .map(|l| LineRow {
                toks: ModelRc::new(VecModel::from(
                    l.into_iter().map(|(t, c, k)| Tok { text: sh(t), col: c, kind: k }).collect::<Vec<_>>(),
                )),
            })
            .collect();
        ui.set_lines(ModelRc::new(VecModel::from(rows)));
        ui.set_hl_ready(true);
    }

    fn load_editor(&self) {
        let text = {
            let st = self.st.borrow();
            st.active.and_then(|a| st.data.notes.iter().find(|n| n.id == a)).map(|n| n.text.clone()).unwrap_or_default()
        };
        self.st.borrow_mut().cursor = 0;
        self.ui().set_editor_text(sh(text));
        self.retokenize();
        self.refresh_lists();
        self.refresh_meta();
        self.update_find_info();
    }

    // ---- toast ----
    fn toast(self: &Rc<Self>, text: &str, act: ToastAct, label: &str) {
        let ui = self.ui();
        self.st.borrow_mut().toast = act;
        ui.set_toast_text(sh(text));
        ui.set_toast_action(sh(label));
        ui.set_toast_open(true);
        let me = self.clone();
        self.t_toast.start(TimerMode::SingleShot, Duration::from_millis(5000), move || me.ui().set_toast_open(false));
    }

    fn toast_clicked(self: &Rc<Self>) {
        let act = self.st.borrow().toast;
        self.ui().set_toast_open(false);
        if let ToastAct::Undo(id) = act {
            self.restore_note(id);
        }
    }

    // ---- diálogo ----
    fn ask(&self, p: Pending, title: &str, body: &str, primary: &str, secondary: &str) {
        self.st.borrow_mut().pending = p;
        let ui = self.ui();
        ui.set_dialog_title(sh(title));
        ui.set_dialog_body(sh(body));
        ui.set_dialog_primary(sh(primary));
        ui.set_dialog_secondary(sh(secondary));
        ui.set_dialog_open(true);
    }

    fn dialog_action(self: &Rc<Self>, a: i32) {
        let p = std::mem::replace(&mut self.st.borrow_mut().pending, Pending::None);
        self.ui().set_dialog_open(false);
        match (p, a) {
            (Pending::Close(id), 1) => {
                self.save_with(id, false, Box::new(move |a, ok| {
                    if ok {
                        a.force_close(id);
                    }
                }));
            }
            (Pending::Close(id), 2) => {
                self.discard(id);
                self.force_close(id);
            }
            (Pending::Quit, 1) => {
                let ids = self.dirty_open();
                self.save_all_then_quit(ids);
            }
            (Pending::Quit, 2) => {
                for id in self.dirty_open() {
                    self.discard(id);
                }
                self.quit();
            }
            _ => {}
        }
    }

    fn dirty_open(&self) -> Vec<i32> {
        let st = self.st.borrow();
        st.tabs
            .iter()
            .filter(|id| st.data.notes.iter().any(|n| n.id == **id && is_dirty(n) && !n.text.is_empty()))
            .cloned()
            .collect()
    }

    fn save_window_state(&self) {
        let w = self.ui();
        let win = w.window();
        let mut st = self.st.borrow_mut();
        st.data.prefs.maximized = win.is_maximized();
        if !win.is_maximized() && !win.is_minimized() {
            let sz = win.size().to_logical(win.scale_factor());
            if sz.width >= 300.0 && sz.height >= 300.0 {
                st.data.prefs.win_w = sz.width;
                st.data.prefs.win_h = sz.height;
            }
        }
    }

    fn quit(&self) {
        self.save_window_state();
        self.persist();
        if let Some(p) = self.st.borrow_mut().installer.take() {
            let _ = std::process::Command::new(p).args(["--update"]).spawn();
        }
        let _ = self.ui().hide();
    }

    fn request_quit(self: &Rc<Self>) {
        let dirty = self.dirty_open();
        if dirty.is_empty() {
            self.quit();
        } else {
            let body = if dirty.len() == 1 {
                "Hay una nota con cambios sin guardar.".to_string()
            } else {
                format!("Hay {} notas con cambios sin guardar.", dirty.len())
            };
            self.ask(Pending::Quit, "¿Guardar antes de salir?", &body, "Guardar", "No guardar");
        }
    }

    // ---- notas ----
    fn discard(&self, id: i32) {
        let mut st = self.st.borrow_mut();
        if let Some(pos) = st.data.notes.iter().position(|n| n.id == id) {
            if st.data.notes[pos].path.is_none() {
                st.data.notes.remove(pos);
            } else {
                let n = &mut st.data.notes[pos];
                n.text = n.saved.clone();
            }
        }
    }

    fn open_tab(self: &Rc<Self>, id: i32) {
        {
            let mut st = self.st.borrow_mut();
            if !st.data.notes.iter().any(|n| n.id == id) {
                return;
            }
            if !st.tabs.contains(&id) {
                st.tabs.push(id);
            }
            st.active = Some(id);
        }
        self.load_editor();
        self.ui().invoke_focus_editor();
    }

    fn new_note(self: &Rc<Self>) {
        let id = {
            let mut st = self.st.borrow_mut();
            let id = st.data.next_id;
            st.data.next_id += 1;
            st.data.notes.push(Note { id, updated: now(), ..Default::default() });
            id
        };
        self.open_tab(id);
    }

    fn force_close(self: &Rc<Self>, id: i32) {
        {
            let mut st = self.st.borrow_mut();
            if let Some(pos) = st.tabs.iter().position(|t| *t == id) {
                st.tabs.remove(pos);
                if st.active == Some(id) {
                    st.active = if st.tabs.is_empty() { None } else { Some(st.tabs[pos.min(st.tabs.len() - 1)]) };
                }
            }
            if let Some(pos) = st.data.notes.iter().position(|n| n.id == id) {
                let n = &st.data.notes[pos];
                if n.text.is_empty() && n.path.is_none() {
                    st.data.notes.remove(pos);
                }
            }
        }
        self.load_editor();
        self.schedule_persist();
    }

    fn close_tab(self: &Rc<Self>, id: i32) {
        match self.note(id) {
            None => {}
            Some(n) if is_dirty(&n) && !n.text.is_empty() => {
                let body = format!("«{}» tiene cambios sin guardar.", title_of(&n));
                self.ask(Pending::Close(id), "¿Guardar los cambios?", &body, "Guardar", "No guardar");
            }
            Some(_) => self.force_close(id),
        }
    }

    fn select_tab(self: &Rc<Self>, id: i32) {
        if self.st.borrow().active != Some(id) {
            self.st.borrow_mut().active = Some(id);
            self.load_editor();
        }
        self.ui().invoke_focus_editor();
    }

    fn edited(self: &Rc<Self>, text: String) {
        {
            let mut st = self.st.borrow_mut();
            let Some(a) = st.active else { return };
            if let Some(n) = st.data.notes.iter_mut().find(|n| n.id == a) {
                n.text = text;
                n.updated = now();
            }
        }
        self.retokenize();
        self.refresh_lists();
        self.refresh_meta();
        self.update_find_info();
        self.schedule_persist();
    }

    fn rename(self: &Rc<Self>, id: i32, name: String) {
        {
            let mut st = self.st.borrow_mut();
            if let Some(n) = st.data.notes.iter_mut().find(|n| n.id == id) {
                n.name = name.trim().to_string();
            }
        }
        self.refresh_lists();
        self.refresh_meta();
        self.schedule_persist();
    }

    fn write_note(self: &Rc<Self>, id: i32, path: PathBuf) -> bool {
        let Some(n) = self.note(id) else { return false };
        match std::fs::write(&path, n.text.as_bytes()) {
            Ok(_) => {
                {
                    let mut st = self.st.borrow_mut();
                    if let Some(m) = st.data.notes.iter_mut().find(|m| m.id == id) {
                        m.path = Some(path.to_string_lossy().to_string());
                        m.saved = n.text.clone();
                        m.name = path.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default();
                    }
                }
                self.refresh_lists();
                self.refresh_meta();
                self.schedule_persist();
                self.toast("Guardado", ToastAct::None, "");
                true
            }
            Err(e) => {
                self.toast(&format!("No se pudo guardar: {e}"), ToastAct::None, "");
                false
            }
        }
    }

    /// Guarda una nota. Si hace falta elegir archivo, el diálogo es asíncrono (no congela la ventana).
    fn save_with(self: &Rc<Self>, id: i32, force_dialog: bool, done: Box<dyn FnOnce(&Rc<App>, bool)>) {
        let Some(n) = self.note(id) else {
            done(self, false);
            return;
        };
        if let (Some(p), false) = (&n.path, force_dialog) {
            let ok = self.write_note(id, PathBuf::from(p));
            done(self, ok);
            return;
        }
        let suggested = if !n.name.is_empty() {
            if n.name.contains('.') { n.name.clone() } else { format!("{}.txt", n.name) }
        } else {
            format!("{}.txt", title_of(&n).replace(['/', '\\', ':', '*', '?', '"', '<', '>', '|'], " ").trim())
        };
        let ui = self.ui();
        let mut dlg = rfd::AsyncFileDialog::new()
            .set_file_name(suggested)
            .add_filter("Texto", &["txt", "md", "log", "json", "js", "py", "sh", "html", "css"])
            .set_parent(&ui.window().window_handle());
        if let Some(p) = &n.path {
            if let Some(parent) = PathBuf::from(p).parent() {
                dlg = dlg.set_directory(parent);
            }
        }
        let me = self.clone();
        let _ = slint::spawn_local(async move {
            let ok = match dlg.save_file().await {
                Some(h) => me.write_note(id, h.path().to_path_buf()),
                None => false,
            };
            done(&me, ok);
        });
    }

    fn save_all_then_quit(self: &Rc<Self>, mut ids: Vec<i32>) {
        match ids.pop() {
            None => self.quit(),
            Some(id) => self.save_with(id, false, Box::new(move |a, ok| {
                if ok {
                    a.save_all_then_quit(ids);
                }
            })),
        }
    }

    fn save(self: &Rc<Self>) {
        let a = self.st.borrow().active;
        if let Some(id) = a {
            self.save_with(id, false, Box::new(|_, _| {}));
        }
    }

    fn save_as(self: &Rc<Self>) {
        let a = self.st.borrow().active;
        if let Some(id) = a {
            self.save_with(id, true, Box::new(|_, _| {}));
        }
    }

    fn open_file(self: &Rc<Self>) {
        let ui = self.ui();
        let dlg = rfd::AsyncFileDialog::new().set_parent(&ui.window().window_handle());
        let me = self.clone();
        let _ = slint::spawn_local(async move {
            if let Some(h) = dlg.pick_file().await {
                me.open_path(h.path().to_path_buf());
            }
        });
    }

    fn open_path(self: &Rc<Self>, path: PathBuf) {
        let ps = path.to_string_lossy().to_string();
        let existing = self.st.borrow().data.notes.iter().find(|n| n.path.as_deref() == Some(ps.as_str())).map(|n| n.id);
        if let Some(id) = existing {
            self.open_tab(id);
            return;
        }
        let bytes = match std::fs::read(&path) {
            Ok(b) => b,
            Err(e) => {
                self.toast(&format!("No se pudo abrir: {e}"), ToastAct::None, "");
                return;
            }
        };
        let text = String::from_utf8_lossy(&bytes).replace("\r\n", "\n");
        let id = {
            let mut st = self.st.borrow_mut();
            let id = st.data.next_id;
            st.data.next_id += 1;
            let name = path.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default();
            st.data.notes.push(Note { id, name, text: text.clone(), path: Some(ps), saved: text, updated: now() });
            id
        };
        self.open_tab(id);
        self.schedule_persist();
    }

    fn delete_note(self: &Rc<Self>, id: i32) {
        let removed = {
            let mut st = self.st.borrow_mut();
            let Some(pos) = st.data.notes.iter().position(|n| n.id == id) else { return };
            let n = st.data.notes.remove(pos);
            if let Some(tp) = st.tabs.iter().position(|t| *t == id) {
                st.tabs.remove(tp);
                if st.active == Some(id) {
                    st.active = if st.tabs.is_empty() { None } else { Some(st.tabs[tp.min(st.tabs.len() - 1)]) };
                }
            }
            if !n.text.is_empty() {
                st.data.trash.push(Trashed { note: n, deleted: now() });
                true
            } else {
                false
            }
        };
        self.load_editor();
        self.schedule_persist();
        if removed {
            self.toast("Nota movida a la papelera", ToastAct::Undo(id), "Deshacer");
        }
    }

    fn delete_current(self: &Rc<Self>) {
        let a = self.st.borrow().active;
        if let Some(id) = a {
            self.delete_note(id);
        }
    }

    fn restore_note(self: &Rc<Self>, id: i32) {
        {
            let mut st = self.st.borrow_mut();
            let Some(pos) = st.data.trash.iter().position(|x| x.note.id == id) else { return };
            let mut n = st.data.trash.remove(pos).note;
            n.updated = now();
            st.data.notes.push(n);
        }
        self.refresh_lists();
        self.schedule_persist();
        self.toast("Nota restaurada", ToastAct::None, "");
    }

    fn arm_timer(self: &Rc<Self>) {
        let me = self.clone();
        self.t_arm.start(TimerMode::SingleShot, Duration::from_millis(3000), move || {
            {
                let mut st = me.st.borrow_mut();
                st.armed = None;
                st.armed_all = false;
            }
            me.refresh_lists();
        });
    }

    fn purge_note(self: &Rc<Self>, id: i32) {
        let armed = self.st.borrow().armed == Some(id);
        if armed {
            {
                let mut st = self.st.borrow_mut();
                st.data.trash.retain(|x| x.note.id != id);
                st.armed = None;
            }
            self.schedule_persist();
        } else {
            let mut st = self.st.borrow_mut();
            st.armed = Some(id);
            st.armed_all = false;
            drop(st);
            self.arm_timer();
        }
        self.refresh_lists();
    }

    fn empty_trash(self: &Rc<Self>) {
        let armed = self.st.borrow().armed_all;
        if armed {
            {
                let mut st = self.st.borrow_mut();
                st.data.trash.clear();
                st.armed_all = false;
            }
            self.schedule_persist();
        } else {
            {
                let mut st = self.st.borrow_mut();
                st.armed_all = true;
                st.armed = None;
            }
            self.arm_timer();
        }
        self.refresh_lists();
    }

    // ---- búsqueda en el texto ----
    fn hits(&self) -> Vec<(usize, usize)> {
        let st = self.st.borrow();
        let Some(n) = st.active.and_then(|a| st.data.notes.iter().find(|n| n.id == a)) else { return vec![] };
        if st.find.is_empty() {
            return vec![];
        }
        let (hay, needle) = (n.text.to_lowercase(), st.find.to_lowercase());
        let (hay, needle) = if hay.len() == n.text.len() { (hay, needle) } else { (n.text.clone(), st.find.clone()) };
        hay.match_indices(&needle).map(|(i, m)| (i, i + m.len())).collect()
    }

    fn update_find_info(&self) {
        let h = self.hits();
        let q_empty = self.st.borrow().find.is_empty();
        let cur = self.st.borrow().cursor;
        let info = if q_empty {
            String::new()
        } else if h.is_empty() {
            "Sin resultados".into()
        } else {
            match h.iter().position(|(_, e)| *e == cur) {
                Some(i) => format!("{} de {}", i + 1, h.len()),
                None => format!("{} {}", h.len(), if h.len() == 1 { "resultado" } else { "resultados" }),
            }
        };
        self.ui().set_find_info(sh(info));
    }

    fn find_next(&self, forward: bool) {
        let h = self.hits();
        if h.is_empty() {
            self.update_find_info();
            return;
        }
        let cur = self.st.borrow().cursor;
        let pick = if forward {
            h.iter().find(|(s, _)| *s >= cur).or_else(|| h.first())
        } else {
            h.iter().rev().find(|(_, e)| *e < cur).or_else(|| h.last())
        };
        if let Some((s, e)) = pick {
            self.ui().invoke_select_range(*s as i32, *e as i32);
        }
    }

    // ---- actualizaciones ----
    fn set_update(&self, state: i32, text: &str) {
        let ui = self.ui();
        ui.set_update_state(state);
        ui.set_update_text(sh(text));
    }

    fn check_update(self: &Rc<Self>) {
        self.set_update(1, "Buscando una versión nueva…");
        let token = self.st.borrow().data.prefs.github_token.clone();
        let ui = self.ui.clone();
        std::thread::spawn(move || {
            let res = fetch_latest(&token);
            let _ = ui.upgrade_in_event_loop(move |ui| match res {
                Err(e) => {
                    ui.set_update_state(5);
                    ui.set_update_text(sh(e));
                }
                Ok((sha, id)) => {
                    if BUILD_SHA == "dev" {
                        ui.set_update_state(4);
                        ui.set_update_text(sh(format!("Versión de desarrollo. Última publicada: {}.", short(&sha))));
                    } else if sha == BUILD_SHA || sha.is_empty() {
                        ui.set_update_state(4);
                        ui.set_update_text(sh(format!("Estás al día (versión {}).", short(BUILD_SHA))));
                    } else {
                        *LATEST.lock().unwrap() = Some((sha.clone(), id));
                        ui.set_update_state(2);
                        ui.set_update_text(sh(format!("Hay una versión nueva ({}). Tu versión: {}.", short(&sha), short(BUILD_SHA))));
                    }
                }
            });
        });
    }

    fn install_update(self: &Rc<Self>) {
        let Some((_, id)) = LATEST.lock().unwrap().clone() else { return };
        self.set_update(3, "Descargando el instalador…");
        let token = self.st.borrow().data.prefs.github_token.clone();
        let ui = self.ui.clone();
        std::thread::spawn(move || {
            let res = download_installer(id, &token);
            let _ = ui.upgrade_in_event_loop(move |ui| match res {
                Err(e) => {
                    ui.set_update_state(5);
                    ui.set_update_text(sh(e));
                }
                Ok(path) => ui.invoke_update_downloaded(sh(path.to_string_lossy().to_string())),
            });
        });
    }

    fn update_downloaded(self: &Rc<Self>, path: String) {
        self.set_update(3, "Instalando… la aplicación se cerrará y volverá a abrirse.");
        self.st.borrow_mut().installer = Some(PathBuf::from(path));
        self.request_quit();
    }

    // ---- preferencias ----
    fn apply_prefs_to_ui(&self) {
        let ui = self.ui();
        let p = self.st.borrow().data.prefs.clone();
        let pal = ui.global::<Pal>();
        pal.set_mode(p.mode);
        pal.set_opacity(p.opacity);
        pal.set_palette(p.palette);
        ui.set_narrow(p.narrow);
        ui.set_code_mode(p.code);
        ui.set_blur(p.blur);
    }

    fn prefs_changed(self: &Rc<Self>) {
        let ui = self.ui();
        let pal = ui.global::<Pal>();
        let old_blur = self.st.borrow().data.prefs.blur;
        {
            let mut st = self.st.borrow_mut();
            st.data.prefs = Prefs { mode: pal.get_mode(), opacity: pal.get_opacity(), narrow: ui.get_narrow(), code: ui.get_code_mode(), palette: pal.get_palette(), github_token: st.data.prefs.github_token.clone(), win_w: st.data.prefs.win_w, win_h: st.data.prefs.win_h, maximized: st.data.prefs.maximized, blur: ui.get_blur() };
        }
        self.retokenize();
        self.schedule_persist();
        if old_blur != ui.get_blur() {
            self.apply_blur();
        }
    }

    /// Difuminado del fondo (acrílico de Windows). En otros sistemas no hace nada.
    fn apply_blur(&self) {
        let ui = self.ui();
        let h = ui.window().window_handle();
        round_corners(&h);
        if ui.get_blur() {
            if window_vibrancy::apply_acrylic(&h, Some((0, 0, 0, 0))).is_err() {
                let _ = window_vibrancy::apply_blur(&h, Some((0, 0, 0, 0)));
            }
        } else {
            let _ = window_vibrancy::clear_acrylic(&h);
            let _ = window_vibrancy::clear_blur(&h);
        }
    }
}

fn main() {
    let ui = AppWindow::new().expect("no se pudo crear la ventana");
    let app = Rc::new(App {
        ui: ui.as_weak(),
        st: RefCell::new(State {
            data: load_data(),
            tabs: vec![],
            active: None,
            search: String::new(),
            view: 0,
            pending: Pending::None,
            toast: ToastAct::None,
            armed: None,
            armed_all: false,
            find: String::new(),
            cursor: 0,
            installer: None,
        }),
        t_persist: Timer::default(),
        t_toast: Timer::default(),
        t_arm: Timer::default(),
        t_blur: Timer::default(),
        tabs_m: Rc::new(VecModel::default()),
        notes_m: Rc::new(VecModel::default()),
        trash_m: Rc::new(VecModel::default()),
    });
    ui.set_tabs(ModelRc::from(app.tabs_m.clone()));
    ui.set_notes(ModelRc::from(app.notes_m.clone()));
    ui.set_trash(ModelRc::from(app.trash_m.clone()));

    macro_rules! bind {
        ($on:ident, |$a:ident $(, $p:ident)*| $body:expr) => {{
            let $a = app.clone();
            ui.$on(move |$($p),*| $body);
        }};
    }

    bind!(on_new_note, |a| a.new_note());
    bind!(on_open_file, |a| a.open_file());
    bind!(on_save, |a| a.save());
    bind!(on_save_as, |a| a.save_as());
    bind!(on_close_tab, |a, id| a.close_tab(id));
    bind!(on_select_tab, |a, id| a.select_tab(id));
    bind!(on_rename_tab, |a, id, n| a.rename(id, n.to_string()));
    bind!(on_edited, |a, t| a.edited(t.to_string()));
    bind!(on_cursor_moved, |a, o| {
        a.st.borrow_mut().cursor = o.max(0) as usize;
        a.refresh_meta();
        a.update_find_info();
    });
    bind!(on_find_changed, |a, q| {
        a.st.borrow_mut().find = q.to_string();
        a.update_find_info();
    });
    bind!(on_find_next, |a, fwd| a.find_next(fwd));
    bind!(on_search_changed, |a, q| {
        a.st.borrow_mut().search = q.to_string();
        a.refresh_lists();
    });
    bind!(on_open_note, |a, id| a.open_tab(id));
    bind!(on_delete_note, |a, id| a.delete_note(id));
    bind!(on_delete_current, |a| a.delete_current());
    bind!(on_restore_note, |a, id| a.restore_note(id));
    bind!(on_purge_note, |a, id| a.purge_note(id));
    bind!(on_empty_trash, |a| a.empty_trash());
    bind!(on_view_changed, |a, v| {
        a.st.borrow_mut().view = v;
        a.refresh_lists();
    });
    bind!(on_dialog_action, |a, x| a.dialog_action(x));
    bind!(on_toast_clicked, |a| a.toast_clicked());
    bind!(on_prefs_changed, |a| a.prefs_changed());
    bind!(on_window_close, |a| a.request_quit());
    bind!(on_external_open, |a, p| {
        let path = PathBuf::from(p.to_string());
        if path.is_file() {
            a.open_path(path);
            let w = a.ui();
            w.window().set_minimized(false);
        }
    });
    bind!(on_check_update, |a| a.check_update());
    bind!(on_install_update, |a| a.install_update());
    bind!(on_update_downloaded, |a, p| a.update_downloaded(p.to_string()));

    {
        let a = app.clone();
        ui.window().on_close_requested(move || {
            a.request_quit();
            slint::CloseRequestResponse::KeepWindowShown
        });
    }

    // Arrastrar y soltar archivos sobre la ventana
    {
        use slint::winit_030::{winit, EventResult, WinitWindowAccessor};
        let weak = ui.as_weak();
        ui.window().on_winit_window_event(move |_, ev| {
            if let winit::event::WindowEvent::DroppedFile(path) = ev {
                if let Some(ui) = weak.upgrade() {
                    ui.invoke_external_open(sh(path.to_string_lossy().to_string()));
                }
            }
            EventResult::Propagate
        });
    }

    // Instancia única: si ya hay una ventana abierta, se le envían los archivos y esta se cierra
    let args: Vec<String> = std::env::args().skip(1).filter(|a| std::path::Path::new(a).is_file()).collect();
    const PORT: u16 = 47653;
    match std::net::TcpListener::bind(("127.0.0.1", PORT)) {
        Ok(listener) => {
            let weak = ui.as_weak();
            std::thread::spawn(move || {
                use std::io::Read;
                for conn in listener.incoming().flatten() {
                    let mut buf = String::new();
                    let _ = conn.take(65536).read_to_string(&mut buf);
                    let _ = weak.upgrade_in_event_loop(|ui| ui.window().set_minimized(false));
                    for line in buf.lines().filter(|l| !l.is_empty()) {
                        let line = line.to_string();
                        let _ = weak.upgrade_in_event_loop(move |ui| ui.invoke_external_open(sh(line)));
                    }
                }
            });
        }
        Err(_) => {
            if let Ok(mut c) = std::net::TcpStream::connect(("127.0.0.1", PORT)) {
                use std::io::Write;
                let _ = c.write_all(args.join("\n").as_bytes());
                return;
            }
        }
    }
    for a in &args {
        ui.invoke_external_open(sh(a.clone()));
    }

    app.apply_prefs_to_ui();
    {
        let a = app.clone();
        app.t_blur.start(TimerMode::SingleShot, Duration::from_millis(500), move || a.apply_blur());
    }
    {
        let p = app.st.borrow().data.prefs.clone();
        if p.win_w >= 300.0 && p.win_h >= 300.0 {
            ui.window().set_size(slint::LogicalSize::new(p.win_w, p.win_h));
        }
        if p.maximized {
            ui.window().set_maximized(true);
        }
    }
    app.set_update(0, &format!("Versión 1.0 · {}", short(BUILD_SHA)));
    #[cfg(debug_assertions)]
    if let Ok(d) = std::env::var("BLOC_DEMO") {
        app.open_tab(1);
        app.open_tab(2);
        ui.set_sidebar_open(d.contains('s'));
        ui.set_settings_open(d.contains('g'));
        if d.contains('t') {
            ui.set_sidebar_view(1);
        }
        if d.contains('f') {
            ui.set_find_open(true);
        }
        if d.contains('d') {
            app.ask(Pending::Close(1), "¿Guardar los cambios?", "«Lista de compras» tiene cambios sin guardar.", "Guardar", "No guardar");
        }
    }
    app.refresh_lists();
    app.refresh_meta();
    ui.run().expect("error en la interfaz");
    app.persist();
}
