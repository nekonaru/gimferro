use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use chrono::{DateTime, Utc};
use gimferro_data::{AppSettings, BackupService, DataPaths, Database};
use serde::Serialize;

/// A game process that is currently running, tracked by the launcher.
#[derive(Debug, Clone, Serialize)]
pub struct SessionInfo {
    pub session_id: i64,
    pub game_id: i64,
    pub game_name: String,
    pub started_at: DateTime<Utc>,
    pub source: String,
}

pub struct AppState {
    pub db: Mutex<Database>,
    pub paths: DataPaths,
    pub settings: Mutex<AppSettings>,
    pub sessions: Mutex<HashMap<i64, SessionInfo>>,
    pub quitting: AtomicBool,
}

impl AppState {
    pub fn settings_snapshot(&self) -> AppSettings {
        self.settings
            .lock()
            .map(|settings| settings.clone())
            .unwrap_or_default()
    }

    pub fn backup_service(&self) -> BackupService {
        BackupService::new(self.paths.backups_dir())
            .with_max_backups(self.settings_snapshot().backup_retention)
    }

    pub fn is_quitting(&self) -> bool {
        self.quitting.load(Ordering::SeqCst)
    }

    pub fn begin_quit(&self) {
        self.quitting.store(true, Ordering::SeqCst);
    }
}
