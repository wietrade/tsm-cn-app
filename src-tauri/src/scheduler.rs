use crate::config::AppConfig;
use crate::sync;
use chrono::Local;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tokio::time::{interval, Duration};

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
            Self::run_scheduler(config, app_handle, is_running, last_sync_time, next_sync_time)
                .await;
        });

        println!("✓ Sync scheduler started");
    }

    pub fn stop(&self) {
        self.is_running.store(false, Ordering::SeqCst);
        println!("✓ Sync scheduler stopped");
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

    async fn run_scheduler(
        config: AppConfig,
        app_handle: tauri::AppHandle,
        is_running: Arc<AtomicBool>,
        last_sync_time: Arc<Mutex<Option<String>>>,
        next_sync_time: Arc<Mutex<Option<String>>>,
    ) {
        // 立即执行一次同步
        println!("🔄 Performing initial sync...");
        Self::perform_single_sync(&config, &app_handle, &last_sync_time).await;

        // 计算同步间隔
        let interval_minutes = config.interval.unwrap_or(15) as u64;
        let interval_duration = Duration::from_secs(interval_minutes * 60);

        let mut ticker = interval(interval_duration);

        loop {
            if !is_running.load(Ordering::SeqCst) {
                break;
            }

            ticker.tick().await;

            if !is_running.load(Ordering::SeqCst) {
                break;
            }

            // 检查是否自动同步仍然启用
            if let Ok(current_config) = AppConfig::load() {
                if !current_config.auto_sync {
                    println!("ℹ Auto sync is disabled, waiting...");
                    continue;
                }

                // 计算下次同步时间
                let now = Local::now();
                let next_time = now + chrono::Duration::seconds((interval_minutes * 60) as i64);
                *next_sync_time.lock().unwrap() = Some(next_time.format("%H:%M:%S").to_string());

                println!("🔄 Performing scheduled sync...");
                Self::perform_single_sync(&current_config, &app_handle, &last_sync_time).await;
            }
        }

        println!("✓ Sync scheduler stopped");
    }

    async fn perform_single_sync(
        config: &AppConfig,
        app_handle: &tauri::AppHandle,
        last_sync_time: &Arc<Mutex<Option<String>>>,
    ) {
        match sync::perform_sync(config).await {
            Ok(result) => {
                let now = Local::now();
                let time_str = now.format("%Y-%m-%d %H:%M:%S").to_string();
                *last_sync_time.lock().unwrap() = Some(time_str.clone());

                println!("✓ Sync completed successfully");
                println!("  - Uploaded: {}", result.uploaded);
                println!("  - Duplicate: {}", result.duplicate);
                println!("  - Skipped: {}", result.skipped);
                println!("  - Failed: {}", result.failed);

                // 发送事件到前端
                let _ = app_handle.emit_all("sync_completed", &result);

                // 发送通知（如果启用）
                Self::send_notification(app_handle, format!(
                    "✓ 同步完成 - 上传: {}, 重复: {}, 失败: {}",
                    result.uploaded, result.duplicate, result.failed
                ));
            }
            Err(e) => {
                eprintln!("✗ Sync failed: {}", e);

                // 发送事件到前端
                let _ = app_handle.emit_all("sync_failed", e.to_string());

                // 发送错误通知
                Self::send_notification(app_handle, format!("✗ 同步失败: {}", e));
            }
        }
    }

    fn send_notification(app_handle: &tauri::AppHandle, message: String) {
        // 使用系统通知（如果支持）
        #[cfg(not(target_os = "linux"))]
        {
            let _ = app_handle.shell_scope().execute(&message, &[]);
        }

        println!("📢 {}", message);
    }
}

impl Default for SyncScheduler {
    fn default() -> Self {
        Self::new()
    }
}
