#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

mod config;
mod sync;
mod scheduler;
mod versions;
mod addons;
mod update;

use config::AppConfig;
use scheduler::SyncScheduler;
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{Manager, State, WindowEvent};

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
async fn start_sync(mut config: AppConfig, state: State<'_, Mutex<AppState>>) -> Result<SyncResult, String> {
    config.apply_builtin_credentials();
    if config.api_key.is_empty() {
        return Err("程序内置 API 密钥缺失：编译时需要设置环境变量 TSM_CN_API_KEY".to_string());
    }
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
async fn start_auto_sync(mut config: AppConfig, state: State<'_, Mutex<AppState>>, app: tauri::AppHandle) -> Result<(), String> {
    config.apply_builtin_credentials();
    if config.api_key.is_empty() {
        return Err("程序内置 API 密钥缺失：编译时需要设置环境变量 TSM_CN_API_KEY".to_string());
    }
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

#[derive(Debug, Serialize, Deserialize, Clone)]
struct SchedulerStatus {
    is_running: bool,
    last_sync_time: Option<String>,
    next_sync_time: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct DetectedVersion {
    key: String,
    dir: String,
}

#[tauri::command]
fn list_versions() -> Vec<versions::GameVersion> {
    versions::list()
}

#[tauri::command]
fn detect_version(exe_path: String) -> Result<DetectedVersion, String> {
    let (key, dir) = versions::detect_from_exe(&exe_path)?;
    Ok(DetectedVersion { key, dir })
}

#[tauri::command]
async fn check_addons(exe_path: String) -> Result<addons::AddonCheck, String> {
    if exe_path.trim().is_empty() {
        return Err("请先选择游戏目录".to_string());
    }
    Ok(addons::check(&exe_path).await)
}

#[tauri::command]
async fn update_addon(exe_path: String, addon_id: String) -> Result<addons::AddonCheck, String> {
    if exe_path.trim().is_empty() {
        return Err("请先选择游戏目录".to_string());
    }
    addons::install_and_recheck(&exe_path, &addon_id).await
}

#[tauri::command]
fn app_version() -> String {
    update::CURRENT_VERSION.to_string()
}

#[tauri::command]
async fn check_app_update() -> Result<update::AppUpdateInfo, String> {
    Ok(update::check().await)
}

fn show_main_window(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let show_item = MenuItem::with_id(app, "show", "显示主窗口", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show_item, &quit_item])?;

            let icon = app
                .default_window_icon()
                .cloned()
                .ok_or_else(|| "缺少窗口图标，无法创建托盘图标")?;

            TrayIconBuilder::with_id("main-tray")
                .icon(icon)
                .tooltip("TSM CN App")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id().as_ref() {
                    "show" => show_main_window(app),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        show_main_window(tray.app_handle());
                    }
                })
                .build(app)?;

            // 启动后台自动同步：开箱即用，不需要用户点任何按钮
            //   · 启动即拉取最新行情
            //   · 每 N 分钟（默认 5）检查是否有新扫描 -> 有就上传
            //   · 检测到游戏退出 -> 立刻上传
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let config = match AppConfig::load() {
                    Ok(Some(config)) => config,
                    _ => return,
                };
                if !config.auto_sync || config.wow_dir.trim().is_empty() {
                    return;
                }
                if let Some(state) = handle.try_state::<Mutex<AppState>>() {
                    let scheduler = state.lock().unwrap().scheduler.clone();
                    state.lock().unwrap().config = Some(config.clone());
                    scheduler.start(config, handle.clone());
                }
            });

            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                // 配置里选了“最小化到托盘”就只隐藏窗口，否则按默认关闭（退出）
                let hide_to_tray = AppConfig::load()
                    .ok()
                    .flatten()
                    .map(|config| config.close_action == "tray")
                    .unwrap_or(false);
                if hide_to_tray {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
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
            list_versions,
            detect_version,
            check_addons,
            update_addon,
            check_app_update,
            app_version,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
