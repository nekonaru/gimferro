use chrono::{DateTime, Utc};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::repositories::games::parse_time;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivityEntry {
    pub id: i64,
    pub waktu: DateTime<Utc>,
    pub aksi: String,
    pub game_id: Option<i64>,
    pub detail: String,
    pub before_json: Option<String>,
    pub after_json: Option<String>,
}

pub struct ActivityRepository<'a> {
    conn: &'a Connection,
}

impl<'a> ActivityRepository<'a> {
    pub fn new(conn: &'a Connection) -> Self {
        Self { conn }
    }

    pub fn log(
        &self,
        aksi: &str,
        game_id: Option<i64>,
        detail: &str,
        before_json: Option<&str>,
        after_json: Option<&str>,
    ) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO aktivitas (aksi, game_id, detail, before_json, after_json)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![aksi, game_id, detail, before_json, after_json],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn list(&self, limit: u32) -> Result<Vec<ActivityEntry>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, waktu, aksi, game_id, detail, before_json, after_json
             FROM aktivitas ORDER BY id DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit], |row| {
            let waktu: String = row.get(1)?;
            Ok(ActivityEntry {
                id: row.get(0)?,
                waktu: parse_time(&waktu),
                aksi: row.get(2)?,
                game_id: row.get(3)?,
                detail: row.get(4)?,
                before_json: row.get(5)?,
                after_json: row.get(6)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn get(&self, id: i64) -> Result<Option<ActivityEntry>> {
        Ok(self
            .conn
            .query_row(
                "SELECT id, waktu, aksi, game_id, detail, before_json, after_json
                 FROM aktivitas WHERE id = ?1",
                params![id],
                |row| {
                    let waktu: String = row.get(1)?;
                    Ok(ActivityEntry {
                        id: row.get(0)?,
                        waktu: parse_time(&waktu),
                        aksi: row.get(2)?,
                        game_id: row.get(3)?,
                        detail: row.get(4)?,
                        before_json: row.get(5)?,
                        after_json: row.get(6)?,
                    })
                },
            )
            .optional()?)
    }

    /// Keep the log bounded; the newest `keep` entries survive.
    pub fn prune(&self, keep: u32) -> Result<usize> {
        Ok(self.conn.execute(
            "DELETE FROM aktivitas WHERE id NOT IN (SELECT id FROM aktivitas ORDER BY id DESC LIMIT ?1)",
            params![keep],
        )?)
    }
}
