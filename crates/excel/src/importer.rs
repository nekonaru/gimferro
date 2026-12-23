use std::path::Path;
use std::sync::LazyLock;

use calamine::{Data, DataType, Range, Reader, open_workbook_auto};
use gimferro_core::rules::parse_gb;
use gimferro_core::{Game, GameStatus, Storage, StorageType};
use regex::Regex;

use crate::error::{ExcelError, Result};
use crate::models::{
    GamePreview, ImportPreview, RingkasanComparison, RingkasanRow, StoragePreview,
};

const MAX_FILE_BYTES: u64 = 50 * 1024 * 1024;
const MAX_UNCOMPRESSED_BYTES: u64 = 256 * 1024 * 1024;

static HDD_EKSTERNAL_SHEET: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^HDD Eksternal \d+").expect("valid hdd sheet pattern"));
static LAPTOP_HDD_SHEET: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^Laptop HDD \d+").expect("valid laptop hdd pattern"));
static LAPTOP_SSD_SHEET: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^Laptop SSD").expect("valid laptop ssd pattern"));
static TERABYTE_TITLE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)(?<tb>\d+([.,]\d+)?)\s*TB").expect("valid TB pattern"));
static BATAS_TITLE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)Maks[^0-9]*(?<gb>\d+([.,]\d+)?)\s*GB").expect("valid limit pattern")
});
static PARENTHESES: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\([^)]*\)").expect("valid parentheses pattern"));
static WHITESPACE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\s+").expect("valid whitespace pattern"));

/// Read the Koleksi_Game.xlsx layout by content patterns, never fixed cell
/// positions. The workbook is only read, never written.
pub fn preview(path: &Path) -> Result<ImportPreview> {
    validate_file(path)?;

    let mut workbook = open_workbook_auto(path)?;
    let sheet_names = workbook.sheet_names();
    let mut preview = ImportPreview::default();

    for name in &sheet_names {
        let sheet_name = name.trim().to_string();
        if sheet_name.eq_ignore_ascii_case("Ringkasan") {
            continue;
        }

        let range = workbook.worksheet_range(name)?;
        let formulas = workbook.worksheet_formula(name).unwrap_or_default();

        let Some(header_row) = find_header_row(&range) else {
            preview.skipped_sheets.push(sheet_name);
            continue;
        };
        let header = analyze_header(&range, header_row);

        if let Some(classification) = classify_storage_sheet(&sheet_name) {
            let storage = build_storage(
                &range,
                &sheet_name,
                &classification,
                preview.storages.len(),
                &mut preview.warnings,
            );
            let games = read_rows(
                &range,
                &formulas,
                header_row,
                &header,
                classification.status,
                None,
                None,
                &sheet_name,
                &mut preview.warnings,
            );
            preview.storages.push(StoragePreview {
                sheet_name: sheet_name.clone(),
                storage,
                game_count: games.len() as i64,
                total_gb: games.iter().map(|g| g.game.ukuran_gb).sum(),
            });
            preview.games.extend(games);
            continue;
        }

        let is_excluded = sheet_name.eq_ignore_ascii_case("Dikecualikan")
            || (header.has_alasan && !header.has_asal);
        if is_excluded {
            let rows = read_rows(
                &range,
                &formulas,
                header_row,
                &header,
                GameStatus::Dikecualikan,
                header.alasan_col.or(header.third_col),
                None,
                &sheet_name,
                &mut preview.warnings,
            );
            preview.games.extend(rows);
            continue;
        }

        let is_eliminated = sheet_name.eq_ignore_ascii_case("Game Dieliminasi") || header.has_asal;
        if is_eliminated {
            let asal = header.asal_col.or(if header.alasan_col.is_none() {
                header.third_col
            } else {
                None
            });
            let rows = read_rows(
                &range,
                &formulas,
                header_row,
                &header,
                GameStatus::Dieliminasi,
                header.alasan_col,
                asal,
                &sheet_name,
                &mut preview.warnings,
            );
            preview.games.extend(rows);
            continue;
        }

        preview.skipped_sheets.push(sheet_name);
    }

    if let Some(name) = sheet_names
        .iter()
        .find(|name| name.trim().eq_ignore_ascii_case("Ringkasan"))
    {
        let range = workbook.worksheet_range(name)?;
        preview.ringkasan = Some(build_ringkasan(&range, &preview.storages, &preview.games));
    }

    Ok(preview)
}

fn validate_file(path: &Path) -> Result<()> {
    if !path.is_file() {
        return Err(ExcelError::Invalid(format!(
            "file not found: {}",
            path.display()
        )));
    }
    let size = std::fs::metadata(path)?.len();
    if size > MAX_FILE_BYTES {
        return Err(ExcelError::Invalid(format!(
            "the Excel file is too large ({} MB). Maximum is 50 MB.",
            size / (1024 * 1024)
        )));
    }
    check_decompression_budget(path)?;
    Ok(())
}

/// An .xlsx is a zip. Reject it up front when the decompressed payload would be
/// unreasonably large (decompression bomb).
fn check_decompression_budget(path: &Path) -> Result<()> {
    let file = std::fs::File::open(path)?;
    let mut archive = zip::ZipArchive::new(file)
        .map_err(|error| ExcelError::Invalid(format!("not a valid xlsx archive: {error}")))?;
    let mut total: u64 = 0;
    for index in 0..archive.len() {
        let entry = archive
            .by_index(index)
            .map_err(|error| ExcelError::Invalid(format!("broken xlsx entry: {error}")))?;
        total = total.saturating_add(entry.size());
        if total > MAX_UNCOMPRESSED_BYTES {
            return Err(ExcelError::Invalid(
                "the Excel file expands to too much data (maximum 256 MB)".into(),
            ));
        }
    }
    Ok(())
}

#[derive(Debug, Clone, Copy)]
struct StorageClassification {
    tipe: StorageType,
    status: GameStatus,
    kapasitas_gb: Option<f64>,
    batas_gb: Option<f64>,
}

fn classify_storage_sheet(sheet_name: &str) -> Option<StorageClassification> {
    if HDD_EKSTERNAL_SHEET.is_match(sheet_name) {
        return Some(StorageClassification {
            tipe: StorageType::HddEksternal,
            status: GameStatus::BelumDownload,
            kapasitas_gb: Some(1000.0),
            batas_gb: Some(900.0),
        });
    }
    if LAPTOP_HDD_SHEET.is_match(sheet_name) {
        return Some(StorageClassification {
            tipe: StorageType::LaptopHdd,
            status: GameStatus::SudahAda,
            kapasitas_gb: None,
            batas_gb: None,
        });
    }
    if LAPTOP_SSD_SHEET.is_match(sheet_name) {
        return Some(StorageClassification {
            tipe: StorageType::LaptopSsd,
            status: GameStatus::SudahAda,
            kapasitas_gb: None,
            batas_gb: None,
        });
    }
    None
}

fn bounds<T: calamine::CellType>(range: &Range<T>) -> ((u32, u32), (u32, u32)) {
    let start = range.start().unwrap_or((0, 0));
    let end = range.end().unwrap_or(start);
    (start, end)
}

fn find_header_row(range: &Range<Data>) -> Option<u32> {
    let (start, end) = bounds(range);
    let limit = (start.0 + 15).min(end.0 + 1);
    for row in start.0..limit {
        for col in start.1..=end.1 {
            if let Some(cell) = range.get_value((row, col))
                && cell_text(cell).trim().eq_ignore_ascii_case("Nama Game")
            {
                return Some(row);
            }
        }
    }
    None
}

#[derive(Debug, Default)]
struct Header {
    nama_col: Option<u32>,
    ukuran_col: Option<u32>,
    third_col: Option<u32>,
    alasan_col: Option<u32>,
    asal_col: Option<u32>,
    has_alasan: bool,
    has_asal: bool,
}

fn analyze_header(range: &Range<Data>, header_row: u32) -> Header {
    let (start, end) = bounds(range);
    let mut header = Header::default();

    for col in start.1..=end.1 {
        let Some(cell) = range.get_value((header_row, col)) else {
            continue;
        };
        if cell.is_empty() {
            continue;
        }
        let text = cell_text(cell).trim().to_string();

        if text.eq_ignore_ascii_case("Nama Game") {
            header.nama_col = Some(col);
            continue;
        }
        if text.to_lowercase().starts_with("ukuran") {
            header.ukuran_col = Some(col);
            continue;
        }
        if text.to_lowercase().starts_with("no") {
            continue; // row number column
        }

        let lower = text.to_lowercase();
        let is_alasan = lower.starts_with("alasan");
        let mentions_alasan = lower.contains("alasan");
        let is_asal = lower.starts_with("asal");
        if lower.contains("asal") {
            header.has_asal = true;
        }
        if is_alasan && !is_asal {
            header.alasan_col = Some(col);
            header.has_alasan = true;
        }
        if is_asal && !mentions_alasan {
            header.asal_col = Some(col);
        }
        if mentions_alasan {
            header.has_alasan = true;
        }
        header.third_col = Some(col);
    }

    header
}

fn build_storage(
    range: &Range<Data>,
    sheet_name: &str,
    classification: &StorageClassification,
    order: usize,
    warnings: &mut Vec<String>,
) -> Storage {
    let mut kapasitas = classification.kapasitas_gb;
    let mut batas = classification.batas_gb;

    let title = range.get_value((0, 0)).map(cell_text).unwrap_or_default();

    if let Some(captures) = TERABYTE_TITLE.captures(&title)
        && let Some(tb) = captures.name("tb").and_then(|m| parse_gb(m.as_str()))
    {
        kapasitas = Some(tb * 1000.0);
    }
    if let Some(captures) = BATAS_TITLE.captures(&title)
        && let Some(gb) = captures.name("gb").and_then(|m| parse_gb(m.as_str()))
    {
        batas = Some(gb);
    }

    if classification.tipe == StorageType::HddEksternal && (kapasitas.is_none() || batas.is_none())
    {
        warnings.push(format!(
            "Sheet {sheet_name}: storage title does not include capacity or limit; defaulting to 1000 GB / 900 GB."
        ));
        kapasitas.get_or_insert(1000.0);
        batas.get_or_insert(900.0);
    }

    Storage {
        id: 0,
        nama: sheet_name.to_string(),
        tipe: classification.tipe,
        kapasitas_gb: kapasitas,
        batas_gb: batas,
        urutan: order as i32,
        grup: None,
        folder_path: None,
    }
}

#[allow(clippy::too_many_arguments)]
fn read_rows(
    range: &Range<Data>,
    formulas: &Range<String>,
    header_row: u32,
    header: &Header,
    status: GameStatus,
    alasan_col: Option<u32>,
    asal_col: Option<u32>,
    sheet_name: &str,
    warnings: &mut Vec<String>,
) -> Vec<GamePreview> {
    let Some(nama_col) = header.nama_col else {
        return Vec::new();
    };
    let mut games = Vec::new();
    let (_, end) = bounds(range);
    for row in header_row + 1..=end.0 {
        let nama = range
            .get_value((row, nama_col))
            .map(cell_text)
            .unwrap_or_default()
            .trim()
            .to_string();
        if nama.is_empty() {
            continue;
        }

        // Only a formula-bearing TOTAL row is the footer. A real game named
        // TOTAL must not truncate the sheet.
        if nama.eq_ignore_ascii_case("TOTAL")
            && let Some(ukuran_col) = header.ukuran_col
        {
            let has_formula = formulas
                .get_value((row, ukuran_col))
                .is_some_and(|formula| !formula.trim().is_empty());
            if has_formula {
                break;
            }
        }

        let mut ukuran = 0.0;
        if let Some(ukuran_col) = header.ukuran_col {
            let cell = range.get_value((row, ukuran_col));
            let raw = cell.and_then(read_number);
            if raw.is_none() && cell.is_some_and(|value| !value.is_empty()) {
                warnings.push(format!(
                    "Sheet {sheet_name} row {}: size \"{}\" could not be read; treated as 0.",
                    row + 1,
                    cell.map(cell_text).unwrap_or_default().trim()
                ));
            }
            ukuran = raw.unwrap_or(0.0);
        }

        let alasan = alasan_col
            .and_then(|col| range.get_value((row, col)))
            .map(cell_text)
            .and_then(empty_to_none);
        let asal = asal_col
            .and_then(|col| range.get_value((row, col)))
            .map(cell_text)
            .and_then(empty_to_none);

        let mut game = Game::new(nama, ukuran, status);
        game.alasan = alasan;
        game.asal_storage = asal;
        game.urutan = games.len() as i32 + 1;
        games.push(GamePreview {
            sheet_name: sheet_name.to_string(),
            game,
        });
    }
    games
}

fn empty_to_none(value: String) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

fn cell_text(cell: &Data) -> String {
    match cell {
        Data::Empty => String::new(),
        Data::String(value) => value.clone(),
        Data::Int(value) => value.to_string(),
        Data::Float(value) => {
            if value.fract() == 0.0 {
                format!("{value:.0}")
            } else {
                value.to_string()
            }
        }
        Data::Bool(value) => {
            if *value {
                "TRUE".into()
            } else {
                "FALSE".into()
            }
        }
        Data::DateTime(value) => value.as_f64().to_string(),
        Data::DateTimeIso(value) | Data::DurationIso(value) => value.clone(),
        Data::Error(error) => format!("#ERROR({error:?})"),
    }
}

fn read_number(cell: &Data) -> Option<f64> {
    match cell {
        Data::Float(value) => Some(*value),
        Data::Int(value) => Some(*value as f64),
        Data::Bool(value) => Some(if *value { 1.0 } else { 0.0 }),
        Data::String(value) => parse_gb(value),
        _ => None,
    }
}

fn build_ringkasan(
    range: &Range<Data>,
    storages: &[StoragePreview],
    games: &[GamePreview],
) -> RingkasanComparison {
    // Two sheets can normalize to the same key (for example a "Done" suffix).
    // Group and aggregate instead of overwriting.
    let mut actuals: Vec<(String, String, i64, f64)> = Vec::new();
    for storage in storages {
        let key = normalize_sheet_key(&storage.sheet_name);
        if key.is_empty() {
            continue;
        }
        if let Some(entry) = actuals.iter_mut().find(|entry| entry.0 == key) {
            entry.2 += storage.game_count;
            entry.3 += storage.total_gb;
        } else {
            actuals.push((
                key,
                storage.sheet_name.clone(),
                storage.game_count,
                storage.total_gb,
            ));
        }
    }

    let mut rows = Vec::new();
    let (start, end) = bounds(range);
    for row in (start.0 + 1)..=end.0 {
        let label = range
            .get_value((row, start.1))
            .map(cell_text)
            .unwrap_or_default()
            .trim()
            .to_string();
        if label.is_empty() {
            continue;
        }

        let key = normalize_sheet_key(&label);
        if key.starts_with("dikecualikan") {
            rows.push(RingkasanRow {
                label,
                storage_sheet: None,
                expected_count: range
                    .get_value((row, start.1 + 1))
                    .and_then(read_number)
                    .and_then(to_int),
                expected_gb: None, // Ringkasan shows a dash here, never a GB value
                actual_count: games
                    .iter()
                    .filter(|g| g.game.status == GameStatus::Dikecualikan)
                    .count() as i64,
                actual_gb: 0.0,
            });
            continue;
        }

        // Prefer the longest matching key: "HDD Eksternal 10" must not attach
        // the totals of "HDD Eksternal 1".
        let matched = actuals
            .iter()
            .filter(|entry| key.starts_with(&entry.0))
            .max_by_key(|entry| entry.0.len());

        rows.push(RingkasanRow {
            label,
            storage_sheet: matched.map(|entry| entry.1.clone()),
            expected_count: range
                .get_value((row, start.1 + 1))
                .and_then(read_number)
                .and_then(to_int),
            expected_gb: range.get_value((row, start.1 + 2)).and_then(read_number),
            actual_count: matched.map(|entry| entry.2).unwrap_or(0),
            actual_gb: matched.map(|entry| entry.3).unwrap_or(0.0),
        });
    }

    RingkasanComparison { rows }
}

fn normalize_sheet_key(value: &str) -> String {
    let stripped = PARENTHESES.replace_all(value, " ");
    WHITESPACE.replace_all(&stripped, " ").trim().to_lowercase()
}

fn to_int(value: f64) -> Option<i64> {
    if value.is_nan() || value.is_infinite() {
        return None;
    }
    if value >= i64::MAX as f64 {
        return Some(i64::MAX);
    }
    if value <= i64::MIN as f64 {
        return Some(i64::MIN);
    }
    Some(value.round() as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sheet_keys_ignore_parentheses_and_case() {
        assert_eq!(
            normalize_sheet_key("HDD Eksternal 1 (Rencana Download)"),
            "hdd eksternal 1"
        );
        assert_eq!(normalize_sheet_key("  Laptop   SSD "), "laptop ssd");
    }

    #[test]
    fn classifies_storage_sheets_like_the_original() {
        let hdd = classify_storage_sheet("HDD Eksternal 1").expect("hdd");
        assert_eq!(hdd.tipe, StorageType::HddEksternal);
        assert_eq!(hdd.status, GameStatus::BelumDownload);
        let ssd = classify_storage_sheet("Laptop SSD").expect("ssd");
        assert_eq!(ssd.tipe, StorageType::LaptopSsd);
        assert_eq!(ssd.status, GameStatus::SudahAda);
        assert!(classify_storage_sheet("Dikecualikan").is_none());
    }

    #[test]
    fn parses_storage_title_capacity_and_limit() {
        let storage = build_storage(
            &Range::new((0, 0), (1, 1)),
            "HDD Eksternal 1",
            &StorageClassification {
                tipe: StorageType::HddEksternal,
                status: GameStatus::BelumDownload,
                kapasitas_gb: Some(1000.0),
                batas_gb: Some(900.0),
            },
            0,
            &mut Vec::new(),
        );
        assert_eq!(storage.kapasitas_gb, Some(1000.0));
        assert_eq!(storage.batas_gb, Some(900.0));
    }
}
