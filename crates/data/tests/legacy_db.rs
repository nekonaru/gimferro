//! Adopts a real GimDeks database when GIMFERROR_LEGACY_DB points at one.
//! The file is personal data and is never committed, so the test is a no-op
//! when the variable is missing (CI always runs it as a no-op).

use gimferro_data::{Database, GameRepository, StorageRepository};

#[test]
fn adopts_a_legacy_gimdeks_database() {
    let Ok(path) = std::env::var("GIMFERROR_LEGACY_DB") else {
        return;
    };

    let dir = tempfile::tempdir().expect("tempdir");
    let copy = dir.path().join("gimferro.db");
    std::fs::copy(&path, &copy).expect("copy the legacy database");

    let db = Database::open(&copy).expect("open the legacy database");
    assert_eq!(db.user_version().expect("version"), 12);
    assert!(db.integrity_ok().expect("integrity"));

    let games = GameRepository::new(db.conn()).all().expect("games");
    assert!(
        !games.is_empty(),
        "the legacy database should contain games"
    );
    let storages = StorageRepository::new(db.conn()).list().expect("storages");
    assert!(
        !storages.is_empty(),
        "the legacy database should contain storages"
    );
}
