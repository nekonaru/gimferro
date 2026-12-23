use chrono::{DateTime, Utc};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::repositories::games::{format_time, parse_time};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveSession {
    pub id: i64,
    pub game_id: i64,
    pub mulai: DateTime<Utc>,
    pub sumber: String,
}

pub struct SessionRepository<'a> {
    conn: &'a Connection,
}

impl<'a> SessionRepository<'a> {
    pub fn new(conn: &'a Connection) -> Self {
        Self { conn }
    }

    pub fn start(&self, game_id: i64, sumber: &str) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO sesi_main (game_id, mulai, sumber) VALUES (?1, ?2, ?3)",
            params![game_id, format_time(&Utc::now()), sumber],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Close a session and add its duration to the game totals.
    pub fn finish(&self, session_id: i64, durasi_detik: i64) -> Result<()> {
        let tx = self.conn.unchecked_transaction()?;
        let game_id: Option<i64> = tx
            .query_row(
                "SELECT game_id FROM sesi_main WHERE id = ?1 AND selesai IS NULL",
                params![session_id],
                |row| row.get(0),
            )
            .optional()?;
        let Some(game_id) = game_id else {
            return Ok(()); // already finished
        };
        let duration = durasi_detik.max(0);
        tx.execute(
            "UPDATE sesi_main SET selesai = ?2, durasi_detik = ?3 WHERE id = ?1",
            params![session_id, format_time(&Utc::now()), duration],
        )?;
        tx.execute(
            "UPDATE game SET total_detik = total_detik + ?2, jumlah_main = jumlah_main + 1, dimainkan_pada = ?3 WHERE id = ?1",
            params![game_id, duration, format_time(&Utc::now())],
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn active(&self) -> Result<Vec<ActiveSession>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, game_id, mulai, sumber FROM sesi_main WHERE selesai IS NULL ORDER BY id DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            let mulai: String = row.get(2)?;
            Ok(ActiveSession {
                id: row.get(0)?,
                game_id: row.get(1)?,
                mulai: parse_time(&mulai),
                sumber: row.get(3)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    /// Session history for one game: (started, duration seconds).
    pub fn for_game(&self, game_id: i64, limit: u32) -> Result<Vec<(DateTime<Utc>, i64)>> {
        let mut stmt = self.conn.prepare(
            "SELECT mulai, durasi_detik FROM sesi_main
             WHERE game_id = ?1 AND selesai IS NOT NULL ORDER BY id DESC LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![game_id, limit], |row| {
            let mulai: String = row.get(0)?;
            Ok((parse_time(&mulai), row.get(1)?))
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn week_total_seconds(&self) -> Result<i64> {
        Ok(self.conn.query_row(
            "SELECT COALESCE(SUM(durasi_detik), 0) FROM sesi_main
             WHERE mulai >= datetime('now', '-7 days')",
            [],
            |row| row.get(0),
        )?)
    }
}
