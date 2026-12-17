pub mod auth;
pub mod config;
pub mod diagnostics;
pub mod discovery;
pub mod history;
pub mod net;
pub mod notify;
pub mod qr;
pub mod receiver;
pub mod storage;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
