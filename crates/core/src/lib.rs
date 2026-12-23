//! Domain models and shared rules for GimFerro.
//!
//! This crate has no database, file system or UI dependency. Every rule that
//! decides a number shown to the user (capacity, remaining space, parsed sizes,
//! duplicate names) lives here so it can be tested on its own.

pub mod enums;
pub mod models;
pub mod rules;

pub use enums::{GameStatus, StorageType};
pub use models::{Game, RiwayatEntry, Storage, StorageSummary, Tag};
