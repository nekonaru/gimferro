//! Reads the real Koleksi Game.xlsx when GIMFERROR_SAMPLE_XLSX points at it.
//! The sample is personal data and is never committed, so the test is a no-op
//! when the variable is missing.

use gimferro_excel::preview;

#[test]
fn reads_the_real_sample_workbook() {
    let Ok(path) = std::env::var("GIMFERROR_SAMPLE_XLSX") else {
        return;
    };
    let preview = preview(std::path::Path::new(&path)).expect("preview the sample");

    assert!(preview.total_games() > 0, "the sample should contain games");
    assert!(
        preview.total_storages() > 0,
        "the sample should contain storages"
    );
    assert!(
        preview.ringkasan.is_some(),
        "the sample should contain a Ringkasan sheet"
    );

    for storage in &preview.storages {
        assert_eq!(
            storage.game_count,
            preview
                .games
                .iter()
                .filter(|g| g.sheet_name == storage.sheet_name)
                .count() as i64
        );
    }
}
