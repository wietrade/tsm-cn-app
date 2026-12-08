#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

mod config;
mod sync;
mod scheduler;

use config::AppConfig;
use scheduler::SyncScheduler;
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tauri::State;

#[derive(Debug, Serialize, Deserialize, Clone)]
struct AccountInfo {
    id: String,
    realm_key: String,
    region_key: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct SyncResult {
    uploaded: usize,
    duplicate: usize,
    skipped: usize,
    failed: usize,
}

#[derive(Debug)]
struct AppState {
    config: Option<AppConfig>,
    syncing: bool,
    scheduler: SyncScheduler,
}

#[tauri::command]
async fn load_config() -> Result<Option<AppConfig>, String> {
    AppConfig::load().map_err(|e| e.to_string())
}

#[tauri::command]
async fn save_config(config: AppConfig) -> Result<(), String> {
    config.save().map_err(|e| e.to_string())
}

#[tauri::command]
async fn detect_game_dir() -> Result<Option<String>, String> {
    sync::detect_game_dir().await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn detect_accounts(wow_dir: String) -> Result<Vec<AccountInfo>, String> {
    sync::detect_accounts(&wow_dir).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn start_sync(config: AppConfig, state: State<'_, Mutex<AppState>>) -> Result<SyncResult, String> {
    {
        let mut app_state = state.lock().unwrap();
        if app_state.syncing {
            return Err("已有同步在进行中".to_string());
        }
        app_state.syncing = true;
        app_state.config = Some(config.clone());
    }

    let result = sync::perform_sync(&config).await
        .map_err(|e| e.to_string());

    state.lock().unwrap().syncing = false;

    result
}

#[tauri::command]
async fn start_auto_sync(config: AppConfig, state: State<'_, Mutex<AppState>>, app: tauri::AppHandle) -> Result<(), String> {
    let mut app_state = state.lock().unwrap();
    app_state.config = Some(config.clone());

    // 克隆调度器用于启动
    let scheduler = app_state.scheduler.clone();
    drop(app_state); // 释放锁

    // 在后台启动调度器
    scheduler.start(config, app);

    Ok(())
}

#[tauri::command]
async fn stop_auto_sync(state: State<'_, Mutex<AppState>>) -> Result<(), String> {
    let app_state = state.lock().unwrap();
    app_state.scheduler.stop();
    Ok(())
}

#[tauri::command]
async fn get_scheduler_status(state: State<'_, Mutex<AppState>>) -> Result<SchedulerStatus, String> {
    let app_state = state.lock().unwrap();
    Ok(SchedulerStatus {
        is_running: app_state.scheduler.is_running(),
        last_sync_time: app_state.scheduler.get_last_sync_time(),
        next_sync_time: app_state.scheduler.get_next_sync_time(),
    })
}

#[derive(Debug, Serialize, Deserialize)]
struct SchedulerStatus {
    is_running: bool,
    last_sync_time: Option<String>,
    next_sync_time: Option<String>,
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(Mutex::new(AppState {
            config: None,
            syncing: false,
            scheduler: SyncScheduler::new(),
        }))
        .invoke_handler(tauri::generate_handler![
            load_config,
            save_config,
            detect_game_dir,
            detect_accounts,
            start_sync,
            start_auto_sync,
            stop_auto_sync,
            get_scheduler_status,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
