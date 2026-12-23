use chrono::{DateTime, Utc};
use gimferro_core::{Game, GameStatus, Tag};
use gimferro_data::{
    ActivityRepository, GameFilter, GameRepository, HistoryRepository, SessionRepository,
    TagRepository,
};
use serde::Serialize;
use tauri::State;

use crate::error::{AppResult, err};
use crate::state::AppState;

fn lock_db(state: &AppState) -> AppResult<std::sync::MutexGuard<'_, gimferro_data::Database>> {
    state.db.lock().map_err(|_| err("database lock poisoned"))
}

#[derive(Debug, Serialize)]
pub struct SessionRow {
    pub started_at: DateTime<Utc>,
    pub duration_seconds: i64,
}

#[derive(Debug, Serialize)]
pub struct GameDetail {
    pub game: Game,
    pub tags: Vec<Tag>,
    pub sessions: Vec<SessionRow>,
    pub history: Vec<gimferro_core::RiwayatEntry>,
}

#[tauri::command]
pub fn list_games(state: State<'_, AppState>, filter: GameFilter) -> AppResult<Vec<Game>> {
    let db = lock_db(&state)?;
    Ok(GameRepository::new(db.conn()).list(&filter)?)
}

#[tauri::command]
pub fn get_game(state: State<'_, AppState>, id: i64) -> AppResult<Option<Game>> {
    let db = lock_db(&state)?;
    Ok(GameRepository::new(db.conn()).get(id)?)
}

#[tauri::command]
pub fn game_detail(state: State<'_, AppState>, id: i64) -> AppResult<GameDetail> {
    let db = lock_db(&state)?;
    let game = GameRepository::new(db.conn())
        .get(id)?
        .ok_or_else(|| err(format!("game {id} not found")))?;
    let tags = TagRepository::new(db.conn()).tags_for_game(id)?;
    let sessions = SessionRepository::new(db.conn())
        .for_game(id, 20)?
        .into_iter()
        .map(|(started_at, duration_seconds)| SessionRow {
            started_at,
            duration_seconds,
        })
        .collect();
    let history = HistoryRepository::new(db.conn()).for_game(id)?;
    Ok(GameDetail {
        game,
        tags,
        sessions,
        history,
    })
}

#[tauri::command]
pub fn create_game(state: State<'_, AppState>, game: Game) -> AppResult<Game> {
    let db = lock_db(&state)?;
    let repo = GameRepository::new(db.conn());
    let mut game = game;
    game.id = 0;
    let id = repo.insert(&game)?;
    ActivityRepository::new(db.conn()).log("create", Some(id), "game created", None, None)?;
    repo.get(id)?
        .ok_or_else(|| err("game disappeared after insert"))
}

#[tauri::command]
pub fn update_game(state: State<'_, AppState>, game: Game) -> AppResult<Game> {
    let db = lock_db(&state)?;
    let repo = GameRepository::new(db.conn());
    let before = repo
        .get(game.id)?
        .ok_or_else(|| err(format!("game {} not found", game.id)))?;
    repo.update(&game)?;
    ActivityRepository::new(db.conn()).log(
        "update",
        Some(game.id),
        "game updated",
        Some(&serde_json::to_string(&before)?),
        Some(&serde_json::to_string(&game)?),
    )?;
    Ok(game)
}

#[tauri::command]
pub fn delete_games(state: State<'_, AppState>, ids: Vec<i64>) -> AppResult<usize> {
    let db = lock_db(&state)?;
    let repo = GameRepository::new(db.conn());
    let names: Vec<String> = ids
        .iter()
        .filter_map(|id| repo.get(*id).ok().flatten())
        .map(|game| game.nama)
        .collect();
    let removed = repo.delete_many(&ids)?;
    ActivityRepository::new(db.conn()).log(
        "delete",
        None,
        &format!("{} game(s) deleted: {}", removed, names.join(", ")),
        None,
        None,
    )?;
    Ok(removed)
}

#[tauri::command]
pub fn move_games(
    state: State<'_, AppState>,
    ids: Vec<i64>,
    target: Option<i64>,
) -> AppResult<usize> {
    let db = lock_db(&state)?;
    let moved = GameRepository::new(db.conn()).move_many(&ids, target)?;
    ActivityRepository::new(db.conn()).log(
        "move",
        None,
        &format!("{moved} game(s) moved to storage {target:?}"),
        None,
        None,
    )?;
    Ok(moved)
}

#[tauri::command]
pub fn set_status(
    state: State<'_, AppState>,
    ids: Vec<i64>,
    status: GameStatus,
) -> AppResult<usize> {
    let db = lock_db(&state)?;
    let changed = GameRepository::new(db.conn()).set_status_many(&ids, status)?;
    ActivityRepository::new(db.conn()).log(
        "status",
        None,
        &format!("{changed} game(s) set to {}", status.as_db()),
        None,
        None,
    )?;
    Ok(changed)
}

#[tauri::command]
pub fn set_favorite(state: State<'_, AppState>, id: i64, favorite: bool) -> AppResult<()> {
    let db = lock_db(&state)?;
    GameRepository::new(db.conn()).set_favorite(id, favorite)?;
    Ok(())
}

#[tauri::command]
pub fn set_game_path(state: State<'_, AppState>, id: i64, path: String) -> AppResult<Game> {
    let db = lock_db(&state)?;
    let repo = GameRepository::new(db.conn());
    let mut game = repo
        .get(id)?
        .ok_or_else(|| err(format!("game {id} not found")))?;
    let before = game.clone();
    game.path_exe = if path.trim().is_empty() {
        None
    } else {
        Some(path.trim().to_string())
    };
    repo.update(&game)?;
    ActivityRepository::new(db.conn()).log(
        "path",
        Some(id),
        "launch path changed",
        Some(&serde_json::to_string(&before)?),
        Some(&serde_json::to_string(&game)?),
    )?;
    Ok(game)
}

#[tauri::command]
pub fn split_version(state: State<'_, AppState>, id: i64) -> AppResult<Game> {
    let db = lock_db(&state)?;
    let repo = GameRepository::new(db.conn());
    let mut game = repo
        .get(id)?
        .ok_or_else(|| err(format!("game {id} not found")))?;
    let before = game.clone();
    let (name, version) = gimferro_core::rules::split_version(&game.nama);
    if version.is_none() {
        return Err(err("no trailing version found in the name"));
    }
    game.nama = name;
    game.versi = version;
    repo.update(&game)?;
    ActivityRepository::new(db.conn()).log(
        "split-version",
        Some(id),
        "version split from the name",
        Some(&serde_json::to_string(&before)?),
        Some(&serde_json::to_string(&game)?),
    )?;
    Ok(game)
}

#[tauri::command]
pub fn set_game_tags(
    state: State<'_, AppState>,
    id: i64,
    tags: Vec<String>,
) -> AppResult<Vec<Tag>> {
    let db = lock_db(&state)?;
    let tag_repo = TagRepository::new(db.conn());
    let map = tag_repo.ensure_many(tags)?;
    let ids: Vec<i64> = map.values().copied().collect();
    tag_repo.set_tags(id, &ids)?;
    Ok(tag_repo.tags_for_game(id)?)
}

#[tauri::command]
pub fn duplicate_groups(state: State<'_, AppState>) -> AppResult<Vec<Vec<Game>>> {
    let db = lock_db(&state)?;
    Ok(GameRepository::new(db.conn()).duplicate_groups()?)
}

#[tauri::command]
pub fn merge_games(
    state: State<'_, AppState>,
    keeper_id: i64,
    other_ids: Vec<i64>,
) -> AppResult<Game> {
    let db = lock_db(&state)?;
    let keeper = GameRepository::new(db.conn()).merge(keeper_id, &other_ids)?;
    ActivityRepository::new(db.conn()).log(
        "merge",
        Some(keeper_id),
        &format!("{} game(s) merged into {keeper_id}", other_ids.len()),
        None,
        None,
    )?;
    Ok(keeper)
}

#[tauri::command]
pub fn list_activity(
    state: State<'_, AppState>,
    limit: u32,
) -> AppResult<Vec<gimferro_data::ActivityEntry>> {
    let db = lock_db(&state)?;
    Ok(ActivityRepository::new(db.conn()).list(limit)?)
}

/// Restore the snapshot stored before an edit.
#[tauri::command]
pub fn undo_activity(state: State<'_, AppState>, id: i64) -> AppResult<Game> {
    let db = lock_db(&state)?;
    let activity = ActivityRepository::new(db.conn())
        .get(id)?
        .ok_or_else(|| err(format!("activity {id} not found")))?;
    let before_json = activity
        .before_json
        .ok_or_else(|| err("this activity entry cannot be undone"))?;
    let before: Game = serde_json::from_str(&before_json)
        .map_err(|_| err("the stored snapshot is not readable"))?;
    let repo = GameRepository::new(db.conn());
    let current = repo.get(before.id)?;
    if current.is_none() {
        return Err(err("the game no longer exists"));
    }
    repo.update(&before)?;
    let previous_json = current.as_ref().map(serde_json::to_string).transpose()?;
    let restored_json = serde_json::to_string(&before)?;
    ActivityRepository::new(db.conn()).log(
        "undo",
        Some(before.id),
        &format!("undo of activity {id}"),
        previous_json.as_deref(),
        Some(&restored_json),
    )?;
    Ok(before)
}
