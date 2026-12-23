use chrono::{DateTime, NaiveDate, NaiveDateTime, Utc};
use gimferro_core::rules::normalize_name;
use gimferro_core::{Game, GameStatus};
use rusqlite::{Connection, OptionalExtension, Row, params, params_from_iter, types::Value};
use serde::{Deserialize, Serialize};

use crate::error::Result;

pub(crate) const GAME_COLUMNS: &str = "id, nama, versi, ukuran_gb, status, selesai, storage_id, asal_storage, alasan, catatan, urutan, dibuat_pada, path_exe, dimainkan_pada, jumlah_main, favorit, rating, prioritas, folder_path, total_detik, target_minutes";

pub(crate) fn parse_time(text: &str) -> DateTime<Utc> {
    if let Ok(value) = DateTime::parse_from_rfc3339(text) {
        return value.with_timezone(&Utc);
    }
    for pattern in ["%Y-%m-%d %H:%M:%S", "%Y-%m-%dT%H:%M:%S", "%Y-%m-%d %H:%M"] {
        if let Ok(value) = NaiveDateTime::parse_from_str(text, pattern) {
            return value.and_utc();
        }
    }
    if let Ok(value) = NaiveDate::parse_from_str(text, "%Y-%m-%d") {
        return value
            .and_hms_opt(0, 0, 0)
            .expect("valid midnight")
            .and_utc();
    }
    DateTime::<Utc>::UNIX_EPOCH
}

pub(crate) fn format_time(value: &DateTime<Utc>) -> String {
    value.format("%Y-%m-%d %H:%M:%S").to_string()
}

pub(crate) fn map_game(row: &Row<'_>) -> rusqlite::Result<Game> {
    let status: String = row.get(4)?;
    let dibuat_pada: String = row.get(11)?;
    let dimainkan_pada: Option<String> = row.get(13)?;
    Ok(Game {
        id: row.get(0)?,
        nama: row.get(1)?,
        versi: row.get(2)?,
        ukuran_gb: row.get(3)?,
        status: GameStatus::from_db(&status).unwrap_or(GameStatus::BelumDownload),
        selesai_main: row.get::<_, i64>(5)? != 0,
        storage_id: row.get(6)?,
        asal_storage: row.get(7)?,
        alasan: row.get(8)?,
        catatan: row.get(9)?,
        urutan: row.get(10)?,
        dibuat_pada: parse_time(&dibuat_pada),
        path_exe: row.get(12)?,
        dimainkan_pada: dimainkan_pada.map(|value| parse_time(&value)),
        jumlah_main: row.get(14)?,
        favorit: row.get::<_, i64>(15)? != 0,
        rating: row.get(16)?,
        prioritas: row.get(17)?,
        folder_path: row.get(18)?,
        total_detik: row.get(19)?,
        target_minutes: row.get(20)?,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameSort {
    #[default]
    Urutan,
    Nama,
    Ukuran,
    Rating,
    Prioritas,
    Dimainkan,
    Ditambahkan,
    TotalDetik,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SortDirection {
    #[default]
    Asc,
    Desc,
}

/// Filters for the collection list. Every field is optional.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GameFilter {
    pub search: Option<String>,
    pub status: Option<GameStatus>,
    pub storage_id: Option<i64>,
    pub min_gb: Option<f64>,
    pub max_gb: Option<f64>,
    pub favorites_only: bool,
    pub sort: GameSort,
    pub direction: SortDirection,
    pub limit: Option<u32>,
}

fn order_clause(sort: GameSort, direction: SortDirection) -> &'static str {
    match (sort, direction) {
        (GameSort::Urutan, _) => "urutan ASC, nama COLLATE NOCASE ASC",
        (GameSort::Nama, SortDirection::Asc) => "nama COLLATE NOCASE ASC",
        (GameSort::Nama, SortDirection::Desc) => "nama COLLATE NOCASE DESC",
        (GameSort::Ukuran, SortDirection::Asc) => "ukuran_gb ASC, nama COLLATE NOCASE ASC",
        (GameSort::Ukuran, SortDirection::Desc) => "ukuran_gb DESC, nama COLLATE NOCASE ASC",
        (GameSort::Rating, SortDirection::Asc) => "rating ASC, nama COLLATE NOCASE ASC",
        (GameSort::Rating, SortDirection::Desc) => "rating DESC, nama COLLATE NOCASE ASC",
        (GameSort::Prioritas, SortDirection::Asc) => "prioritas ASC, nama COLLATE NOCASE ASC",
        (GameSort::Prioritas, SortDirection::Desc) => "prioritas DESC, nama COLLATE NOCASE ASC",
        (GameSort::Dimainkan, SortDirection::Asc) => "dimainkan_pada IS NULL, dimainkan_pada ASC",
        (GameSort::Dimainkan, SortDirection::Desc) => "dimainkan_pada IS NULL, dimainkan_pada DESC",
        (GameSort::Ditambahkan, SortDirection::Asc) => "dibuat_pada ASC, id ASC",
        (GameSort::Ditambahkan, SortDirection::Desc) => "dibuat_pada DESC, id DESC",
        (GameSort::TotalDetik, SortDirection::Asc) => "total_detik ASC",
        (GameSort::TotalDetik, SortDirection::Desc) => "total_detik DESC",
    }
}

pub struct GameRepository<'a> {
    conn: &'a Connection,
}

impl<'a> GameRepository<'a> {
    pub fn new(conn: &'a Connection) -> Self {
        Self { conn }
    }

    pub fn list(&self, filter: &GameFilter) -> Result<Vec<Game>> {
        let mut sql = format!("SELECT {GAME_COLUMNS} FROM game WHERE 1 = 1");
        let mut values: Vec<Value> = Vec::new();

        if let Some(search) = filter
            .search
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            sql.push_str(
                " AND (lower(nama) LIKE ? OR lower(COALESCE(versi, '')) LIKE ? OR lower(COALESCE(catatan, '')) LIKE ?)",
            );
            let needle = Value::Text(format!("%{}%", search.to_lowercase()));
            values.push(needle.clone());
            values.push(needle.clone());
            values.push(needle);
        }
        if let Some(status) = filter.status {
            sql.push_str(" AND status = ?");
            values.push(Value::Text(status.as_db().into()));
        }
        if let Some(storage_id) = filter.storage_id {
            sql.push_str(" AND storage_id = ?");
            values.push(Value::Integer(storage_id));
        }
        if let Some(min) = filter.min_gb {
            sql.push_str(" AND ukuran_gb >= ?");
            values.push(Value::Real(min));
        }
        if let Some(max) = filter.max_gb {
            sql.push_str(" AND ukuran_gb <= ?");
            values.push(Value::Real(max));
        }
        if filter.favorites_only {
            sql.push_str(" AND favorit = 1");
        }

        sql.push_str(" ORDER BY ");
        sql.push_str(order_clause(filter.sort, filter.direction));
        if let Some(limit) = filter.limit {
            sql.push_str(" LIMIT ?");
            values.push(Value::Integer(i64::from(limit)));
        }

        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(params_from_iter(values.iter()), map_game)?;
        rows.collect::<rusqlite::Result<Vec<_>>>()
            .map_err(Into::into)
    }

    pub fn all(&self) -> Result<Vec<Game>> {
        self.list(&GameFilter {
            sort: GameSort::Urutan,
            ..Default::default()
        })
    }

    pub fn get(&self, id: i64) -> Result<Option<Game>> {
        let sql = format!("SELECT {GAME_COLUMNS} FROM game WHERE id = ?1");
        Ok(self
            .conn
            .query_row(&sql, params![id], map_game)
            .optional()?)
    }

    pub fn insert(&self, game: &Game) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO game (nama, versi, ukuran_gb, status, storage_id, asal_storage, alasan, catatan, urutan, dibuat_pada, path_exe, dimainkan_pada, jumlah_main, favorit, rating, prioritas, folder_path, total_detik, target_minutes, selesai)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20)",
            params![
                game.nama,
                game.versi,
                game.ukuran_gb,
                game.status.as_db(),
                game.storage_id,
                game.asal_storage,
                game.alasan,
                game.catatan,
                game.urutan,
                format_time(&game.dibuat_pada),
                game.path_exe,
                game.dimainkan_pada.as_ref().map(format_time),
                game.jumlah_main,
                i64::from(game.favorit),
                game.rating,
                game.prioritas,
                game.folder_path,
                game.total_detik,
                game.target_minutes,
                i64::from(game.selesai_main),
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn update(&self, game: &Game) -> Result<()> {
        let changed = self.conn.execute(
            "UPDATE game SET nama = ?2, versi = ?3, ukuran_gb = ?4, status = ?5, storage_id = ?6,
                asal_storage = ?7, alasan = ?8, catatan = ?9, urutan = ?10, path_exe = ?11,
                dimainkan_pada = ?12, jumlah_main = ?13, favorit = ?14, rating = ?15,
                prioritas = ?16, folder_path = ?17, total_detik = ?18, target_minutes = ?19,
                selesai = ?20
             WHERE id = ?1",
            params![
                game.id,
                game.nama,
                game.versi,
                game.ukuran_gb,
                game.status.as_db(),
                game.storage_id,
                game.asal_storage,
                game.alasan,
                game.catatan,
                game.urutan,
                game.path_exe,
                game.dimainkan_pada.as_ref().map(format_time),
                game.jumlah_main,
                i64::from(game.favorit),
                game.rating,
                game.prioritas,
                game.folder_path,
                game.total_detik,
                game.target_minutes,
                i64::from(game.selesai_main),
            ],
        )?;
        if changed == 0 {
            return Err(crate::error::DataError::NotFound(format!(
                "game {}",
                game.id
            )));
        }
        Ok(())
    }

    pub fn delete(&self, id: i64) -> Result<()> {
        self.conn
            .execute("DELETE FROM game WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn delete_many(&self, ids: &[i64]) -> Result<usize> {
        let tx = self.conn.unchecked_transaction()?;
        let mut removed = 0;
        {
            let mut stmt = tx.prepare("DELETE FROM game WHERE id = ?1")?;
            for id in ids {
                removed += stmt.execute(params![id])?;
            }
        }
        tx.commit()?;
        Ok(removed)
    }

    /// Move games to a storage (or out of any storage) and log the move.
    pub fn move_many(&self, ids: &[i64], target: Option<i64>) -> Result<usize> {
        let tx = self.conn.unchecked_transaction()?;
        let mut moved = 0;
        {
            for id in ids {
                let current: Option<Option<i64>> = tx
                    .query_row(
                        "SELECT storage_id FROM game WHERE id = ?1",
                        params![id],
                        |row| row.get(0),
                    )
                    .optional()?;
                let Some(current) = current else { continue };
                if current == target {
                    continue;
                }
                tx.execute(
                    "UPDATE game SET storage_id = ?2 WHERE id = ?1",
                    params![id, target],
                )?;
                tx.execute(
                    "INSERT INTO riwayat (game_id, dari_storage_id, ke_storage_id) VALUES (?1, ?2, ?3)",
                    params![id, current, target],
                )?;
                moved += 1;
            }
        }
        tx.commit()?;
        Ok(moved)
    }

    pub fn set_status_many(&self, ids: &[i64], status: GameStatus) -> Result<usize> {
        let tx = self.conn.unchecked_transaction()?;
        let mut changed = 0;
        {
            let mut stmt = tx.prepare("UPDATE game SET status = ?2 WHERE id = ?1")?;
            for id in ids {
                changed += stmt.execute(params![id, status.as_db()])?;
            }
        }
        tx.commit()?;
        Ok(changed)
    }

    pub fn set_favorite(&self, id: i64, favorite: bool) -> Result<()> {
        self.conn.execute(
            "UPDATE game SET favorit = ?2 WHERE id = ?1",
            params![id, i64::from(favorite)],
        )?;
        Ok(())
    }

    pub fn count(&self) -> Result<i64> {
        Ok(self
            .conn
            .query_row("SELECT COUNT(*) FROM game", [], |row| row.get(0))?)
    }

    pub fn count_by_status(&self) -> Result<Vec<(String, i64)>> {
        let mut stmt = self
            .conn
            .prepare("SELECT status, COUNT(*) FROM game GROUP BY status")?;
        let rows = stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn add_session_time(&self, id: i64, seconds: i64) -> Result<()> {
        self.conn.execute(
            "UPDATE game SET total_detik = total_detik + ?2, jumlah_main = jumlah_main + 1, dimainkan_pada = datetime('now') WHERE id = ?1",
            params![id, seconds.max(0)],
        )?;
        Ok(())
    }

    /// Groups of near-identical games, honoring explicit duplicate exceptions.
    pub fn duplicate_groups(&self) -> Result<Vec<Vec<Game>>> {
        let all = self.all()?;
        let exceptions: std::collections::HashSet<(i64, i64)> = {
            let mut stmt = self
                .conn
                .prepare("SELECT game_a, game_b FROM duplicate_exception")?;
            let rows = stmt.query_map([], |row| {
                let a: i64 = row.get(0)?;
                let b: i64 = row.get(1)?;
                Ok((a.min(b), a.max(b)))
            })?;
            rows.collect::<rusqlite::Result<_>>()?
        };

        let mut buckets: std::collections::BTreeMap<String, Vec<Game>> =
            std::collections::BTreeMap::new();
        for game in all {
            let key = normalize_name(&game.nama);
            if !key.is_empty() {
                buckets.entry(key).or_default().push(game);
            }
        }

        Ok(buckets
            .into_values()
            .filter(|group| group.len() > 1)
            .filter(|group| {
                // Drop a group only when every pair is explicitly ignored.
                for (index, a) in group.iter().enumerate() {
                    for b in group.iter().skip(index + 1) {
                        if !exceptions.contains(&(a.id.min(b.id), a.id.max(b.id))) {
                            return true;
                        }
                    }
                }
                false
            })
            .collect())
    }

    /// Combines several games into a keeper and deletes the others.
    ///
    /// Tags, sessions, notes and play totals move to the keeper. The keeper
    /// keeps the largest size, the highest rating and priority, and any
    /// favorite or completed flag.
    pub fn merge(&self, keeper_id: i64, other_ids: &[i64]) -> Result<Game> {
        let tx = self.conn.unchecked_transaction()?;
        let keeper = {
            let repo = GameRepository::new(&tx);
            let mut keeper = repo
                .get(keeper_id)?
                .ok_or_else(|| crate::error::DataError::NotFound(format!("game {keeper_id}")))?;

            for id in other_ids {
                if *id == keeper_id {
                    continue;
                }
                let Some(other) = repo.get(*id)? else {
                    continue;
                };

                keeper.ukuran_gb = keeper.ukuran_gb.max(other.ukuran_gb);
                keeper.rating = keeper.rating.max(other.rating);
                keeper.prioritas = keeper.prioritas.max(other.prioritas);
                keeper.target_minutes = keeper.target_minutes.max(other.target_minutes);
                keeper.total_detik += other.total_detik;
                keeper.jumlah_main += other.jumlah_main;
                keeper.favorit |= other.favorit;
                keeper.selesai_main |= other.selesai_main;
                keeper.dimainkan_pada = match (keeper.dimainkan_pada, other.dimainkan_pada) {
                    (Some(a), Some(b)) => Some(if a >= b { a } else { b }),
                    (a, b) => a.or(b),
                };
                if keeper.path_exe.is_none() {
                    keeper.path_exe = other.path_exe.clone();
                }
                if keeper.storage_id.is_none() {
                    keeper.storage_id = other.storage_id;
                }
                keeper.catatan = merge_notes(keeper.catatan.clone(), other.catatan.clone());

                tx.execute(
                    "INSERT OR IGNORE INTO game_tag (game_id, tag_id)
                     SELECT ?1, tag_id FROM game_tag WHERE game_id = ?2",
                    params![keeper_id, id],
                )?;
                for table in [
                    "sesi_main",
                    "riwayat",
                    "catatan_game",
                    "gambar_game",
                    "save_game",
                    "mod_game",
                ] {
                    tx.execute(
                        &format!("UPDATE {table} SET game_id = ?1 WHERE game_id = ?2"),
                        params![keeper_id, id],
                    )?;
                }
                tx.execute(
                    "UPDATE OR IGNORE profil_luncur SET game_id = ?1 WHERE game_id = ?2",
                    params![keeper_id, id],
                )?;
                tx.execute(
                    "INSERT OR IGNORE INTO nilai_field (game_id, field_id, nilai)
                     SELECT ?1, field_id, nilai FROM nilai_field WHERE game_id = ?2",
                    params![keeper_id, id],
                )?;

                repo.delete(*id)?;
            }

            repo.update(&keeper)?;
            keeper
        };
        tx.commit()?;
        Ok(keeper)
    }
}

fn merge_notes(a: Option<String>, b: Option<String>) -> Option<String> {
    let a = a.filter(|text| !text.trim().is_empty());
    let b = b.filter(|text| !text.trim().is_empty());
    match (a, b) {
        (Some(a), Some(b)) if a != b && !a.contains(&b) => Some(format!("{a}\n{b}")),
        (Some(a), _) => Some(a),
        (None, b) => b,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Database;

    fn seed(db: &Database) -> GameRepository<'_> {
        let repo = GameRepository::new(db.conn());
        repo.insert(&{
            let mut g = Game::new("Hades", 15.0, GameStatus::SudahAda);
            g.versi = Some("1.0".into());
            g
        })
        .expect("insert");
        repo.insert(&{
            let mut g = Game::new("Hades v1.0", 15.0, GameStatus::SudahAda);
            g.storage_id = None;
            g
        })
        .expect("insert");
        repo.insert(&Game::new("Celeste", 1.2, GameStatus::BelumDownload))
            .expect("insert");
        repo.insert(&Game::new("Elden Ring", 60.0, GameStatus::SudahAda))
            .expect("insert");
        repo
    }

    #[test]
    fn insert_list_search_and_filter() {
        let db = Database::open_in_memory().expect("open");
        let repo = seed(&db);
        assert_eq!(repo.count().expect("count"), 4);

        let found = repo
            .list(&GameFilter {
                search: Some("hades".into()),
                ..Default::default()
            })
            .expect("search");
        assert_eq!(found.len(), 2);

        let big = repo
            .list(&GameFilter {
                min_gb: Some(30.0),
                ..Default::default()
            })
            .expect("filter");
        assert_eq!(big.len(), 1);
        assert_eq!(big[0].nama, "Elden Ring");

        let sorted = repo
            .list(&GameFilter {
                sort: GameSort::Nama,
                ..Default::default()
            })
            .expect("sort");
        assert_eq!(
            sorted.iter().map(|g| g.nama.as_str()).collect::<Vec<_>>(),
            vec!["Celeste", "Elden Ring", "Hades", "Hades v1.0"]
        );
    }

    #[test]
    fn update_and_delete() {
        let db = Database::open_in_memory().expect("open");
        let repo = seed(&db);
        let mut game = repo.get(1).expect("get").expect("some");
        game.nama = "Hades II".into();
        game.rating = 5;
        repo.update(&game).expect("update");
        assert_eq!(repo.get(1).expect("get").expect("some").nama, "Hades II");

        repo.delete(1).expect("delete");
        assert!(repo.get(1).expect("get").is_none());
    }

    #[test]
    fn moving_games_writes_history() {
        let db = Database::open_in_memory().expect("open");
        db.conn()
            .execute(
                "INSERT INTO storage (nama, tipe) VALUES ('HDD 1', 'HDD_EKSTERNAL')",
                [],
            )
            .expect("storage");
        let repo = seed(&db);
        assert_eq!(repo.move_many(&[1, 2], Some(1)).expect("move"), 2);

        let history: i64 = db
            .conn()
            .query_row(
                "SELECT COUNT(*) FROM riwayat WHERE ke_storage_id = 1",
                [],
                |row| row.get(0),
            )
            .expect("history");
        assert_eq!(history, 2);
    }

    #[test]
    fn duplicate_groups_ignore_versions_and_exceptions() {
        let db = Database::open_in_memory().expect("open");
        let repo = seed(&db);
        let groups = repo.duplicate_groups().expect("duplicates");
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].len(), 2);

        db.conn()
            .execute(
                "INSERT INTO duplicate_exception (game_a, game_b) VALUES (1, 2)",
                [],
            )
            .expect("exception");
        assert!(repo.duplicate_groups().expect("duplicates").is_empty());
    }

    #[test]
    fn merge_combines_tags_sessions_and_totals() {
        let db = Database::open_in_memory().expect("open");
        let repo = GameRepository::new(db.conn());
        let keeper_id = repo
            .insert(&Game::new("Hades", 15.0, GameStatus::SudahAda))
            .expect("keeper");
        let other_id = repo
            .insert(&Game::new("Hades v1.0", 16.0, GameStatus::SudahAda))
            .expect("other");

        db.conn()
            .execute("INSERT INTO tag (nama) VALUES ('RPG'), ('Indie')", [])
            .expect("tags");
        db.conn()
            .execute(
                "INSERT INTO game_tag (game_id, tag_id) VALUES (?1, 1), (?1, 2), (?2, 1)",
                params![keeper_id, other_id],
            )
            .expect("game tags");
        db.conn()
            .execute(
                "INSERT INTO sesi_main (game_id, mulai, durasi_detik) VALUES (?1, datetime('now'), 120)",
                params![other_id],
            )
            .expect("session");

        let mut other = repo.get(other_id).expect("get").expect("some");
        other.total_detik = 120;
        other.jumlah_main = 1;
        other.catatan = Some("catatan lain".into());
        other.favorit = true;
        other.rating = 4;
        repo.update(&other).expect("update");

        let merged = repo.merge(keeper_id, &[other_id]).expect("merge");
        assert_eq!(merged.total_detik, 120);
        assert_eq!(merged.jumlah_main, 1);
        assert_eq!(merged.ukuran_gb, 16.0);
        assert_eq!(merged.rating, 4);
        assert!(merged.favorit);
        assert_eq!(merged.catatan.as_deref(), Some("catatan lain"));
        assert!(repo.get(other_id).expect("get").is_none());

        let tag_count: i64 = db
            .conn()
            .query_row(
                "SELECT COUNT(*) FROM game_tag WHERE game_id = ?1",
                params![keeper_id],
                |row| row.get(0),
            )
            .expect("tag count");
        assert_eq!(tag_count, 2);

        let session_owner: i64 = db
            .conn()
            .query_row("SELECT game_id FROM sesi_main", [], |row| row.get(0))
            .expect("session owner");
        assert_eq!(session_owner, keeper_id);
    }
}
