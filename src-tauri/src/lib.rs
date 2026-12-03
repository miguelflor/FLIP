mod cache;
mod commands;
mod constants;
mod downloads;
mod errors;
mod parser;
mod request;
mod session;
mod settings;
mod types;
mod utils;

use std::collections::HashMap;

use cache::setup_cache;
use parking_lot::Mutex;
use serde::Deserialize;
use session::ClipClient;
use tauri::Manager;

#[derive(Deserialize)]
struct Config {
    logging: bool,
}

// Session data stored in app state
pub struct Session {
    pub client: ClipClient,
    pub aluno_ids: HashMap<String, String>,
}

pub struct AppState {
    pub sessions: Mutex<HashMap<String, Session>>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            sessions: Mutex::new(HashMap::new()),
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let config: Config = std::fs::read_to_string("config.json")
        .ok()
        .and_then(|content| serde_json::from_str(&content).ok())
        .unwrap_or(Config { logging: false });

    let mut builder = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            setup_cache(app)?;
            let settings = app.path().app_config_dir()?.join("settings.json");
            app.manage(settings::SettingsStore::load(settings));
            Ok(())
        })
        .manage(AppState::default())
        .manage(settings::UiLanguage::default());

    // Updates come from the GitHub releases, see plugins.updater in tauri.conf.json
    #[cfg(desktop)]
    {
        builder = builder
            .plugin(tauri_plugin_updater::Builder::new().build())
            .plugin(tauri_plugin_process::init());
    }

    if config.logging {
        builder = builder.plugin(tauri_plugin_log::Builder::default().build());
    }

    builder
        .invoke_handler(tauri::generate_handler![
            commands::login,
            commands::auto_login,
            commands::logout,
            commands::saved_login,
            commands::forget_login,
            commands::open_clip,
            commands::get_student_info,
            commands::get_chairs,
            commands::get_available_years,
            commands::download_course,
            commands::list_files,
            commands::download_file,
            commands::save_download,
            commands::get_schedule,
            commands::get_tests,
            commands::reset_cache,
            commands::set_language,
            commands::get_download_dir,
            commands::change_download_dir
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
