pub mod auth;
pub mod config;
pub mod diagnostics;
pub mod discovery;
pub mod history;
pub mod link;
pub mod net;
pub mod notify;
pub mod outbox;
pub mod qr;
pub mod receiver;
pub mod storage;

use config::Config;
use diagnostics::Diagnosis;
use discovery::Advertiser;
use history::{Filter, History, Item};
use notify::Batcher;
use receiver::{ReceiverConfig, ReceiverEvent, ReceiverHandle, TextKind};
use serde::Serialize;
use std::net::Ipv4Addr;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_clipboard_manager::ClipboardExt;
use tauri_plugin_notification::NotificationExt;
use tauri_plugin_opener::OpenerExt;

const PORT_IN_USE: &str = "Port 8765 is in use. Is Transfer already open?";

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    receiving: bool,
    name: String,
    address: Option<String>,
    port: u16,
    /// Address-only QR (network fallback, PRD N4). No secrets.
    qr_svg: Option<String>,
    folder: String,
    error: Option<String>,
}

struct AppState {
    config: Config,
    config_dir: PathBuf,
    /// Changes when this laptop links with another ("Link laptops").
    token: Mutex<String>,
    dir: PathBuf,
    history: Arc<History>,
    receiver: tokio::sync::Mutex<Option<ReceiverHandle>>,
    advertiser: Mutex<Option<Advertiser>>,
    ip: Mutex<Option<Ipv4Addr>>,
    error: Mutex<Option<String>>,
    batcher: Batcher,
    pairing: Arc<std::sync::atomic::AtomicBool>,
    outbox: Arc<outbox::Outbox>,
}

impl AppState {
    fn address(&self) -> Option<String> {
        self.ip.lock().unwrap().map(|ip| format!("http://{ip}:{}", self.config.port))
    }

    fn status(&self, receiving: bool) -> Status {
        let address = self.address();
        Status {
            receiving,
            name: self.config.name.clone(),
            qr_svg: address.as_deref().map(qr::qr_svg),
            address,
            port: self.config.port,
            folder: self.dir.to_string_lossy().into_owned(),
            error: self.error.lock().unwrap().clone(),
        }
    }

    fn readvertise(&self) {
        let mut adv = self.advertiser.lock().unwrap();
        *adv = None;
        if let Some(ip) = *self.ip.lock().unwrap() {
            *adv = discovery::advertise(&self.config.slug, ip, self.config.port).ok();
        }
    }
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn file_item(id: String, kind: &str, file: &storage::SavedFile, text: Option<String>) -> Item {
    Item {
        id,
        kind: kind.into(),
        name: file.name.clone(),
        path: Some(file.path.to_string_lossy().into_owned()),
        size: file.size,
        mime: history::mime_for(&file.name).into(),
        created_at: file.at as i64,
        batch_id: None,
        status: "ok".into(),
        text,
    }
}

fn handle_event(app: &AppHandle, event: ReceiverEvent) {
    let state = app.state::<AppState>();
    match event {
        ReceiverEvent::Started { .. } => {
            let _ = app.emit("upload-started", &event);
        }
        ReceiverEvent::Progress { .. } => {
            let _ = app.emit("upload-progress", &event);
        }
        ReceiverEvent::Saved { id, file } => {
            let item = file_item(id, "file", &file, None);
            let _ = state.history.insert(&item);
            let _ = app.emit("item-added", &item);
            state.batcher.push(file);
        }
        ReceiverEvent::Text { id, kind, text, file } => {
            let kind = if kind == TextKind::Url { "url" } else { "text" };
            let item = file_item(id, kind, &file, Some(text));
            let _ = state.history.insert(&item);
            let _ = app.emit("item-added", &item);
            state.batcher.push(file);
        }
        ReceiverEvent::ShareOpened { id } => {
            if state.history.mark_opened(&id).unwrap_or(0) > 0 {
                let _ = app.emit("share-opened", &id);
            }
        }
        ReceiverEvent::Failed { id, name, reason } => {
            let item = Item {
                id: id.clone(),
                kind: "failed".into(),
                mime: history::mime_for(&name).into(),
                name,
                path: None,
                size: 0,
                created_at: now_ms(),
                batch_id: None,
                status: "failed".into(),
                text: Some(reason),
            };
            let _ = state.history.insert(&item);
            let _ = app.emit("upload-failed", &id);
            let _ = app.emit("item-added", &item);
        }
    }
}

async fn start_inner(app: &AppHandle) -> Status {
    let state = app.state::<AppState>();
    let mut guard = state.receiver.lock().await;
    if guard.is_none() {
        *state.ip.lock().unwrap() = net::lan_ipv4();
        let cfg = ReceiverConfig {
            name: state.config.name.clone(),
            token: state.token.lock().unwrap().clone(),
            port: state.config.port,
            dir: state.dir.clone(),
            version: app.package_info().version.to_string(),
            pairing: state.pairing.clone(),
            outbox: state.outbox.clone(),
            named_url: discovery::shared_url(state.config.port),
        };
        let handle = app.clone();
        match receiver::start(cfg, Arc::new(move |e| handle_event(&handle, e))).await {
            Ok(h) => {
                *guard = Some(h);
                *state.error.lock().unwrap() = None;
                state.readvertise();
            }
            Err(e) => {
                let msg = if e.kind() == std::io::ErrorKind::AddrInUse {
                    PORT_IN_USE.to_string()
                } else {
                    format!("Couldn't start receiving: {e}")
                };
                *state.error.lock().unwrap() = Some(msg);
            }
        }
    }
    let status = state.status(guard.is_some());
    let _ = app.emit("status-changed", &status);
    status
}

async fn stop_inner(app: &AppHandle) -> Status {
    let state = app.state::<AppState>();
    let mut guard = state.receiver.lock().await;
    *state.advertiser.lock().unwrap() = None;
    if let Some(h) = guard.take() {
        h.stop().await;
    }
    let status = state.status(false);
    let _ = app.emit("status-changed", &status);
    status
}

fn ensure_inside(dir: &Path, path: &str) -> Result<PathBuf, String> {
    let p = PathBuf::from(path);
    let canon = p.canonicalize().map_err(|_| "That file is no longer there.".to_string())?;
    let root = dir.canonicalize().map_err(|e| e.to_string())?;
    if canon.starts_with(&root) { Ok(canon) } else { Err("Not a Transfer file.".into()) }
}

#[tauri::command]
async fn get_status(app: AppHandle) -> Status {
    let state = app.state::<AppState>();
    let receiving = state.receiver.lock().await.is_some();
    state.status(receiving)
}

#[tauri::command]
async fn start_receiving(app: AppHandle) -> Status {
    start_inner(&app).await
}

#[tauri::command]
async fn stop_receiving(app: AppHandle) -> Status {
    stop_inner(&app).await
}

#[tauri::command]
fn get_token(state: State<AppState>) -> String {
    state.token.lock().unwrap().clone()
}

/// Adopts the pairing code of another open Transfer laptop whose pairing sheet is open,
/// so the iPhone's one Shortcut works with both. Returns that laptop's name.
#[tauri::command]
async fn link_laptops(app: AppHandle) -> Result<String, String> {
    let state = app.state::<AppState>();
    let own_ip = *state.ip.lock().unwrap();
    let peers = tauri::async_runtime::spawn_blocking(move || {
        discovery::find_peers(own_ip, Duration::from_secs(4))
    })
    .await
    .unwrap_or_default();
    for (ip, port) in peers {
        let Some(peer) = link::fetch_peer_code(ip, port).await else { continue };
        if peer.token != *state.token.lock().unwrap() {
            let mut cfg = state.config.clone();
            cfg.token = peer.token.clone();
            config::save(&state.config_dir, &cfg).map_err(|e| format!("Couldn't save: {e}"))?;
            *state.token.lock().unwrap() = peer.token;
            stop_inner(&app).await;
            start_inner(&app).await;
        }
        return Ok(peer.name);
    }
    Err("Couldn't find your other laptop. On it, open Transfer and click the QR code button, \
         then try again here. Both laptops need to be on the same Wi-Fi."
        .into())
}

#[tauri::command]
/// The pairing QR opens the setup page in Safari on the iPhone (scan with the Camera app).
fn pair_qr(state: State<AppState>) -> Option<String> {
    Some(qr::qr_svg(&format!("{}/pair", state.address()?)))
}

/// The setup page shows the pairing code only while the laptop's pairing sheet is open,
/// and for at most 10 minutes.
#[tauri::command]
fn set_pairing(state: State<AppState>, open: bool) {
    use std::sync::atomic::Ordering;
    state.pairing.store(open, Ordering::SeqCst);
    if open {
        let flag = state.pairing.clone();
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_secs(600));
            flag.store(false, Ordering::SeqCst);
        });
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PhoneShare {
    id: String,
    url: String,
    qr_svg: String,
    files: Vec<outbox::SharedFile>,
}

/// "Send to iPhone": offers the dropped files at a secret link for 15 minutes and
/// returns its QR code. Replaces any earlier share.
#[tauri::command]
async fn share_to_phone(app: AppHandle, state: State<'_, AppState>, paths: Vec<String>) -> Result<PhoneShare, String> {
    if state.receiver.lock().await.is_none() {
        return Err("Transfer is stopped. Click Stopped at the top to turn it on, then try again.".into());
    }
    let address = state
        .address()
        .ok_or("This laptop isn't on a network. Join the same Wi-Fi as your iPhone and try again.")?;
    let paths: Vec<PathBuf> = paths.into_iter().map(PathBuf::from).collect();
    let (id, files) = state
        .outbox
        .offer(&paths, outbox::SHARE_TTL)
        .ok_or("Couldn't find those files on this laptop. Choose files (not folders) and try again.")?;
    // Show what was sent in the timeline ("Sent to iPhone").
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    for f in &files {
        let item = Item {
            id: uuid::Uuid::new_v4().to_string(),
            kind: "sent".into(),
            name: f.name.clone(),
            path: Some(f.path.to_string_lossy().into_owned()),
            size: f.size,
            mime: history::mime_for(&f.name).into(),
            created_at: now,
            batch_id: Some(id.clone()),
            status: "ok".into(),
            text: None,
        };
        if state.history.insert(&item).is_ok() {
            allow_sent_previews(&app, std::slice::from_ref(&item));
            let _ = app.emit("item-added", &item);
        }
    }
    let url = format!("{address}/s/{id}");
    Ok(PhoneShare { qr_svg: qr::qr_svg(&url), id, url, files })
}

/// "Clear history": empties this laptop's timeline (both directions) and ends any
/// Send to iPhone link. Files on disk stay where they are.
#[tauri::command]
fn clear_history(state: State<AppState>) -> Result<(), String> {
    state.outbox.clear();
    state.history.clear().map_err(|e| e.to_string())
}

/// Downloads the newer release (its signature is checked by the updater plugin) and
/// installs it. On Windows the installer is started through `cmd /c start`, which
/// runs it like a double-click (Transfer is installed for all users, so it may need
/// admin rights); the plugin's own launch failed there when called from the app.
/// On macOS the plugin replaces the app bundle, then Transfer restarts.
#[tauri::command]
async fn install_update(app: AppHandle) -> Result<(), String> {
    use tauri_plugin_updater::UpdaterExt;
    let err = |e: tauri_plugin_updater::Error| e.to_string();
    let update = app
        .updater()
        .map_err(err)?
        .check()
        .await
        .map_err(err)?
        .ok_or("Transfer is already up to date.")?;
    let bytes = update.download(|_, _| {}, || {}).await.map_err(err)?;
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let dir = std::env::temp_dir().join(format!("Transfer-{}-update", update.version));
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let exe = dir.join(format!("Transfer_{}_x64-setup.exe", update.version));
        std::fs::write(&exe, &bytes).map_err(|e| e.to_string())?;
        // /P: progress only, /UPDATE: keep settings, /R: reopen Transfer afterwards.
        std::process::Command::new("cmd")
            .args(["/C", "start", ""])
            .arg(&exe)
            .args(["/P", "/UPDATE", "/R"])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| format!("Couldn't start the installer: {e}"))?;
        app.exit(0); // frees port 8765 for the new version
    }
    #[cfg(not(windows))]
    {
        update.install(bytes).map_err(err)?;
        app.restart();
    }
    #[allow(unreachable_code)]
    Ok(())
}

#[tauri::command]
fn list_items(app: AppHandle, state: State<AppState>, before: Option<i64>, filter: Filter, limit: u32) -> Result<Vec<Item>, String> {
    let items = state.history.list(before, filter, limit.min(200)).map_err(|e| e.to_string())?;
    allow_sent_previews(&app, &items);
    Ok(items)
}

/// Sent items live outside From iPhone (the asset protocol's fixed scope); allow
/// exactly those files so their thumbnails can show.
fn allow_sent_previews(app: &AppHandle, items: &[Item]) {
    for path in items.iter().filter(|i| i.kind == "sent").filter_map(|i| i.path.as_ref()) {
        let _ = app.asset_protocol_scope().allow_file(path);
    }
}

#[tauri::command]
fn search(app: AppHandle, state: State<AppState>, q: String) -> Result<Vec<Item>, String> {
    let items = state.history.search(&q, 100).map_err(|e| e.to_string())?;
    allow_sent_previews(&app, &items);
    Ok(items)
}

#[tauri::command]
fn open_path(app: AppHandle, state: State<AppState>, path: String) -> Result<(), String> {
    let p = ensure_inside(&state.dir, &path)?;
    app.opener().open_path(p.to_string_lossy(), None::<&str>).map_err(|e| e.to_string())
}

#[tauri::command]
fn reveal_path(app: AppHandle, state: State<AppState>, path: String) -> Result<(), String> {
    let p = ensure_inside(&state.dir, &path)?;
    app.opener().reveal_item_in_dir(p).map_err(|e| e.to_string())
}

#[tauri::command]
fn open_folder(app: AppHandle, state: State<AppState>) -> Result<(), String> {
    std::fs::create_dir_all(&state.dir).map_err(|e| e.to_string())?;
    app.opener().open_path(state.dir.to_string_lossy(), None::<&str>).map_err(|e| e.to_string())
}

#[tauri::command]
fn open_url(app: AppHandle, url: String) -> Result<(), String> {
    let trimmed = url.trim();
    if !(trimmed.starts_with("https://") || trimmed.starts_with("http://")) {
        return Err("Only web links can be opened.".into());
    }
    app.opener().open_url(trimmed, None::<&str>).map_err(|e| e.to_string())
}

#[tauri::command]
fn copy_text(app: AppHandle, text: String) -> Result<(), String> {
    app.clipboard().write_text(text).map_err(|e| e.to_string())
}

#[tauri::command]
async fn diagnose(app: AppHandle) -> Diagnosis {
    let state = app.state::<AppState>();
    let receiving = state.receiver.lock().await.is_some();
    let port_bound = receiving || state.error.lock().unwrap().as_deref() != Some(PORT_IN_USE);
    let mdns_ok = !receiving || state.advertiser.lock().unwrap().is_some();
    tauri::async_runtime::spawn_blocking(move || diagnostics::diagnose(&diagnostics::collect(port_bound, mdns_ok)))
        .await
        .unwrap_or(Diagnosis { ok: true, problems: vec![] })
}

#[tauri::command]
async fn fix_firewall() -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(diagnostics::fix_firewall).await.map_err(|e| e.to_string())?
}

fn show_main_window(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

/// Keeps the timeline in step with the folder: files deleted (or moved away) from
/// From iPhone disappear from the window within a few seconds.
fn watch_folder(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_secs(3)).await;
            let history = app.state::<AppState>().history.clone();
            let removed = tauri::async_runtime::spawn_blocking(move || history.remove_missing())
                .await
                .ok()
                .and_then(Result::ok)
                .unwrap_or_default();
            if !removed.is_empty() {
                let _ = app.emit("items-removed", &removed);
            }
        }
    });
}

fn watch_network(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let mut tick: u64 = 0;
        loop {
            tokio::time::sleep(Duration::from_secs(10)).await;
            tick += 1;
            let state = app.state::<AppState>();
            let now = net::lan_ipv4();
            let changed = {
                let mut ip = state.ip.lock().unwrap();
                let changed = *ip != now;
                *ip = now;
                changed
            };
            if changed {
                let receiving = state.receiver.lock().await.is_some();
                if receiving {
                    state.readvertise();
                }
                let _ = app.emit("status-changed", state.status(receiving));
            } else {
                // Another laptop had transfer.local when we started; try to take it back
                // (if that laptop has since closed, the iPhone can now reach this one).
                let lost = state.advertiser.lock().unwrap().as_ref().is_some_and(|a| a.alias_lost());
                if lost && tick % 3 == 0 && state.receiver.lock().await.is_some() {
                    state.readvertise();
                }
            }
        }
    });
}

fn setup(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let handle = app.handle().clone();
    let config_dir = app.path().app_config_dir()?;
    let host = hostname::get().map(|h| h.to_string_lossy().into_owned()).unwrap_or_else(|_| "Laptop".into());
    let config = config::load_or_create(&config_dir, &host)?;
    let dir = storage::target_dir(&app.path().document_dir()?);
    let history = Arc::new(History::open(&config_dir.join("history.db"))?);
    // Versions before 0.1.3 saved to Desktop/From iPhone: move those files (and the
    // timeline's links to them) into Documents/From iPhone.
    if let Ok(desktop) = app.path().desktop_dir() {
        if let Ok(moved) = storage::migrate_folder(&storage::target_dir(&desktop), &dir) {
            let _ = history.relocate(&moved);
        }
    }
    let _ = history.remove_missing();

    let notify_handle = handle.clone();
    let batcher = Batcher::new(
        Duration::from_millis(1500),
        Arc::new(move |files| {
            let focused = notify_handle
                .get_webview_window("main")
                .and_then(|w| w.is_focused().ok())
                .unwrap_or(false);
            if !focused {
                let _ = notify_handle
                    .notification()
                    .builder()
                    .title("Transfer")
                    .body(notify::batch_message(&files))
                    .show();
            }
        }),
    );

    app.manage(AppState {
        token: Mutex::new(config.token.clone()),
        config_dir: config_dir.clone(),
        config,
        dir,
        history,
        receiver: tokio::sync::Mutex::new(None),
        advertiser: Mutex::new(None),
        ip: Mutex::new(None),
        error: Mutex::new(None),
        batcher,
        pairing: Arc::default(),
        outbox: Arc::default(),
    });

    {
        use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};
        let shortcut = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::KeyT);
        #[cfg(target_os = "macos")]
        let shortcut = Shortcut::new(Some(Modifiers::SUPER | Modifiers::SHIFT), Code::KeyT);
        let _ = app.global_shortcut().on_shortcut(shortcut, |app, _, event| {
            if event.state() == ShortcutState::Pressed {
                show_main_window(app);
            }
        });
    }

    let start_handle = handle.clone();
    tauri::async_runtime::spawn(async move {
        start_inner(&start_handle).await;
    });
    watch_folder(handle.clone());
    watch_network(handle);
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // Must be first: opening Transfer again just brings the existing window forward.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| show_main_window(app)))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_drag::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(setup)
        .invoke_handler(tauri::generate_handler![
            get_status,
            start_receiving,
            stop_receiving,
            get_token,
            pair_qr,
            set_pairing,
            share_to_phone,
            clear_history,
            install_update,
            link_laptops,
            list_items,
            search,
            open_path,
            reveal_path,
            open_folder,
            open_url,
            copy_text,
            diagnose,
            fix_firewall,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
