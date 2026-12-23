use std::path::{Path, PathBuf};
use std::time::Duration;

use rusqlite::{Connection, OptionalExtension};

use crate::error::Result;
use crate::migrations::MIGRATIONS;

/// A SQLite connection plus the schema version bookkeeping.
pub struct Database {
    conn: Connection,
    path: Option<PathBuf>,
}

impl Database {
    /// Open (or create) the database at `path` and apply pending migrations.
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref().to_path_buf();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(&path)?;
        let mut database = Self {
            conn,
            path: Some(path),
        };
        database.configure()?;
        database.ensure_created()?;
        Ok(database)
    }

    /// In-memory database, used by tests and by the import preview.
    pub fn open_in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory()?;
        let mut database = Self { conn, path: None };
        database.configure()?;
        database.ensure_created()?;
        Ok(database)
    }

    fn configure(&self) -> Result<()> {
        self.conn.busy_timeout(Duration::from_secs(10))?;
        self.conn.execute_batch("PRAGMA foreign_keys = ON;")?;
        if self.path.is_some() {
            self.conn
                .execute_batch("PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL;")?;
        }
        Ok(())
    }

    pub fn conn(&self) -> &Connection {
        &self.conn
    }

    pub fn conn_mut(&mut self) -> &mut Connection {
        &mut self.conn
    }

    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    pub fn user_version(&self) -> Result<i64> {
        Ok(self
            .conn
            .query_row("PRAGMA user_version;", [], |row| row.get(0))?)
    }

    /// Apply every migration newer than `PRAGMA user_version`.
    ///
    /// When an existing database needs an upgrade, a copy is made first so a
    /// failed migration can never strand the last known-good schema.
    pub fn ensure_created(&mut self) -> Result<()> {
        let version = self.user_version()?;
        let target = MIGRATIONS.len() as i64;
        if version >= target {
            return Ok(());
        }

        if version > 0
            && let Some(path) = &self.path
        {
            let backups = path.parent().unwrap_or(Path::new(".")).join("backups");
            let _ = crate::backup::copy_database_file(&self.conn, path, &backups);
        }

        for (index, sql) in MIGRATIONS.iter().enumerate().skip(version as usize) {
            let tx = self.conn.transaction()?;
            tx.execute_batch(sql)?;
            tx.pragma_update(None, "user_version", (index + 1) as i64)?;
            tx.commit()?;
        }

        Ok(())
    }

    /// Quick sanity check used before showing a database to the user.
    pub fn integrity_ok(&self) -> Result<bool> {
        let result: Option<String> = self
            .conn
            .query_row("PRAGMA integrity_check;", [], |row| row.get(0))
            .optional()?;
        Ok(result.as_deref() == Some("ok"))
    }

    /// Replace the current content with a validated backup.
    ///
    /// For file-backed databases the connection is closed and the file is
    /// swapped atomically (WAL and SHM side files removed first), which is the
    /// only restore that is reliable in WAL mode. An in-memory database uses
    /// the SQLite backup API instead. The caller should take a fresh backup
    /// before calling this.
    pub fn restore_from(&mut self, backup_path: impl AsRef<Path>) -> Result<()> {
        let backup_path = backup_path.as_ref();
        crate::backup::validate_backup(backup_path)?;

        let Some(path) = self.path.clone() else {
            let source = Connection::open_with_flags(
                backup_path,
                rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
            )?;
            let backup = rusqlite::backup::Backup::new(&source, &mut self.conn)?;
            backup.run_to_completion(64, Duration::from_millis(5), None)?;
            return Ok(());
        };

        let _ = self.conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);");
        let placeholder = Connection::open_in_memory()?;
        let old = std::mem::replace(&mut self.conn, placeholder);
        old.close().map_err(|(_, error)| error)?;

        let temp = path.with_extension("restore-tmp");
        std::fs::copy(backup_path, &temp)?;
        for suffix in ["-wal", "-shm"] {
            let mut side = path.as_os_str().to_owned();
            side.push(suffix);
            let _ = std::fs::remove_file(PathBuf::from(side));
        }
        std::fs::rename(&temp, &path)?;
        self.conn = Connection::open(&path)?;
        self.configure()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_all_tables_and_sets_the_version() {
        let db = Database::open_in_memory().expect("open");
        assert_eq!(db.user_version().expect("version"), 12);
        assert!(db.integrity_ok().expect("integrity"));

        let tables: i64 = db
            .conn()
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name IN ('game','storage','riwayat','tag','sesi_main','aktivitas')",
                [],
                |row| row.get(0),
            )
            .expect("count");
        assert_eq!(tables, 6);
    }

    #[test]
    fn reopening_does_not_reapply_migrations() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("gimferro.db");
        {
            let db = Database::open(&path).expect("open");
            assert_eq!(db.user_version().expect("version"), 12);
        }
        let db = Database::open(&path).expect("reopen");
        assert_eq!(db.user_version().expect("version"), 12);
    }
}
