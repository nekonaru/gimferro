use std::collections::HashMap;
use std::path::Path;

use gimferro_core::rules::parse_gb;
use gimferro_core::{Game, GameStatus, Storage, Tag};
use serde::{Deserialize, Serialize};

use crate::error::Result;

const HEADER: &str = "Nama;Versi;Ukuran (GB);Status;Storage;Tag;Selesai";
const BOM: &[u8] = &[0xEF, 0xBB, 0xBF];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CsvGameRow {
    pub nama: String,
    pub versi: Option<String>,
    pub ukuran_gb: f64,
    pub status: GameStatus,
    pub storage_name: Option<String>,
    pub tags: Vec<String>,
    pub selesai: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CsvImportPreview {
    pub rows: Vec<CsvGameRow>,
    pub warnings: Vec<String>,
}

/// Writes the catalog to a semicolon-separated UTF-8 CSV with a BOM, so both
/// locales of Excel open it directly. Same data shape as the Excel export.
pub fn export_csv(
    path: &Path,
    storages: &[Storage],
    games: &[Game],
    tags_by_game: &HashMap<i64, Vec<Tag>>,
) -> Result<()> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)?;
    }

    let storage_names: HashMap<i64, &str> =
        storages.iter().map(|s| (s.id, s.nama.as_str())).collect();

    let mut sorted: Vec<&Game> = games.iter().collect();
    sorted.sort_by_key(|game| game.nama.to_lowercase());

    let mut writer = csv::WriterBuilder::new()
        .delimiter(b';')
        .terminator(csv::Terminator::CRLF)
        .from_writer(Vec::new());
    writer.write_record(HEADER.split(';'))?;
    for game in sorted {
        let storage = game
            .storage_id
            .and_then(|id| storage_names.get(&id).copied())
            .unwrap_or("");
        let tags = tags_by_game
            .get(&game.id)
            .map(|list| {
                list.iter()
                    .map(|tag| tag.nama.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .unwrap_or_default();
        writer.write_record([
            game.nama.as_str(),
            game.versi.as_deref().unwrap_or(""),
            &format!("{:.1}", game.ukuran_gb),
            game.status.as_excel(),
            storage,
            &tags,
            if game.selesai_main { "1" } else { "0" },
        ])?;
    }

    let body = writer.into_inner().map_err(|error| error.into_error())?;
    let mut bytes = Vec::with_capacity(BOM.len() + body.len());
    bytes.extend_from_slice(BOM);
    bytes.extend_from_slice(&body);
    std::fs::write(path, bytes)?;
    Ok(())
}

/// Reads the semicolon CSV written by [`export_csv`]. Local only.
pub fn preview_csv(path: &Path) -> Result<CsvImportPreview> {
    let bytes = std::fs::read(path)?;
    let text = decode_utf8(&bytes);
    let mut preview = CsvImportPreview::default();

    let mut reader = csv::ReaderBuilder::new()
        .delimiter(b';')
        .flexible(true)
        .has_headers(false)
        .from_reader(text.as_bytes());

    let mut records = reader.records();
    let Some(header) = records.next() else {
        return Ok(preview);
    };
    let header = header?;
    let first = header.get(0).unwrap_or("").trim_start_matches('\u{feff}');
    if !first.contains("Nama") {
        preview
            .warnings
            .push("Header does not match the GimFerro CSV layout.".into());
        return Ok(preview);
    }

    for record in records {
        let record = record?;
        let cell = |index: usize| record.get(index).unwrap_or("").trim();
        let name = cell(0);
        if name.is_empty() {
            continue;
        }
        let size_text = cell(2);
        let size = parse_gb(size_text).unwrap_or(0.0);
        if !size_text.is_empty() && parse_gb(size_text).is_none() {
            preview.warnings.push(format!(
                "Row for \"{name}\": size \"{size_text}\" could not be read; treated as 0."
            ));
        }
        let tags = cell(5)
            .split(',')
            .map(str::trim)
            .filter(|tag| !tag.is_empty())
            .map(str::to_string)
            .collect();
        preview.rows.push(CsvGameRow {
            nama: name.to_string(),
            versi: empty_to_none(cell(1)),
            ukuran_gb: size,
            status: GameStatus::from_text(cell(3)),
            storage_name: empty_to_none(cell(4)),
            tags,
            selesai: cell(6) == "1",
        });
    }

    Ok(preview)
}

fn decode_utf8(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes.strip_prefix(BOM).unwrap_or(bytes)).into_owned()
}

fn empty_to_none(value: &str) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gimferro_core::StorageType;

    fn storage(id: i64, nama: &str) -> Storage {
        Storage {
            id,
            nama: nama.into(),
            tipe: StorageType::HddEksternal,
            kapasitas_gb: Some(1000.0),
            batas_gb: Some(900.0),
            urutan: 0,
            grup: None,
            folder_path: None,
        }
    }

    #[test]
    fn csv_roundtrip() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("koleksi.csv");

        let mut game = Game::new("Hades; edisi khusus", 15.5, GameStatus::SudahAda);
        game.id = 7;
        game.storage_id = Some(1);
        game.versi = Some("1.0".into());
        game.selesai_main = true;
        let tag = Tag {
            id: 1,
            nama: "Roguelike".into(),
            color: None,
        };
        let mut tags = HashMap::new();
        tags.insert(7, vec![tag]);

        export_csv(&path, &[storage(1, "HDD Eksternal 1")], &[game], &tags).expect("export");

        let raw = std::fs::read(&path).expect("read");
        assert_eq!(&raw[..3], BOM, "BOM for Excel");

        let preview = preview_csv(&path).expect("import");
        assert!(preview.warnings.is_empty());
        assert_eq!(preview.rows.len(), 1);
        let row = &preview.rows[0];
        assert_eq!(row.nama, "Hades; edisi khusus");
        assert_eq!(row.ukuran_gb, 15.5);
        assert_eq!(row.status, GameStatus::SudahAda);
        assert_eq!(row.storage_name.as_deref(), Some("HDD Eksternal 1"));
        assert_eq!(row.tags, vec!["Roguelike"]);
        assert!(row.selesai);
    }

    #[test]
    fn rejects_a_foreign_header() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("lain.csv");
        std::fs::write(&path, "a;b;c\n1;2;3\n").expect("write");
        let preview = preview_csv(&path).expect("preview");
        assert!(preview.rows.is_empty());
        assert_eq!(preview.warnings.len(), 1);
    }
}
