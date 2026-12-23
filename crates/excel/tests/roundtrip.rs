use std::collections::HashMap;

use gimferro_core::{Game, GameStatus, Storage, StorageType};
use gimferro_excel::{export_workbook, preview};

fn storage(id: i64, nama: &str, tipe: StorageType, batas: Option<f64>) -> Storage {
    Storage {
        id,
        nama: nama.into(),
        tipe,
        kapasitas_gb: Some(1000.0),
        batas_gb: batas,
        urutan: id as i32,
        grup: None,
        folder_path: None,
    }
}

fn placed(id: i64, nama: &str, size: f64, status: GameStatus, storage_id: i64) -> Game {
    let mut game = Game::new(nama, size, status);
    game.id = id;
    game.storage_id = Some(storage_id);
    game.urutan = id as i32;
    game
}

#[test]
fn workbook_roundtrip_keeps_the_collection() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("Koleksi Game.xlsx");

    let storages = vec![
        storage(1, "HDD Eksternal 1", StorageType::HddEksternal, Some(900.0)),
        storage(2, "Laptop SSD", StorageType::LaptopSsd, None),
    ];

    let mut excluded = Game::new("Genshin Impact", 80.0, GameStatus::Dikecualikan);
    excluded.id = 10;
    excluded.alasan = Some("Online".into());
    let mut eliminated = Game::new("Old Game", 12.0, GameStatus::Dieliminasi);
    eliminated.id = 11;
    eliminated.asal_storage = Some("HDD Eksternal 1".into());
    eliminated.alasan = Some("Diganti remake".into());

    let games = vec![
        placed(1, "Elden Ring", 60.0, GameStatus::BelumDownload, 1),
        placed(2, "Hades", 15.5, GameStatus::SudahAda, 2),
        excluded,
        eliminated,
    ];

    export_workbook(&path, &storages, &games).expect("export");
    assert!(path.is_file());

    let preview = preview(&path).expect("import");
    assert_eq!(preview.storages.len(), 2);
    assert_eq!(preview.games.len(), 4);
    assert_eq!(preview.total_games(), 4);

    let hdd = preview
        .storages
        .iter()
        .find(|s| s.sheet_name == "HDD Eksternal 1")
        .expect("hdd sheet");
    assert_eq!(hdd.game_count, 1);
    assert_eq!(hdd.total_gb, 60.0);
    assert_eq!(hdd.storage.tipe, StorageType::HddEksternal);
    assert_eq!(hdd.storage.batas_gb, Some(900.0));

    let ssd = preview
        .storages
        .iter()
        .find(|s| s.sheet_name == "Laptop SSD")
        .expect("ssd sheet");
    assert_eq!(ssd.game_count, 1);
    assert_eq!(ssd.storage.tipe, StorageType::LaptopSsd);

    let excluded_row = preview
        .games
        .iter()
        .find(|g| g.game.nama == "Genshin Impact")
        .expect("excluded");
    assert_eq!(excluded_row.game.status, GameStatus::Dikecualikan);
    assert_eq!(excluded_row.game.alasan.as_deref(), Some("Online"));

    let eliminated_row = preview
        .games
        .iter()
        .find(|g| g.game.nama == "Old Game")
        .expect("eliminated");
    assert_eq!(eliminated_row.game.status, GameStatus::Dieliminasi);
    assert_eq!(
        eliminated_row.game.asal_storage.as_deref(),
        Some("HDD Eksternal 1")
    );

    let ringkasan = preview.ringkasan.expect("ringkasan sheet");
    let hdd_row = ringkasan
        .rows
        .iter()
        .find(|r| r.label.starts_with("HDD Eksternal 1"))
        .expect("hdd ringkasan row");
    assert_eq!(hdd_row.actual_count, 1);
    assert_eq!(hdd_row.actual_gb, 60.0);
    assert_eq!(hdd_row.expected_count, Some(1));
    assert!(ringkasan.all_match(), "cached formula results must verify");
    let excluded_row = ringkasan
        .rows
        .iter()
        .find(|r| r.label.starts_with("Dikecualikan"))
        .expect("excluded ringkasan row");
    assert_eq!(excluded_row.actual_count, 1);
}

#[test]
fn csv_export_is_reimportable() {
    use gimferro_core::Tag;
    use gimferro_excel::{export_csv, preview_csv};

    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("koleksi.csv");
    let storages = vec![storage(
        1,
        "HDD Eksternal 1",
        StorageType::HddEksternal,
        Some(900.0),
    )];
    let mut game = Game::new("Hades", 15.5, GameStatus::SudahAda);
    game.id = 1;
    game.storage_id = Some(1);
    let mut tags: HashMap<i64, Vec<Tag>> = HashMap::new();
    tags.insert(
        1,
        vec![Tag {
            id: 1,
            nama: "Indie".into(),
            color: None,
        }],
    );

    export_csv(&path, &storages, &[game], &tags).expect("export");
    let preview = preview_csv(&path).expect("preview");
    assert_eq!(preview.rows.len(), 1);
    assert_eq!(preview.rows[0].tags, vec!["Indie"]);
    assert_eq!(
        preview.rows[0].storage_name.as_deref(),
        Some("HDD Eksternal 1")
    );
}
