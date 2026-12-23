use gimferro_core::{Storage, StorageSummary, Tag};
use gimferro_data::{StorageRepository, TagRepository};
use tauri::State;

use crate::error::{AppResult, err};
use crate::state::AppState;

#[tauri::command]
pub fn list_storages(state: State<'_, AppState>) -> AppResult<Vec<Storage>> {
    let db = state.db.lock().map_err(|_| err("database lock poisoned"))?;
    Ok(StorageRepository::new(db.conn()).list()?)
}

#[tauri::command]
pub fn storage_summaries(state: State<'_, AppState>) -> AppResult<Vec<StorageSummary>> {
    let db = state.db.lock().map_err(|_| err("database lock poisoned"))?;
    Ok(StorageRepository::new(db.conn()).summaries()?)
}

/// Insert when `id` is 0, update otherwise, and return the saved row.
#[tauri::command]
pub fn save_storage(state: State<'_, AppState>, storage: Storage) -> AppResult<Storage> {
    let db = state.db.lock().map_err(|_| err("database lock poisoned"))?;
    let repo = StorageRepository::new(db.conn());
    let mut storage = storage;
    if storage.id == 0 {
        let id = repo.insert(&storage)?;
        storage.id = id;
    } else {
        repo.update(&storage)?;
    }
    Ok(storage)
}

#[tauri::command]
pub fn delete_storage(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    let db = state.db.lock().map_err(|_| err("database lock poisoned"))?;
    Ok(StorageRepository::new(db.conn()).delete(id)?)
}

#[tauri::command]
pub fn list_tags(state: State<'_, AppState>) -> AppResult<Vec<Tag>> {
    let db = state.db.lock().map_err(|_| err("database lock poisoned"))?;
    Ok(TagRepository::new(db.conn()).list()?)
}

#[tauri::command]
pub fn set_tag_color(state: State<'_, AppState>, id: i64, color: Option<String>) -> AppResult<()> {
    let db = state.db.lock().map_err(|_| err("database lock poisoned"))?;
    Ok(TagRepository::new(db.conn()).set_color(id, color.as_deref())?)
}

#[tauri::command]
pub fn rename_tag(state: State<'_, AppState>, id: i64, name: String) -> AppResult<()> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(err("tag name cannot be empty"));
    }
    let db = state.db.lock().map_err(|_| err("database lock poisoned"))?;
    Ok(TagRepository::new(db.conn()).rename(id, trimmed)?)
}

#[tauri::command]
pub fn delete_tag(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    let db = state.db.lock().map_err(|_| err("database lock poisoned"))?;
    Ok(TagRepository::new(db.conn()).delete(id)?)
}
