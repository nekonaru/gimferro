use gimferro_core::{
    Storage, StorageSummary, StorageType,
    rules::{counted_total_gb, is_over_limit, progress_fraction, remaining_gb},
};
use rusqlite::{OptionalExtension, Row, params};

use crate::error::{DataError, Result};

pub(crate) const STORAGE_COLUMNS: &str =
    "id, nama, tipe, kapasitas_gb, batas_gb, urutan, grup, folder_path";

pub(crate) fn map_storage(row: &Row<'_>) -> rusqlite::Result<Storage> {
    let tipe: String = row.get(2)?;
    Ok(Storage {
        id: row.get(0)?,
        nama: row.get(1)?,
        tipe: StorageType::from_db(&tipe).unwrap_or(StorageType::Virtual),
        kapasitas_gb: row.get(3)?,
        batas_gb: row.get(4)?,
        urutan: row.get(5)?,
        grup: row.get(6)?,
        folder_path: row.get(7)?,
    })
}

pub struct StorageRepository<'a> {
    conn: &'a rusqlite::Connection,
}

impl<'a> StorageRepository<'a> {
    pub fn new(conn: &'a rusqlite::Connection) -> Self {
        Self { conn }
    }

    pub fn list(&self) -> Result<Vec<Storage>> {
        let mut stmt = self.conn.prepare(&format!(
            "SELECT {STORAGE_COLUMNS} FROM storage ORDER BY urutan ASC, nama COLLATE NOCASE ASC"
        ))?;
        let rows = stmt.query_map([], map_storage)?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn get(&self, id: i64) -> Result<Option<Storage>> {
        let sql = format!("SELECT {STORAGE_COLUMNS} FROM storage WHERE id = ?1");
        Ok(self
            .conn
            .query_row(&sql, params![id], map_storage)
            .optional()?)
    }

    pub fn insert(&self, storage: &Storage) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO storage (nama, tipe, kapasitas_gb, batas_gb, urutan, grup, folder_path)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                storage.nama,
                storage.tipe.as_db(),
                storage.kapasitas_gb,
                storage.batas_gb,
                storage.urutan,
                storage.grup,
                storage.folder_path,
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn update(&self, storage: &Storage) -> Result<()> {
        let changed = self.conn.execute(
            "UPDATE storage SET nama = ?2, tipe = ?3, kapasitas_gb = ?4, batas_gb = ?5,
                urutan = ?6, grup = ?7, folder_path = ?8 WHERE id = ?1",
            params![
                storage.id,
                storage.nama,
                storage.tipe.as_db(),
                storage.kapasitas_gb,
                storage.batas_gb,
                storage.urutan,
                storage.grup,
                storage.folder_path,
            ],
        )?;
        if changed == 0 {
            return Err(DataError::NotFound(format!("storage {}", storage.id)));
        }
        Ok(())
    }

    /// Deletes only when nothing references the storage. The UI offers moving
    /// the games first, so history and games are never silently lost.
    pub fn delete(&self, id: i64) -> Result<()> {
        let games: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM game WHERE storage_id = ?1",
            params![id],
            |row| row.get(0),
        )?;
        if games > 0 {
            return Err(DataError::Invalid(format!(
                "storage still holds {games} game(s); move them first"
            )));
        }
        let history: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM riwayat WHERE dari_storage_id = ?1 OR ke_storage_id = ?1",
            params![id],
            |row| row.get(0),
        )?;
        if history > 0 {
            return Err(DataError::Invalid(
                "storage has move history and cannot be deleted".into(),
            ));
        }
        self.conn
            .execute("DELETE FROM storage WHERE id = ?1", params![id])?;
        Ok(())
    }

    /// One row per storage with counted games, total size, remaining space and
    /// over-limit flag, computed with the shared capacity rules.
    pub fn summaries(&self) -> Result<Vec<StorageSummary>> {
        let storages = self.list()?;
        let mut result = Vec::with_capacity(storages.len());
        for storage in storages {
            let mut stmt = self
                .conn
                .prepare("SELECT status, ukuran_gb FROM game WHERE storage_id = ?1")?;
            let rows = stmt.query_map(params![storage.id], |row| {
                let status: String = row.get(0)?;
                let size: f64 = row.get(1)?;
                Ok(gimferro_core::Game::new(
                    "",
                    size,
                    gimferro_core::GameStatus::from_db(&status)
                        .unwrap_or(gimferro_core::GameStatus::BelumDownload),
                ))
            })?;
            let games: Vec<gimferro_core::Game> = rows.collect::<rusqlite::Result<Vec<_>>>()?;
            let total = counted_total_gb(&games);
            result.push(StorageSummary {
                game_count: gimferro_core::rules::counted_game_count(&games),
                total_gb: total,
                remaining_gb: remaining_gb(&storage, total),
                progress: progress_fraction(&storage, total),
                over_limit: is_over_limit(&storage, total),
                storage,
            });
        }
        Ok(result)
    }

    pub fn game_count(&self, id: i64) -> Result<i64> {
        Ok(self.conn.query_row(
            "SELECT COUNT(*) FROM game WHERE storage_id = ?1",
            params![id],
            |row| row.get(0),
        )?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn storage(name: &str, batas: Option<f64>) -> Storage {
        Storage {
            id: 0,
            nama: name.into(),
            tipe: StorageType::HddEksternal,
            kapasitas_gb: Some(1000.0),
            batas_gb: batas,
            urutan: 0,
            grup: None,
            folder_path: None,
        }
    }

    #[test]
    fn summaries_follow_capacity_rules() {
        let db = crate::db::Database::open_in_memory().expect("open");
        let repo = StorageRepository::new(db.conn());
        let id = repo.insert(&storage("HDD 1", Some(900.0))).expect("insert");
        db.conn()
            .execute(
                "INSERT INTO game (nama, ukuran_gb, status, storage_id) VALUES
                    ('A', 500, 'SUDAH_ADA', ?1),
                    ('B', 400, 'BELUM_DOWNLOAD', ?1),
                    ('C', 999, 'DIKECUALIKAN', ?1),
                    ('D', 1, 'DIELIMINASI', ?1)",
                params![id],
            )
            .expect("games");

        let summary = repo.summaries().expect("summaries");
        assert_eq!(summary.len(), 1);
        assert_eq!(summary[0].game_count, 2);
        assert_eq!(summary[0].total_gb, 900.0);
        assert!(!summary[0].over_limit);
        assert_eq!(summary[0].remaining_gb, Some(0.0));
    }

    #[test]
    fn cannot_delete_a_storage_that_still_holds_games() {
        let db = crate::db::Database::open_in_memory().expect("open");
        let repo = StorageRepository::new(db.conn());
        let id = repo.insert(&storage("HDD 1", None)).expect("insert");
        db.conn()
            .execute(
                "INSERT INTO game (nama, status, storage_id) VALUES ('A', 'SUDAH_ADA', ?1)",
                params![id],
            )
            .expect("game");
        assert!(repo.delete(id).is_err());
    }
}
