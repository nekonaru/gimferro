//! SQLite persistence for GimFerro.
//!
//! The schema is the same 12-migration schema as the original GimDeks
//! database, tracked in `PRAGMA user_version`, so an old database file can be
//! adopted by the new app without losing data.

pub mod backup;
pub mod db;
pub mod error;
pub mod migrations;
pub mod paths;
pub mod repositories;
pub mod settings;

pub use backup::BackupService;
pub use db::Database;
pub use error::{DataError, Result};
pub use paths::DataPaths;
pub use repositories::{
    ActivityEntry, ActivityRepository, GameFilter, GameRepository, GameSort, HistoryRepository,
    SessionRepository, SortDirection, StorageRepository, TagRepository,
};
pub use settings::AppSettings;
