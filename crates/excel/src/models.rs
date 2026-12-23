use gimferro_core::{Game, Storage};
use serde::{Deserialize, Serialize};

/// Import strategy: replace everything, or merge and skip duplicates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImportMode {
    GantiSemua,
    Gabung,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ImportPreview {
    pub storages: Vec<StoragePreview>,
    pub games: Vec<GamePreview>,
    pub skipped_sheets: Vec<String>,
    pub warnings: Vec<String>,
    pub ringkasan: Option<RingkasanComparison>,
}

impl ImportPreview {
    pub fn total_games(&self) -> usize {
        self.games.len()
    }

    pub fn total_storages(&self) -> usize {
        self.storages.len()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoragePreview {
    pub sheet_name: String,
    pub storage: Storage,
    pub game_count: i64,
    pub total_gb: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GamePreview {
    pub sheet_name: String,
    pub game: Game,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RingkasanRow {
    pub label: String,
    pub storage_sheet: Option<String>,
    pub expected_count: Option<i64>,
    pub expected_gb: Option<f64>,
    pub actual_count: i64,
    pub actual_gb: f64,
}

impl RingkasanRow {
    pub fn delta_gb(&self) -> f64 {
        self.actual_gb - self.expected_gb.unwrap_or(0.0)
    }

    pub fn delta_count(&self) -> i64 {
        self.actual_count - self.expected_count.unwrap_or(0)
    }

    pub fn matches(&self) -> bool {
        self.expected_count.is_some()
            && self.delta_count() == 0
            && self
                .expected_gb
                .map(|_| self.delta_gb().abs() < 0.05)
                .unwrap_or(true)
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RingkasanComparison {
    pub rows: Vec<RingkasanRow>,
}

impl RingkasanComparison {
    /// True when every row with an expected count matches.
    pub fn all_match(&self) -> bool {
        let verifiable: Vec<&RingkasanRow> = self
            .rows
            .iter()
            .filter(|row| row.expected_count.is_some())
            .collect();
        !verifiable.is_empty() && verifiable.iter().all(|row| row.matches())
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ImportResult {
    pub storages_added: i64,
    pub games_added: i64,
    pub games_skipped_as_duplicate: i64,
    pub ringkasan: Option<RingkasanComparison>,
    pub backup_path: Option<String>,
}
