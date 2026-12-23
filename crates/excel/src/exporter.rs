use std::collections::HashMap;
use std::path::Path;

use gimferro_core::{Game, GameStatus, Storage, StorageType};
use rust_xlsxwriter::{Color, Format, FormatBorder, Formula, Workbook, Worksheet};

use crate::error::Result;

const HEADER_BG: u32 = 0x0F1226;
const ALTERNATE_ROW: u32 = 0xF2F5F4;

/// Writes the collection back to an .xlsx that mirrors the original layout:
/// one sheet per storage with a live summary formula, plus Ringkasan,
/// Dikecualikan and Game Dieliminasi. Total formulas always match the number
/// of data rows at export time.
///
/// Formula cells are written as formulas. Excel recalculates them on open;
/// the file itself does not carry cached results (rust_xlsxwriter does not
/// evaluate formulas).
pub fn export_workbook(path: &Path, storages: &[Storage], games: &[Game]) -> Result<()> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)?;
    }

    let mut games_by_storage: HashMap<i64, Vec<&Game>> = HashMap::new();
    for game in games.iter().filter(|g| g.storage_id.is_some()) {
        games_by_storage
            .entry(game.storage_id.expect("checked"))
            .or_default()
            .push(game);
    }
    for list in games_by_storage.values_mut() {
        sort_games(list);
    }

    let mut excluded: Vec<&Game> = games
        .iter()
        .filter(|g| g.status == GameStatus::Dikecualikan)
        .collect();
    sort_games(&mut excluded);
    let mut eliminated: Vec<&Game> = games
        .iter()
        .filter(|g| g.status == GameStatus::Dieliminasi)
        .collect();
    sort_games(&mut eliminated);

    let mut ordered_storages: Vec<&Storage> = storages.iter().collect();
    ordered_storages.sort_by(|a, b| {
        a.urutan
            .cmp(&b.urutan)
            .then_with(|| a.nama.to_lowercase().cmp(&b.nama.to_lowercase()))
    });

    let sheet_names = build_sheet_names(&ordered_storages);

    let mut workbook = Workbook::new();
    for storage in &ordered_storages {
        let games = games_by_storage
            .get(&storage.id)
            .cloned()
            .unwrap_or_default();
        let sheet_name = sheet_names
            .get(&storage.id)
            .cloned()
            .unwrap_or_else(|| sanitize_sheet_name(&storage.nama));
        {
            let sheet = workbook.add_worksheet();
            sheet.set_name(&sheet_name)?;
            write_storage_sheet(sheet, storage, &games)?;
        }
    }

    {
        let sheet = workbook.add_worksheet();
        sheet.set_name("Dikecualikan")?;
        write_excluded_sheet(sheet, &excluded)?;
    }
    {
        let sheet = workbook.add_worksheet();
        sheet.set_name("Game Dieliminasi")?;
        write_eliminated_sheet(sheet, &eliminated)?;
    }
    {
        let sheet = workbook.add_worksheet();
        sheet.set_name("Ringkasan")?;
        write_ringkasan_sheet(
            sheet,
            &ordered_storages,
            &games_by_storage,
            &excluded,
            &sheet_names,
        )?;
    }

    workbook.save(path)?;
    Ok(())
}

fn sort_games(games: &mut [&Game]) {
    games.sort_by(|a, b| {
        a.urutan
            .cmp(&b.urutan)
            .then_with(|| a.nama.to_lowercase().cmp(&b.nama.to_lowercase()))
    });
}

fn sanitize_sheet_name(name: &str) -> String {
    let mut cleaned: String = name
        .trim()
        .chars()
        .map(|ch| {
            if matches!(ch, ':' | '\\' | '/' | '?' | '*' | '[' | ']') {
                '-'
            } else {
                ch
            }
        })
        .collect();
    cleaned = cleaned.trim_matches([' ', '\'']).trim().to_string();
    if cleaned.is_empty() {
        cleaned = "Sheet".into();
    }
    cleaned.chars().take(31).collect()
}

fn build_sheet_names(storages: &[&Storage]) -> HashMap<i64, String> {
    let mut used: Vec<String> = Vec::new();
    let mut names = HashMap::new();
    for storage in storages {
        let base = sanitize_sheet_name(&storage.nama);
        let mut candidate = base.clone();
        let mut suffix = 2;
        while used.contains(&candidate) {
            let tail = format!(" {suffix}");
            suffix += 1;
            let keep = 31usize.saturating_sub(tail.len());
            candidate = format!("{}{}", base.chars().take(keep).collect::<String>(), tail);
        }
        used.push(candidate.clone());
        names.insert(storage.id, candidate);
    }
    names
}

fn sheet_ref(sheet_name: &str) -> String {
    format!("'{}'", sheet_name.replace('\'', "''"))
}

fn title_format() -> Format {
    Format::new().set_bold().set_font_size(14)
}

fn subtitle_format() -> Format {
    Format::new()
        .set_italic()
        .set_font_color(Color::RGB(0x80_80_80))
}

fn header_format() -> Format {
    Format::new()
        .set_bold()
        .set_font_color(Color::White)
        .set_background_color(Color::RGB(HEADER_BG))
        .set_border_bottom(FormatBorder::Thin)
}

fn size_format() -> Format {
    Format::new().set_num_format("0.0")
}

fn bold_size_format() -> Format {
    Format::new().set_bold().set_num_format("0.0")
}

fn alternate_format() -> Format {
    Format::new().set_background_color(Color::RGB(ALTERNATE_ROW))
}

fn write_storage_sheet(sheet: &mut Worksheet, storage: &Storage, games: &[&Game]) -> Result<()> {
    let is_hdd = storage.tipe == StorageType::HddEksternal;
    let total_row = games.len() as u32 + 4; // 1-based spreadsheet row
    let last_data = total_row - 1;

    sheet.write_string_with_format(0, 0, build_title(storage), &title_format())?;

    let total_gb: f64 = games.iter().map(|game| game.ukuran_gb).sum();
    let subtitle_text = if is_hdd {
        if let Some(batas) = storage.batas_gb {
            let verdict = if total_gb <= batas {
                "Dalam batas".to_string()
            } else {
                format!("Melebihi batas {} GB", trim_number(batas, 6))
            };
            format!(
                "  Total: {total_gb:.1} GB  |  {} game  |  {verdict}",
                games.len()
            )
        } else {
            format!("  Total: ~{total_gb:.1} GB  |  {} game", games.len())
        }
    } else {
        format!("  Total: ~{total_gb:.1} GB  |  {} game", games.len())
    };
    let subtitle = if is_hdd {
        if let Some(batas) = storage.batas_gb {
            format!(
                r#"="  Total: "&TEXT(C{total_row},"0.0")&" GB  |  "&COUNTA(B4:B{last_data})&" game  |  "&IF(C{total_row}<={batas},"Dalam batas","Melebihi batas {batas} GB")"#
            )
        } else {
            format!(
                r#"="  Total: ~"&TEXT(C{total_row},"0.0")&" GB  |  "&COUNTA(B4:B{last_data})&" game""#
            )
        }
    } else {
        format!(
            r#"="  Total: ~"&TEXT(C{total_row},"0.0")&" GB  |  "&COUNTA(B4:B{last_data})&" game""#
        )
    };
    sheet.write_formula_with_format(
        1,
        0,
        Formula::new(subtitle).set_result(subtitle_text),
        &subtitle_format(),
    )?;

    let fourth = if is_hdd { "Status" } else { "Keterangan" };
    write_header_row(sheet, 2, &["No", "Nama Game", "Ukuran (GB)", fourth])?;

    let size = size_format();
    let alternate = alternate_format();
    for (index, game) in games.iter().enumerate() {
        let row = 3 + index as u32;
        sheet.write_number(row, 0, index as f64 + 1.0)?;
        sheet.write_string(row, 1, &game.nama)?;
        sheet.write_number_with_format(row, 2, game.ukuran_gb, &size)?;
        sheet.write_string(row, 3, game.status.as_excel())?;
        if index % 2 == 1 {
            sheet.set_row_format(row, &alternate)?;
        }
    }

    let total_index = total_row - 1;
    sheet.write_string_with_format(total_index, 1, "TOTAL", &Format::new().set_bold())?;
    if games.is_empty() {
        sheet.write_number_with_format(total_index, 2, 0.0, &bold_size_format())?;
    } else {
        sheet.write_formula_with_format(
            total_index,
            2,
            Formula::new(format!("SUM(C4:C{last_data})")).set_result(format!("{total_gb}")),
            &bold_size_format(),
        )?;
    }

    sheet.set_column_width(0, 5)?;
    sheet.set_column_width(1, 62)?;
    sheet.set_column_width(2, 14)?;
    sheet.set_column_width(3, 16)?;
    sheet.set_freeze_panes(3, 0)?;
    Ok(())
}

fn write_header_row(sheet: &mut Worksheet, row: u32, headers: &[&str]) -> Result<()> {
    let format = header_format();
    for (column, header) in headers.iter().enumerate() {
        sheet.write_string_with_format(row, column as u16, *header, &format)?;
    }
    Ok(())
}

fn build_title(storage: &Storage) -> String {
    if storage.tipe == StorageType::HddEksternal {
        let kapasitas_tb = storage.kapasitas_gb.map(|cap| cap / 1000.0).unwrap_or(1.0);
        let batas = storage
            .batas_gb
            .map(|b| format!("  (Maks <= {}) GB", trim_number(b, 6)))
            .unwrap_or_default();
        format!(
            "{}: {} TB{}",
            storage.nama,
            trim_number(kapasitas_tb, 2),
            batas
        )
    } else {
        format!("Laptop: {}", storage.nama)
    }
}

/// Formats with at most `decimals` digits and no trailing zeros, like .NET "0.##".
fn trim_number(value: f64, decimals: usize) -> String {
    let text = format!("{value:.decimals$}");
    if text.contains('.') {
        text.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        text
    }
}

fn write_excluded_sheet(sheet: &mut Worksheet, excluded: &[&Game]) -> Result<()> {
    sheet.write_string_with_format(
        0,
        0,
        "Game Dikecualikan (Tidak Dihitung dalam HDD)",
        &title_format(),
    )?;
    write_header_row(sheet, 1, &["No", "Nama Game", "Alasan"])?;
    for (index, game) in excluded.iter().enumerate() {
        let row = 2 + index as u32;
        sheet.write_number(row, 0, index as f64 + 1.0)?;
        sheet.write_string(row, 1, &game.nama)?;
        sheet.write_string(row, 2, game.alasan.as_deref().unwrap_or(""))?;
    }
    sheet.set_column_width(0, 5)?;
    sheet.set_column_width(1, 72)?;
    sheet.set_column_width(2, 48)?;
    sheet.set_freeze_panes(2, 0)?;
    Ok(())
}

fn write_eliminated_sheet(sheet: &mut Worksheet, eliminated: &[&Game]) -> Result<()> {
    sheet.write_string_with_format(
        0,
        0,
        "Game Dieliminasi (Dikeluarkan dari Rencana Download)",
        &title_format(),
    )?;
    write_header_row(
        sheet,
        1,
        &["No", "Nama Game", "Ukuran (GB)", "Asal HDD", "Alasan"],
    )?;
    let size = size_format();
    for (index, game) in eliminated.iter().enumerate() {
        let row = 2 + index as u32;
        sheet.write_number(row, 0, index as f64 + 1.0)?;
        sheet.write_string(row, 1, &game.nama)?;
        sheet.write_number_with_format(row, 2, game.ukuran_gb, &size)?;
        sheet.write_string(row, 3, game.asal_storage.as_deref().unwrap_or(""))?;
        sheet.write_string(row, 4, game.alasan.as_deref().unwrap_or(""))?;
    }
    sheet.set_column_width(0, 5)?;
    sheet.set_column_width(1, 62)?;
    sheet.set_column_width(2, 14)?;
    sheet.set_column_width(3, 40)?;
    sheet.set_column_width(4, 40)?;
    sheet.set_freeze_panes(2, 0)?;
    Ok(())
}

fn write_ringkasan_sheet(
    sheet: &mut Worksheet,
    storages: &[&Storage],
    games_by_storage: &HashMap<i64, Vec<&Game>>,
    excluded: &[&Game],
    sheet_names: &HashMap<i64, String>,
) -> Result<()> {
    write_header_row(
        sheet,
        0,
        &["HDD / Kategori", "Jumlah Game", "Total Ukuran (GB)"],
    )?;

    let count_format = Format::new().set_num_format("0");
    let size = size_format();
    let mut row: u32 = 1;
    for storage in storages {
        let storage_games = games_by_storage.get(&storage.id);
        let count = storage_games.map(|list| list.len()).unwrap_or(0) as u32;
        let total_gb: f64 = storage_games
            .map(|list| list.iter().map(|game| game.ukuran_gb).sum())
            .unwrap_or(0.0);
        let data_end = count + 3;
        let total_row = count + 4;
        let reference = sheet_ref(
            sheet_names
                .get(&storage.id)
                .map(String::as_str)
                .unwrap_or("Sheet"),
        );

        let suffix = match storage.tipe {
            StorageType::HddEksternal => "(Rencana Download)",
            StorageType::LaptopHdd => "(Sudah Di-download)",
            StorageType::LaptopSsd => "(Sudah Ada)",
            StorageType::Virtual => "",
        };
        sheet.write_string(row, 0, format!("{} {}", storage.nama, suffix))?;
        sheet.write_formula_with_format(
            row,
            1,
            Formula::new(format!("COUNTA({reference}!B4:B{data_end})"))
                .set_result(count.to_string()),
            &count_format,
        )?;
        sheet.write_formula_with_format(
            row,
            2,
            Formula::new(format!("{reference}!C{total_row}")).set_result(format!("{total_gb}")),
            &size,
        )?;
        row += 1;
    }

    sheet.write_string(row, 0, "Dikecualikan (Online/Mobile/Free)")?;
    sheet.write_number_with_format(row, 1, excluded.len() as f64, &count_format)?;
    sheet.write_string(row, 2, "-")?;

    sheet.set_column_width(0, 52)?;
    sheet.set_column_width(1, 16)?;
    sheet.set_column_width(2, 20)?;
    sheet.set_freeze_panes(1, 0)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sheet_names_are_sanitized_and_unique() {
        assert_eq!(sanitize_sheet_name("HDD: 1/[x]"), "HDD- 1--x-");
        assert_eq!(sanitize_sheet_name("   "), "Sheet");
        let long = "x".repeat(40);
        assert_eq!(sanitize_sheet_name(&long).len(), 31);

        let a = Storage {
            id: 1,
            nama: "Same".into(),
            tipe: StorageType::HddEksternal,
            kapasitas_gb: None,
            batas_gb: None,
            urutan: 0,
            grup: None,
            folder_path: None,
        };
        let mut b = a.clone();
        b.id = 2;
        let names = build_sheet_names(&[&a, &b]);
        assert_eq!(names[&1], "Same");
        assert_eq!(names[&2], "Same 2");
    }

    #[test]
    fn numbers_drop_trailing_zeros() {
        assert_eq!(trim_number(1.0, 2), "1");
        assert_eq!(trim_number(0.93, 2), "0.93");
        assert_eq!(trim_number(900.0, 6), "900");
    }
}
