use gimferro_core::RiwayatEntry;
use rusqlite::{Connection, params};

use crate::error::Result;
use crate::repositories::games::parse_time;

pub struct HistoryRepository<'a> {
    conn: &'a Connection,
}

impl<'a> HistoryRepository<'a> {
    pub fn new(conn: &'a Connection) -> Self {
        Self { conn }
    }

    pub fn recent(&self, limit: u32) -> Result<Vec<RiwayatEntry>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, game_id, dari_storage_id, ke_storage_id, waktu
             FROM riwayat ORDER BY id DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit], |row| {
            let waktu: String = row.get(4)?;
            Ok(RiwayatEntry {
                id: row.get(0)?,
                game_id: row.get(1)?,
                dari_storage_id: row.get(2)?,
                ke_storage_id: row.get(3)?,
                waktu: parse_time(&waktu),
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn for_game(&self, game_id: i64) -> Result<Vec<RiwayatEntry>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, game_id, dari_storage_id, ke_storage_id, waktu
             FROM riwayat WHERE game_id = ?1 ORDER BY id DESC",
        )?;
        let rows = stmt.query_map(params![game_id], |row| {
            let waktu: String = row.get(4)?;
            Ok(RiwayatEntry {
                id: row.get(0)?,
                game_id: row.get(1)?,
                dari_storage_id: row.get(2)?,
                ke_storage_id: row.get(3)?,
                waktu: parse_time(&waktu),
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn record(
        &self,
        game_id: i64,
        dari_storage_id: Option<i64>,
        ke_storage_id: Option<i64>,
    ) -> Result<()> {
        self.conn.execute(
            "INSERT INTO riwayat (game_id, dari_storage_id, ke_storage_id) VALUES (?1, ?2, ?3)",
            params![game_id, dari_storage_id, ke_storage_id],
        )?;
        Ok(())
    }
}
