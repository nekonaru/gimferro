use std::collections::HashMap;
use std::path::Path;
use std::process::Command;

use chrono::Utc;
use gimferro_core::rules::{effective_limit, normalize_name, pack_games};
use gimferro_core::{Game, GameStatus, StorageSummary, StorageType};
use gimferro_data::{AppSettings, GameRepository, SessionRepository, StorageRepository};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};
use walkdir::{DirEntry, WalkDir};

use crate::error::{AppResult, err};
use crate::state::{AppState, SessionInfo};

fn lock_db(state: &AppState) -> AppResult<std::sync::MutexGuard<'_, gimferro_data::Database>> {
    state.db.lock().map_err(|_| err("database lock poisoned"))
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> AppResult<AppSettings> {
    Ok(state.settings_snapshot())
}

#[tauri::command]
pub fn save_settings(state: State<'_, AppState>, settings: AppSettings) -> AppResult<AppSettings> {
    settings.save(&state.paths)?;
    if let Ok(mut current) = state.settings.lock() {
        *current = settings.clone();
    }
    Ok(settings)
}

#[derive(Debug, Serialize)]
pub struct CountRow {
    pub label: String,
    pub count: i64,
}

#[derive(Debug, Serialize)]
pub struct CollectionStats {
    pub total_games: i64,
    pub total_size_gb: f64,
    pub average_size_gb: f64,
    pub completed: i64,
    pub favorites: i64,
    pub excluded: i64,
    pub eliminated: i64,
    pub total_play_seconds: i64,
    pub week_play_seconds: i64,
    pub by_status: Vec<CountRow>,
    pub by_storage: Vec<StorageSummary>,
    pub top_games: Vec<Game>,
}

#[tauri::command]
pub fn collection_stats(state: State<'_, AppState>) -> AppResult<CollectionStats> {
    let db = lock_db(&state)?;
    let games = GameRepository::new(db.conn()).all()?;
    let by_storage = StorageRepository::new(db.conn()).summaries()?;
    let week_play_seconds = SessionRepository::new(db.conn()).week_total_seconds()?;

    let total_games = games.len() as i64;
    let total_size_gb: f64 = games.iter().map(|game| game.ukuran_gb).sum();
    let completed = games.iter().filter(|game| game.selesai_main).count() as i64;
    let favorites = games.iter().filter(|game| game.favorit).count() as i64;
    let excluded = games
        .iter()
        .filter(|game| game.status == gimferro_core::GameStatus::Dikecualikan)
        .count() as i64;
    let eliminated = games
        .iter()
        .filter(|game| game.status == gimferro_core::GameStatus::Dieliminasi)
        .count() as i64;
    let total_play_seconds = games.iter().map(|game| game.total_detik).sum();

    let mut status_counts: HashMap<String, i64> = HashMap::new();
    for game in &games {
        *status_counts
            .entry(game.status.as_db().to_string())
            .or_default() += 1;
    }
    let mut by_status: Vec<CountRow> = status_counts
        .into_iter()
        .map(|(label, count)| CountRow { label, count })
        .collect();
    by_status.sort_by(|a, b| a.label.cmp(&b.label));

    let mut sorted = games;
    sorted.sort_by(|a, b| b.ukuran_gb.total_cmp(&a.ukuran_gb));
    let top_games = sorted.into_iter().take(10).collect();

    Ok(CollectionStats {
        total_games,
        total_size_gb,
        average_size_gb: if total_games > 0 {
            total_size_gb / total_games as f64
        } else {
            0.0
        },
        completed,
        favorites,
        excluded,
        eliminated,
        total_play_seconds,
        week_play_seconds,
        by_status,
        by_storage,
        top_games,
    })
}

#[derive(Debug, Serialize)]
pub struct HealthFinding {
    pub key: String,
    pub severity: String,
    pub title: String,
    pub detail: String,
    pub game_id: Option<i64>,
    pub storage_id: Option<i64>,
}

#[tauri::command]
pub fn health_report(state: State<'_, AppState>) -> AppResult<Vec<HealthFinding>> {
    let db = lock_db(&state)?;
    let games = GameRepository::new(db.conn()).all()?;
    let summaries = StorageRepository::new(db.conn()).summaries()?;
    let backups = state.backup_service().list();

    let ignored: std::collections::HashSet<String> = {
        let mut stmt = db.conn().prepare("SELECT item_key FROM health_ignore")?;
        let rows = stmt.query_map([], |row| row.get::<_, String>(0))?;
        rows.collect::<rusqlite::Result<_>>()?
    };

    let mut findings: Vec<HealthFinding> = Vec::new();
    let mut push = |finding: HealthFinding| {
        if !ignored.contains(&finding.key) {
            findings.push(finding);
        }
    };

    for summary in &summaries {
        if summary.over_limit {
            push(HealthFinding {
                key: format!("storage-over-limit:{}", summary.storage.id),
                severity: "high".into(),
                title: format!("{} melebihi batas", summary.storage.nama),
                detail: format!(
                    "{:.1} GB terpakai dari batas {:.0} GB",
                    summary.total_gb,
                    summary.storage.batas_gb.unwrap_or(0.0)
                ),
                game_id: None,
                storage_id: Some(summary.storage.id),
            });
        }
        if summary.storage.tipe == gimferro_core::StorageType::HddEksternal
            && summary.storage.batas_gb.is_none()
        {
            push(HealthFinding {
                key: format!("storage-no-limit:{}", summary.storage.id),
                severity: "info".into(),
                title: format!("{} belum punya batas", summary.storage.nama),
                detail: "Isi batas GB supaya peringatan kapasitas bekerja.".into(),
                game_id: None,
                storage_id: Some(summary.storage.id),
            });
        }
        if let Some(folder) = &summary.storage.folder_path
            && !Path::new(folder).is_dir()
        {
            push(HealthFinding {
                key: format!("storage-missing-folder:{}", summary.storage.id),
                severity: "warning".into(),
                title: format!("Folder {} tidak ditemukan", summary.storage.nama),
                detail: folder.clone(),
                game_id: None,
                storage_id: Some(summary.storage.id),
            });
        }
    }

    for game in &games {
        if game.ukuran_gb <= 0.0 && gimferro_core::rules::counts_toward_total(game.status) {
            push(HealthFinding {
                key: format!("game-zero-size:{}", game.id),
                severity: "info".into(),
                title: format!("{} berukuran 0 GB", game.nama),
                detail: "Ukuran kosong ikut dihitung ke kapasitas.".into(),
                game_id: Some(game.id),
                storage_id: game.storage_id,
            });
        }
        if let Some(path) = &game.path_exe
            && !Path::new(path).is_file()
        {
            push(HealthFinding {
                key: format!("game-missing-exe:{}", game.id),
                severity: "warning".into(),
                title: format!("Path launch {} tidak ditemukan", game.nama),
                detail: path.clone(),
                game_id: Some(game.id),
                storage_id: game.storage_id,
            });
        }
        if game.status == gimferro_core::GameStatus::SudahAda && game.storage_id.is_none() {
            push(HealthFinding {
                key: format!("game-no-storage:{}", game.id),
                severity: "warning".into(),
                title: format!("{} sudah ada tanpa storage", game.nama),
                detail: "Pilih storage supaya kapasitasnya terhitung benar.".into(),
                game_id: Some(game.id),
                storage_id: None,
            });
        }
    }

    let duplicates = GameRepository::new(db.conn()).duplicate_groups()?;
    for group in &duplicates {
        let first = group.first().map(|game| game.id).unwrap_or(0);
        push(HealthFinding {
            key: format!("duplicate:{first}"),
            severity: "info".into(),
            title: format!("{} duplikat", group.len()),
            detail: group
                .iter()
                .map(|game| game.nama.as_str())
                .collect::<Vec<_>>()
                .join(" | "),
            game_id: Some(first),
            storage_id: None,
        });
    }

    let newest_backup = backups
        .iter()
        .filter_map(|path| std::fs::metadata(path).ok()?.modified().ok())
        .max();
    let stale = newest_backup
        .map(|time| {
            let utc: chrono::DateTime<Utc> = time.into();
            (Utc::now() - utc).num_days() > 30
        })
        .unwrap_or(true);
    if stale {
        push(HealthFinding {
            key: "backup-stale".into(),
            severity: "info".into(),
            title: "Backup belum dibuat baru-baru ini".into(),
            detail: "Buat backup dari halaman Data sebelum perubahan besar.".into(),
            game_id: None,
            storage_id: None,
        });
    }

    findings.sort_by_key(|finding| severity_rank(&finding.severity));
    Ok(findings)
}

fn severity_rank(severity: &str) -> u8 {
    match severity {
        "high" => 0,
        "warning" => 1,
        _ => 2,
    }
}

#[tauri::command]
pub fn ignore_health(
    state: State<'_, AppState>,
    key: String,
    reason: Option<String>,
) -> AppResult<()> {
    let db = lock_db(&state)?;
    db.conn().execute(
        "INSERT OR REPLACE INTO health_ignore (item_key, alasan) VALUES (?1, ?2)",
        rusqlite::params![key, reason],
    )?;
    Ok(())
}

#[derive(Debug, Serialize)]
pub struct ScanHit {
    pub path: String,
    pub file_name: String,
    pub size_bytes: u64,
    pub matched_game_id: Option<i64>,
    pub matched_game_name: Option<String>,
    pub score: u8,
}

fn keep_entry(entry: &DirEntry) -> bool {
    if !entry.file_type().is_dir() {
        return true;
    }
    let name = entry.file_name().to_string_lossy().to_lowercase();
    !matches!(
        name.as_str(),
        "windows"
            | "$recycle.bin"
            | "system volume information"
            | "node_modules"
            | ".git"
            | "target"
    )
}

/// Read-only scan for local .exe files and a best-effort name match.
/// It never starts a program.
#[tauri::command]
pub fn scan_executables(state: State<'_, AppState>, root: String) -> AppResult<Vec<ScanHit>> {
    if !Path::new(&root).is_dir() {
        return Err(err("folder not found"));
    }
    let games = {
        let db = lock_db(&state)?;
        GameRepository::new(db.conn()).all()?
    };
    let candidates: Vec<(i64, String, String)> = games
        .iter()
        .map(|game| (game.id, game.nama.clone(), normalize_name(&game.nama)))
        .filter(|(_, _, key)| !key.is_empty())
        .collect();

    let mut hits = Vec::new();
    for entry in WalkDir::new(&root)
        .max_depth(8)
        .follow_links(false)
        .into_iter()
        .filter_entry(keep_entry)
        .take(20000)
    {
        let Ok(entry) = entry else { continue };
        if !entry.file_type().is_file() {
            continue;
        }
        let path = entry.path();
        if !path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("exe"))
        {
            continue;
        }
        let file_name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        let stem = path
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_default();
        let normalized_stem = normalize_name(&stem);
        if normalized_stem.is_empty() {
            continue;
        }

        let mut best: Option<(u8, i64, String)> = None;
        for (id, name, key) in &candidates {
            let score = if &normalized_stem == key {
                3
            } else if normalized_stem.contains(key.as_str()) || key.contains(&normalized_stem) {
                2
            } else {
                0
            };
            if score > 0 && best.as_ref().map(|b| score > b.0).unwrap_or(true) {
                best = Some((score, *id, name.clone()));
            }
        }

        hits.push(ScanHit {
            path: path.display().to_string(),
            file_name,
            size_bytes: entry.metadata().map(|meta| meta.len()).unwrap_or(0),
            matched_game_id: best.as_ref().map(|b| b.1),
            matched_game_name: best.as_ref().map(|b| b.2.clone()),
            score: best.map(|b| b.0).unwrap_or(0),
        });
        if hits.len() >= 2000 {
            break;
        }
    }

    hits.sort_by(|a, b| b.score.cmp(&a.score).then_with(|| a.path.cmp(&b.path)));
    Ok(hits)
}

fn finish_session(state: &AppState, session_id: i64) {
    let info = state
        .sessions
        .lock()
        .ok()
        .and_then(|mut map| map.remove(&session_id));
    let seconds = info
        .map(|info| (Utc::now() - info.started_at).num_seconds().max(0))
        .unwrap_or(0);
    if let Ok(db) = state.db.lock() {
        let _ = SessionRepository::new(db.conn()).finish(session_id, seconds);
    }
}

#[tauri::command]
pub fn launch_game(app: AppHandle, state: State<'_, AppState>, id: i64) -> AppResult<SessionInfo> {
    let game = {
        let db = lock_db(&state)?;
        GameRepository::new(db.conn())
            .get(id)?
            .ok_or_else(|| err(format!("game {id} not found")))?
    };
    let path = game
        .path_exe
        .clone()
        .ok_or_else(|| err("game has no launch path yet"))?;
    if !Path::new(&path).is_file() {
        return Err(err(format!("executable not found: {path}")));
    }

    let session_id = {
        let db = lock_db(&state)?;
        SessionRepository::new(db.conn()).start(id, "launcher")?
    };

    let mut command = Command::new(&path);
    if let Some(parent) = Path::new(&path).parent() {
        command.current_dir(parent);
    }
    let mut child = command.spawn()?;

    let info = SessionInfo {
        session_id,
        game_id: id,
        game_name: game.nama.clone(),
        started_at: Utc::now(),
        source: "launcher".into(),
    };
    if let Ok(mut sessions) = state.sessions.lock() {
        sessions.insert(session_id, info.clone());
    }

    let app_handle = app.clone();
    std::thread::spawn(move || {
        let _ = child.wait();
        let app_state = app_handle.state::<AppState>();
        finish_session(&app_state, session_id);
        let _ = app_handle.emit("game-session-ended", id);
    });

    Ok(info)
}

#[tauri::command]
pub fn stop_session(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    finish_session(&state, id);
    Ok(())
}

#[tauri::command]
pub fn active_sessions(state: State<'_, AppState>) -> AppResult<Vec<SessionInfo>> {
    let mut list: Vec<SessionInfo> = state
        .sessions
        .lock()
        .map(|sessions| sessions.values().cloned().collect())
        .unwrap_or_default();
    list.sort_by_key(|session| session.started_at);
    Ok(list)
}

#[tauri::command]
pub fn open_mini_player(app: AppHandle) -> AppResult<()> {
    crate::windows::open_mini(&app)?;
    Ok(())
}

#[tauri::command]
pub fn focus_main_window(app: AppHandle) -> AppResult<()> {
    crate::windows::focus_main(&app);
    Ok(())
}

#[derive(Debug, Serialize)]
pub struct HddSuggestionGame {
    pub game_id: i64,
    pub game_name: String,
    pub size_gb: f64,
}

#[derive(Debug, Serialize)]
pub struct HddSuggestionBin {
    pub storage_id: i64,
    pub storage_name: String,
    pub limit_gb: f64,
    pub base_gb: f64,
    pub planned_gb: f64,
    pub total_gb: f64,
    pub games: Vec<HddSuggestionGame>,
}

#[derive(Debug, Serialize)]
pub struct HddSuggestion {
    pub bins: Vec<HddSuggestionBin>,
    pub unplaced: Vec<HddSuggestionGame>,
}

/// Packs every not-downloaded game into the remaining HDD space.
///
/// A drive's fixed load is the games already downloaded on it. Planned games
/// are then packed biggest first, never above the drive limit.
#[tauri::command]
pub fn suggest_hdd_distribution(state: State<'_, AppState>) -> AppResult<HddSuggestion> {
    let (games, storages) = {
        let db = lock_db(&state)?;
        (
            GameRepository::new(db.conn()).all()?,
            StorageRepository::new(db.conn()).list()?,
        )
    };

    let mut inputs: Vec<(i64, f64, f64)> = Vec::new();
    let mut names: HashMap<i64, String> = HashMap::new();
    for storage in &storages {
        if !matches!(
            storage.tipe,
            StorageType::HddEksternal | StorageType::LaptopHdd
        ) {
            continue;
        }
        let Some(limit) = effective_limit(storage) else {
            continue;
        };
        if limit <= 0.0 {
            continue;
        }
        let base: f64 = games
            .iter()
            .filter(|game| {
                game.storage_id == Some(storage.id) && game.status == GameStatus::SudahAda
            })
            .map(|game| game.ukuran_gb)
            .sum();
        names.insert(storage.id, storage.nama.clone());
        inputs.push((storage.id, limit, base));
    }

    let candidates: Vec<(i64, f64)> = games
        .iter()
        .filter(|game| game.status == GameStatus::BelumDownload && game.ukuran_gb > 0.0)
        .map(|game| (game.id, game.ukuran_gb))
        .collect();
    let by_id: HashMap<i64, &Game> = games.iter().map(|game| (game.id, game)).collect();
    let plan = pack_games(&candidates, &inputs);

    let mut bins = Vec::with_capacity(plan.bins.len());
    for (bin, (_, limit, base)) in plan.bins.iter().zip(inputs.iter()) {
        let assigned: Vec<HddSuggestionGame> = bin
            .game_ids
            .iter()
            .filter_map(|id| by_id.get(id))
            .map(|game| HddSuggestionGame {
                game_id: game.id,
                game_name: game.nama.clone(),
                size_gb: game.ukuran_gb,
            })
            .collect();
        let planned_gb: f64 = assigned.iter().map(|game| game.size_gb).sum();
        bins.push(HddSuggestionBin {
            storage_id: bin.storage_id,
            storage_name: names.get(&bin.storage_id).cloned().unwrap_or_default(),
            limit_gb: *limit,
            base_gb: *base,
            planned_gb,
            total_gb: bin.used_gb,
            games: assigned,
        });
    }
    bins.sort_by(|a, b| a.storage_name.cmp(&b.storage_name));

    let unplaced = plan
        .unplaced
        .iter()
        .filter_map(|id| by_id.get(id))
        .map(|game| HddSuggestionGame {
            game_id: game.id,
            game_name: game.nama.clone(),
            size_gb: game.ukuran_gb,
        })
        .collect();

    Ok(HddSuggestion { bins, unplaced })
}
