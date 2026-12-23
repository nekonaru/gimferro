use std::path::{Path, PathBuf};

use chrono::Utc;
use rusqlite::{Connection, OpenFlags};

use crate::db::Database;
use crate::error::{DataError, Result};

pub const BACKUP_PREFIX: &str = "gimferro-backup-";

/// Creates, lists, prunes and restores database snapshots.
pub struct BackupService {
    dir: PathBuf,
    max_backups: usize,
}

impl BackupService {
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self {
            dir: dir.into(),
            max_backups: 20,
        }
    }

    pub fn with_max_backups(mut self, max: usize) -> Self {
        self.max_backups = max.max(1);
        self
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Copy the live database into a timestamped backup file.
    ///
    /// Uses `VACUUM INTO`, which writes a consistent, compact snapshot
    /// (including content still in the WAL) without locking the app for long.
    pub fn create(&self, db: &Database) -> Result<PathBuf> {
        self.create_protected(db, None)
    }

    /// Like [`create`](Self::create), but never prunes `protect` (the backup
    /// being restored) even when the retention limit is reached.
    pub fn create_protected(&self, db: &Database, protect: Option<&Path>) -> Result<PathBuf> {
        std::fs::create_dir_all(&self.dir)?;
        let stamp = Utc::now().format("%Y%m%d-%H%M%S-%6f");
        let unique = format!("{:08x}", std::process::id());
        let mut destination = self.dir.join(format!("{BACKUP_PREFIX}{stamp}-{unique}.db"));
        let mut suffix = 1;
        while destination.exists() {
            destination = self
                .dir
                .join(format!("{BACKUP_PREFIX}{stamp}-{unique}-{suffix}.db"));
            suffix += 1;
        }
        db.conn().execute(
            "VACUUM INTO ?1",
            rusqlite::params![destination.to_string_lossy()],
        )?;
        self.prune(protect)?;
        Ok(destination)
    }

    pub fn list(&self) -> Vec<PathBuf> {
        let Ok(entries) = std::fs::read_dir(&self.dir) else {
            return Vec::new();
        };
        let mut files: Vec<PathBuf> = entries
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.path())
            .filter(|path| {
                path.file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.starts_with(BACKUP_PREFIX) && name.ends_with(".db"))
            })
            .collect();
        files.sort();
        files.reverse();
        files
    }

    pub fn prune(&self, protect: Option<&Path>) -> Result<()> {
        let protected = protect.map(|p| p.to_path_buf());
        for old in self.list().into_iter().skip(self.max_backups) {
            if protected.as_deref() == Some(old.as_path()) {
                continue;
            }
            let _ = std::fs::remove_file(old);
        }
        Ok(())
    }

    /// Restore a backup into the live database after validating it.
    pub fn restore(&self, db: &mut Database, backup: impl AsRef<Path>) -> Result<PathBuf> {
        let backup = backup.as_ref();
        if !backup.is_file() {
            return Err(DataError::NotFound(backup.display().to_string()));
        }
        validate_backup(backup)?;
        let safety = self.create_protected(db, Some(backup))?;
        db.restore_from(backup)?;
        Ok(safety)
    }
}

/// A backup must be a healthy SQLite file with the three core tables.
pub fn validate_backup(path: &Path) -> Result<()> {
    let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let check: String = conn.query_row("PRAGMA integrity_check;", [], |row| row.get(0))?;
    if !check.eq_ignore_ascii_case("ok") {
        return Err(DataError::Invalid(
            "backup is damaged (integrity_check failed)".into(),
        ));
    }
    let tables: i64 = conn.query_row(
        "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name IN ('storage','game','riwayat')",
        [],
        |row| row.get(0),
    )?;
    if tables != 3 {
        return Err(DataError::Invalid(
            "file is not a GimFerro or GimDeks database".into(),
        ));
    }
    Ok(())
}

/// Raw snapshot used only for the pre-migration safety backup.
pub(crate) fn copy_database_file(
    conn: &Connection,
    _source: &Path,
    backups_dir: &Path,
) -> Result<PathBuf> {
    std::fs::create_dir_all(backups_dir)?;
    let destination = backups_dir.join(format!(
        "{BACKUP_PREFIX}pre-upgrade-{}.db",
        Utc::now().format("%Y%m%d-%H%M%S")
    ));
    if destination.exists() {
        std::fs::remove_file(&destination)?;
    }
    conn.execute(
        "VACUUM INTO ?1",
        rusqlite::params![destination.to_string_lossy()],
    )?;
    Ok(destination)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backup_restore_roundtrip() {
        let dir = tempfile::tempdir().expect("tempdir");
        let db_path = dir.path().join("gimferro.db");
        let mut db = Database::open(&db_path).expect("open");
        db.conn()
            .execute(
                "INSERT INTO storage (nama, tipe) VALUES ('HDD 1', 'HDD_EKSTERNAL')",
                [],
            )
            .expect("insert");
        let live: i64 = db
            .conn()
            .query_row("SELECT COUNT(*) FROM storage", [], |row| row.get(0))
            .expect("live count");
        assert_eq!(live, 1, "row is committed on the live connection");

        let backups = BackupService::new(dir.path().join("backups"));
        let file = backups.create(&db).expect("backup");
        assert!(file.is_file());
        {
            let check = Connection::open(&file).expect("open backup");
            let rows: i64 = check
                .query_row("SELECT COUNT(*) FROM storage", [], |row| row.get(0))
                .expect("count in backup");
            assert_eq!(rows, 1, "backup must contain the committed row");
        }

        db.conn()
            .execute("DELETE FROM storage", [])
            .expect("delete");
        let safety = backups.restore(&mut db, &file).expect("restore");
        assert!(safety.is_file());

        let fresh = Connection::open(&db_path).expect("fresh open");
        let fresh_count: i64 = fresh
            .query_row("SELECT COUNT(*) FROM storage", [], |row| row.get(0))
            .expect("fresh count");
        assert_eq!(fresh_count, 1, "the file on disk is restored");

        let count: i64 = db
            .conn()
            .query_row("SELECT COUNT(*) FROM storage", [], |row| row.get(0))
            .expect("count");
        assert_eq!(count, 1);
    }

    #[test]
    fn rejects_a_non_database_file() {
        let dir = tempfile::tempdir().expect("tempdir");
        let bogus = dir.path().join("bogus.db");
        std::fs::write(&bogus, b"not a database").expect("write");
        assert!(validate_backup(&bogus).is_err());
    }
}
