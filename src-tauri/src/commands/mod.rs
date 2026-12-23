pub mod data;
pub mod games;
pub mod library;
pub mod system;

use gimferro_core::{Storage, StorageSummary};
use gimferro_data::{AppSettings, StorageRepository};
use serde::Serialize;
use tauri::{AppHandle, State};

use crate::error::{AppResult, err};
use crate::state::{AppState, SessionInfo};

/// Everything the UI needs on first paint, in one round trip.
#[derive(Debug, Serialize)]
pub struct Bootstrap {
    pub settings: AppSettings,
    pub storages: Vec<Storage>,
    pub summaries: Vec<StorageSummary>,
    pub sessions: Vec<SessionInfo>,
    pub version: String,
    pub data_root: String,
}

#[tauri::command]
pub fn bootstrap(app: AppHandle, state: State<'_, AppState>) -> AppResult<Bootstrap> {
    let settings = state.settings_snapshot();
    let (storages, summaries) = {
        let db = state.db.lock().map_err(|_| err("database lock poisoned"))?;
        let repo = StorageRepository::new(db.conn());
        (repo.list()?, repo.summaries()?)
    };
    let mut sessions: Vec<SessionInfo> = state
        .sessions
        .lock()
        .map(|sessions| sessions.values().cloned().collect())
        .unwrap_or_default();
    sessions.sort_by_key(|session| session.started_at);

    Ok(Bootstrap {
        settings,
        storages,
        summaries,
        sessions,
        version: app.package_info().version.to_string(),
        data_root: state.paths.root().display().to_string(),
    })
}
