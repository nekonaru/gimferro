//! Prints what the importer reads from a Koleksi_Game.xlsx file.
//!
//! Usage: cargo run -p gimferro-excel --example inspect -- "path/to/Koleksi Game.xlsx"
//!
//! Handy for comparing the Rust importer with the C# version sheet by sheet.

use std::path::Path;

fn main() {
    let path = std::env::args().nth(1).expect("usage: inspect <xlsx path>");
    let preview = gimferro_excel::preview(Path::new(&path)).expect("preview");

    println!("storages: {}", preview.total_storages());
    for storage in &preview.storages {
        println!(
            "- {} [{:?}]: {} games, {:.1} GB, capacity {:?}, limit {:?}",
            storage.sheet_name,
            storage.storage.tipe,
            storage.game_count,
            storage.total_gb,
            storage.storage.kapasitas_gb,
            storage.storage.batas_gb,
        );
    }
    println!("games: {}", preview.total_games());
    println!("skipped sheets: {:?}", preview.skipped_sheets);
    println!("warnings: {:?}", preview.warnings);

    if let Some(ringkasan) = &preview.ringkasan {
        println!("ringkasan all match: {}", ringkasan.all_match());
        for row in &ringkasan.rows {
            if !row.matches() {
                println!(
                    "- MISMATCH {}: expected {:?} games / {:?} GB, actual {} games / {:.1} GB",
                    row.label, row.expected_count, row.expected_gb, row.actual_count, row.actual_gb,
                );
            }
        }
    }
}
