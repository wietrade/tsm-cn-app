use crate::config::AppConfig;
use crate::sync;
use chrono::Local;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tauri::Emitter;
use tokio::time::{interval, Duration};

/// 游戏进程轮询周期（用于发现「退出游戏」）
const GAME_POLL_SECS: u64 = 5;
/// 数据巡检的默认周期（分钟），可用配置里的 interval 覆盖
const DEFAULT_CHECK_MINUTES: u64 = 5;

#[derive(Debug, Clone)]
pub struct SyncScheduler {
    is_running: Arc<AtomicBool>,
    last_sync_time: Arc<Mutex<Option<String>>>,
    next_sync_time: Arc<Mutex<Option<String>>>,
}

impl SyncScheduler {
    pub fn new() -> Self {
        Self {
            is_running: Arc::new(AtomicBool::new(false)),
            last_sync_time: Arc::new(Mutex::new(None)),
            next_sync_time: Arc::new(Mutex::new(None)),
        }
    }

    pub fn start(&self, config: AppConfig, app_handle: tauri::AppHandle) {
        if self.is_running.load(Ordering::SeqCst) {
            eprintln!("Scheduler already running");
            return;
        }

        self.is_running.store(true, Ordering::SeqCst);

        let is_running = Arc::clone(&self.is_running);
        let last_sync_time = Arc::clone(&self.last_sync_time);
        let next_sync_time = Arc::clone(&self.next_sync_time);

        tokio::spawn(async move {
            Self::run_watcher(config, app_handle, is_running, last_sync_time, next_sync_time).await;
        });

        println!("✓ 后台自动同步已启动");
    }

    pub fn stop(&self) {
        self.is_running.store(false, Ordering::SeqCst);
        println!("✓ 后台自动同步已停止");
    }

    pub fn is_running(&self) -> bool {
        self.is_running.load(Ordering::SeqCst)
    }

    pub fn get_last_sync_time(&self) -> Option<String> {
        self.last_sync_time.lock().unwrap().clone()
    }

    pub fn get_next_sync_time(&self) -> Option<String> {
        self.next_sync_time.lock().unwrap().clone()
    }

    async fn run_watcher(
        config: AppConfig,
        app_handle: tauri::AppHandle,
        is_running: Arc<AtomicBool>,
        last_sync_time: Arc<Mutex<Option<String>>>,
        next_sync_time: Arc<Mutex<Option<String>>>,
    ) {
        let check_minutes = if config.interval == 0 { DEFAULT_CHECK_MINUTES } else { config.interval as u64 };
        let check_period = Duration::from_secs(check_minutes.max(1) * 60);

        // 1) 启动就先拉一次最新行情（不需要用户操作）
        let mut uploaded_signature = sync::last_uploaded_signature();
        let current_signature = sync::scan_signature(&config.wow_dir);

        if current_signature.is_some() && current_signature != uploaded_signature {
            Self::run_full_sync(&config, &app_handle, &last_sync_time, "启动时发现未上传的扫描数据").await;
            uploaded_signature = current_signature;
        } else {
            Self::run_pull_only(&config, &app_handle).await;
        }

        let mut next_check_at = tokio::time::Instant::now() + check_period;
        *next_sync_time.lock().unwrap() = Some(
            (Local::now() + chrono::Duration::minutes(check_minutes as i64))
                .format("%H:%M:%S")
                .to_string(),
        );

        let mut ticker = interval(Duration::from_secs(GAME_POLL_SECS));
        let mut game_was_running = sync::game_running();

        loop {
            ticker.tick().await;
            if !is_running.load(Ordering::SeqCst) {
                break;
            }

            // 用户可在设置里随时关掉自动同步
            let current_config = match AppConfig::load() {
                Ok(Some(config)) => config,
                _ => config.clone(),
            };
            if !current_config.auto_sync {
                continue;
            }

            // 2) 游戏刚退出 -> 立刻上传这次扫描
            let game_now_running = sync::game_running();
            if !game_was_running && game_now_running {
                println!("🎮 检测到游戏启动，退出后会自动同步");
            }
            if game_was_running && !game_now_running {
                println!("🎮 检测到游戏已退出，立即同步");
                Self::run_full_sync(&current_config, &app_handle, &last_sync_time, "游戏已退出").await;
                uploaded_signature = sync::scan_signature(&current_config.wow_dir);
                game_was_running = game_now_running;
                next_check_at = tokio::time::Instant::now() + check_period;
                continue;
            }
            game_was_running = game_now_running;

            // 3) 每隔 N 分钟巡检：有新扫描就上传，没有就只拉最新行情
            if tokio::time::Instant::now() >= next_check_at {
                let signature = sync::scan_signature(&current_config.wow_dir);
                let has_new = signature.is_some() && signature != uploaded_signature;
                if has_new {
                    Self::run_full_sync(&current_config, &app_handle, &last_sync_time, "检测到新扫描数据").await;
                    uploaded_signature = signature;
                } else {
                    Self::run_pull_only(&current_config, &app_handle).await;
                }

                next_check_at = tokio::time::Instant::now() + check_period;
                let next_time = Local::now() + chrono::Duration::minutes(check_minutes as i64);
                *next_sync_time.lock().unwrap() = Some(next_time.format("%H:%M:%S").to_string());
            }
        }

        println!("✓ 后台自动同步已停止");
    }

    async fn run_full_sync(
        config: &AppConfig,
        app_handle: &tauri::AppHandle,
        last_sync_time: &Arc<Mutex<Option<String>>>,
        reason: &str,
    ) {
        println!("🔄 自动同步（{reason}）");
        match sync::perform_sync(config).await {
            Ok(result) => {
                *last_sync_time.lock().unwrap() = Some(Local::now().format("%Y-%m-%d %H:%M:%S").to_string());
                let _ = app_handle.emit("auto_sync_completed", &result);
                println!(
                    "✓ 自动同步完成 - 上传: {}, 重复: {}, 失败: {}",
                    result.uploaded, result.duplicate, result.failed
                );
            }
            Err(err) => {
                let message = err.to_string();
                let _ = app_handle.emit("auto_sync_failed", message.clone());
                eprintln!("✗ 自动同步失败: {message}");
            }
        }
    }

    async fn run_pull_only(config: &AppConfig, app_handle: &tauri::AppHandle) {
        match sync::pull_appdata(config).await {
            Ok(bytes) => {
                let _ = app_handle.emit("auto_pull_completed", bytes);
                println!("✓ 已刷新行情数据（{bytes} 字节）");
            }
            Err(err) => {
                let _ = app_handle.emit("auto_sync_failed", err.clone());
                println!("ℹ 刷新行情跳过: {err}");
            }
        }
    }
}

impl Default for SyncScheduler {
    fn default() -> Self {
        Self::new()
    }
}