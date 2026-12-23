use std::collections::{HashMap, HashSet};
use std::path::Path;

use chrono::{DateTime, Utc};
use gimferro_core::Game;
use gimferro_core::rules::normalize_name;
use gimferro_data::{ActivityRepository, GameRepository, StorageRepository, TagRepository};
use gimferro_excel::{
    CsvImportPreview, ImportMode, ImportPreview, ImportResult, export_csv as write_csv,
    export_workbook, preview_csv,
};
use serde::Serialize;
use tauri::State;

use crate::error::{AppResult, err};
use crate::state::AppState;

#[derive(Debug, Serialize)]
pub struct BackupInfo {
    pub path: String,
    pub file_name: String,
    pub size_bytes: u64,
    pub modified: Option<String>,
}

fn lock_db(state: &AppState) -> AppResult<std::sync::MutexGuard<'_, gimferro_data::Database>> {
    state.db.lock().map_err(|_| err("database lock poisoned"))
}

fn storage_ids_by_name(conn: &rusqlite::Connection) -> AppResult<HashMap<String, i64>> {
    Ok(StorageRepository::new(conn)
        .list()?
        .into_iter()
        .map(|storage| (storage.nama.to_lowercase(), storage.id))
        .collect())
}

#[tauri::command]
pub fn preview_excel(path: String) -> AppResult<ImportPreview> {
    Ok(gimferro_excel::preview(Path::new(&path))?)
}

#[tauri::command]
pub fn commit_excel(
    state: State<'_, AppState>,
    preview: ImportPreview,
    mode: ImportMode,
) -> AppResult<ImportResult> {
    let db = lock_db(&state)?;
    let backup = state.backup_service().create(&db)?;
    let conn = db.conn();
    let tx = conn.unchecked_transaction()?;

    let mut storages_added: i64 = 0;
    let mut games_added: i64 = 0;
    let mut skipped: i64 = 0;
    let mut sheet_to_storage: HashMap<String, i64> = HashMap::new();

    if mode == ImportMode::GantiSemua {
        tx.execute_batch("DELETE FROM riwayat; DELETE FROM game; DELETE FROM storage;")?;
    } else {
        sheet_to_storage = storage_ids_by_name(&tx)?;
    }

    for preview_storage in &preview.storages {
        let key = preview_storage.sheet_name.to_lowercase();
        if let Some(id) = sheet_to_storage.get(&key) {
            sheet_to_storage.insert(key, *id);
            continue;
        }
        let mut storage = preview_storage.storage.clone();
        storage.id = 0;
        let id = StorageRepository::new(&tx).insert(&storage)?;
        sheet_to_storage.insert(key, id);
        storages_added += 1;
    }

    let repo = GameRepository::new(&tx);
    let mut existing: HashSet<(String, Option<i64>)> = if mode == ImportMode::Gabung {
        repo.all()?
            .into_iter()
            .map(|game| (normalize_name(&game.nama), game.storage_id))
            .collect()
    } else {
        HashSet::new()
    };

    for row in &preview.games {
        let mut game = row.game.clone();
        game.id = 0;
        game.storage_id = sheet_to_storage
            .get(&row.sheet_name.to_lowercase())
            .copied();
        let key = (normalize_name(&game.nama), game.storage_id);
        if !existing.insert(key) {
            skipped += 1;
            continue;
        }
        repo.insert(&game)?;
        games_added += 1;
    }

    tx.commit()?;

    ActivityRepository::new(conn).log(
        "import-excel",
        None,
        &format!("{mode:?}: {storages_added} storage(s), {games_added} game(s), {skipped} skipped"),
        None,
        None,
    )?;

    Ok(ImportResult {
        storages_added,
        games_added,
        games_skipped_as_duplicate: skipped,
        ringkasan: preview.ringkasan,
        backup_path: Some(backup.display().to_string()),
    })
}

#[tauri::command]
pub fn commit_csv(
    state: State<'_, AppState>,
    preview: CsvImportPreview,
) -> AppResult<ImportResult> {
    let db = lock_db(&state)?;
    let backup = state.backup_service().create(&db)?;
    let conn = db.conn();
    let tx = conn.unchecked_transaction()?;

    let storages = storage_ids_by_name(&tx)?;
    let repo = GameRepository::new(&tx);
    let mut existing: HashSet<(String, Option<i64>)> = repo
        .all()?
        .into_iter()
        .map(|game| (normalize_name(&game.nama), game.storage_id))
        .collect();

    let mut games_added: i64 = 0;
    let mut skipped: i64 = 0;
    let mut pending_tags: Vec<(i64, Vec<String>)> = Vec::new();

    for row in &preview.rows {
        let storage_id = row
            .storage_name
            .as_ref()
            .and_then(|name| storages.get(&name.to_lowercase()).copied());
        let key = (normalize_name(&row.nama), storage_id);
        if !existing.insert(key) {
            skipped += 1;
            continue;
        }
        let mut game = Game::new(row.nama.clone(), row.ukuran_gb, row.status);
        game.versi = row.versi.clone();
        game.storage_id = storage_id;
        game.selesai_main = row.selesai;
        let id = repo.insert(&game)?;
        if !row.tags.is_empty() {
            pending_tags.push((id, row.tags.clone()));
        }
        games_added += 1;
    }

    let tag_repo = TagRepository::new(&tx);
    for (game_id, names) in pending_tags {
        let map = tag_repo.ensure_many(names)?;
        let ids: Vec<i64> = map.values().copied().collect();
        tag_repo.set_tags(game_id, &ids)?;
    }

    tx.commit()?;

    ActivityRepository::new(conn).log(
        "import-csv",
        None,
        &format!("{games_added} game(s), {skipped} skipped"),
        None,
        None,
    )?;

    Ok(ImportResult {
        storages_added: 0,
        games_added,
        games_skipped_as_duplicate: skipped,
        ringkasan: None,
        backup_path: Some(backup.display().to_string()),
    })
}

#[tauri::command]
pub fn export_excel(state: State<'_, AppState>, path: String) -> AppResult<String> {
    let db = lock_db(&state)?;
    let storages = StorageRepository::new(db.conn()).list()?;
    let games = GameRepository::new(db.conn()).all()?;
    drop(db);
    export_workbook(Path::new(&path), &storages, &games)?;
    Ok(path)
}

#[tauri::command]
pub fn export_csv(state: State<'_, AppState>, path: String) -> AppResult<String> {
    let db = lock_db(&state)?;
    let storages = StorageRepository::new(db.conn()).list()?;
    let games = GameRepository::new(db.conn()).all()?;
    let ids: Vec<i64> = games.iter().map(|game| game.id).collect();
    let tags = TagRepository::new(db.conn()).tags_for_games(&ids)?;
    drop(db);
    write_csv(Path::new(&path), &storages, &games, &tags)?;
    Ok(path)
}

#[tauri::command]
pub fn preview_csv_file(path: String) -> AppResult<CsvImportPreview> {
    Ok(preview_csv(Path::new(&path))?)
}

#[tauri::command]
pub fn create_backup(state: State<'_, AppState>) -> AppResult<String> {
    let db = lock_db(&state)?;
    let path = state.backup_service().create(&db)?;
    Ok(path.display().to_string())
}

#[tauri::command]
pub fn list_backups(state: State<'_, AppState>) -> AppResult<Vec<BackupInfo>> {
    let service = state.backup_service();
    let mut result = Vec::new();
    for path in service.list() {
        let metadata = std::fs::metadata(&path).ok();
        result.push(BackupInfo {
            file_name: path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default(),
            path: path.display().to_string(),
            size_bytes: metadata.as_ref().map(|m| m.len()).unwrap_or(0),
            modified: metadata.and_then(|m| m.modified().ok()).map(|time| {
                let utc: DateTime<Utc> = time.into();
                utc.format("%Y-%m-%d %H:%M").to_string()
            }),
        });
    }
    Ok(result)
}

#[tauri::command]
pub fn restore_backup(state: State<'_, AppState>, path: String) -> AppResult<String> {
    let safety = {
        let mut db = lock_db(&state)?;
        let safety = state.backup_service().restore(&mut db, &path)?;
        // A restored file may come from an older GimDeks build: apply any
        // migration it is missing before the UI reads it.
        db.ensure_created()?;
        safety
    };
    // Drop the database lock before touching sessions, same order as the
    // launcher, so a finishing session cannot deadlock with a restore.
    if let Ok(mut sessions) = state.sessions.lock() {
        sessions.clear();
    }
    Ok(safety.display().to_string())
}
