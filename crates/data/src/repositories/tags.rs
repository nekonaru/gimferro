use std::collections::HashMap;

use gimferro_core::Tag;
use rusqlite::{Connection, params, params_from_iter, types::Value};

use crate::error::Result;

pub struct TagRepository<'a> {
    conn: &'a Connection,
}

impl<'a> TagRepository<'a> {
    pub fn new(conn: &'a Connection) -> Self {
        Self { conn }
    }

    pub fn list(&self) -> Result<Vec<Tag>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, nama, color FROM tag ORDER BY nama COLLATE NOCASE")?;
        let rows = stmt.query_map([], |row| {
            Ok(Tag {
                id: row.get(0)?,
                nama: row.get(1)?,
                color: row.get(2)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    /// Inserts missing tags and returns the id for every requested name.
    pub fn ensure_many(
        &self,
        names: impl IntoIterator<Item = String>,
    ) -> Result<HashMap<String, i64>> {
        let tx = self.conn.unchecked_transaction()?;
        {
            let mut insert = tx.prepare("INSERT OR IGNORE INTO tag (nama) VALUES (?1)")?;
            for name in names {
                let trimmed = name.trim();
                if !trimmed.is_empty() {
                    insert.execute(params![trimmed])?;
                }
            }
        }
        tx.commit()?;

        let mut stmt = self.conn.prepare("SELECT id, nama FROM tag")?;
        let rows = stmt.query_map([], |row| {
            Ok((row.get::<_, String>(1)?, row.get::<_, i64>(0)?))
        })?;
        let mut map = HashMap::new();
        for row in rows {
            let (name, id) = row?;
            map.insert(name, id);
        }
        Ok(map)
    }

    pub fn tags_for_game(&self, game_id: i64) -> Result<Vec<Tag>> {
        let mut stmt = self.conn.prepare(
            "SELECT t.id, t.nama, t.color FROM tag t
             JOIN game_tag gt ON gt.tag_id = t.id
             WHERE gt.game_id = ?1 ORDER BY t.nama COLLATE NOCASE",
        )?;
        let rows = stmt.query_map(params![game_id], |row| {
            Ok(Tag {
                id: row.get(0)?,
                nama: row.get(1)?,
                color: row.get(2)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn tags_for_games(&self, game_ids: &[i64]) -> Result<HashMap<i64, Vec<Tag>>> {
        let mut map: HashMap<i64, Vec<Tag>> = HashMap::new();
        if game_ids.is_empty() {
            return Ok(map);
        }
        let placeholders = vec!["?"; game_ids.len()].join(", ");
        let sql = format!(
            "SELECT gt.game_id, t.id, t.nama, t.color FROM tag t
             JOIN game_tag gt ON gt.tag_id = t.id
             WHERE gt.game_id IN ({placeholders}) ORDER BY t.nama COLLATE NOCASE"
        );
        let values: Vec<Value> = game_ids.iter().map(|id| Value::Integer(*id)).collect();
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(params_from_iter(values.iter()), |row| {
            Ok((
                row.get::<_, i64>(0)?,
                Tag {
                    id: row.get(1)?,
                    nama: row.get(2)?,
                    color: row.get(3)?,
                },
            ))
        })?;
        for row in rows {
            let (game_id, tag) = row?;
            map.entry(game_id).or_default().push(tag);
        }
        Ok(map)
    }

    pub fn set_tags(&self, game_id: i64, tag_ids: &[i64]) -> Result<()> {
        let tx = self.conn.unchecked_transaction()?;
        tx.execute("DELETE FROM game_tag WHERE game_id = ?1", params![game_id])?;
        {
            let mut insert =
                tx.prepare("INSERT OR IGNORE INTO game_tag (game_id, tag_id) VALUES (?1, ?2)")?;
            for tag_id in tag_ids {
                insert.execute(params![game_id, tag_id])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    pub fn set_color(&self, tag_id: i64, color: Option<&str>) -> Result<()> {
        self.conn.execute(
            "UPDATE tag SET color = ?2 WHERE id = ?1",
            params![tag_id, color],
        )?;
        Ok(())
    }

    pub fn rename(&self, tag_id: i64, new_name: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE tag SET nama = ?2 WHERE id = ?1",
            params![tag_id, new_name],
        )?;
        Ok(())
    }

    pub fn delete(&self, tag_id: i64) -> Result<()> {
        self.conn
            .execute("DELETE FROM tag WHERE id = ?1", params![tag_id])?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Database;
    use gimferro_core::{Game, GameStatus};

    #[test]
    fn ensure_and_attach_tags() {
        let db = Database::open_in_memory().expect("open");
        let game_id = crate::repositories::GameRepository::new(db.conn())
            .insert(&Game::new("Hades", 15.0, GameStatus::SudahAda))
            .expect("game");

        let tags = TagRepository::new(db.conn());
        let map = tags
            .ensure_many(vec![
                "RPG".to_string(),
                "Indie".to_string(),
                "RPG".to_string(),
            ])
            .expect("ensure");
        assert_eq!(map.len(), 2);

        tags.set_tags(game_id, &[map["RPG"], map["Indie"]])
            .expect("attach");
        assert_eq!(tags.tags_for_game(game_id).expect("tags").len(), 2);

        let all = tags.tags_for_games(&[game_id]).expect("batch");
        assert_eq!(all[&game_id].len(), 2);

        tags.set_tags(game_id, &[]).expect("clear");
        assert!(tags.tags_for_game(game_id).expect("tags").is_empty());
    }
}
