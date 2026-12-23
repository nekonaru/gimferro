use serde::{Deserialize, Serialize};

/// Storage type values persisted in the database.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StorageType {
    HddEksternal,
    LaptopHdd,
    LaptopSsd,
    Virtual,
}

impl StorageType {
    pub const ALL: [StorageType; 4] = [
        StorageType::HddEksternal,
        StorageType::LaptopHdd,
        StorageType::LaptopSsd,
        StorageType::Virtual,
    ];

    pub fn as_db(self) -> &'static str {
        match self {
            StorageType::HddEksternal => "HDD_EKSTERNAL",
            StorageType::LaptopHdd => "LAPTOP_HDD",
            StorageType::LaptopSsd => "LAPTOP_SSD",
            StorageType::Virtual => "VIRTUAL",
        }
    }

    pub fn from_db(value: &str) -> Option<Self> {
        match value {
            "HDD_EKSTERNAL" => Some(StorageType::HddEksternal),
            "LAPTOP_HDD" => Some(StorageType::LaptopHdd),
            "LAPTOP_SSD" => Some(StorageType::LaptopSsd),
            "VIRTUAL" => Some(StorageType::Virtual),
            _ => None,
        }
    }

    pub fn label_id(self) -> &'static str {
        match self {
            StorageType::HddEksternal => "HDD Eksternal",
            StorageType::LaptopHdd => "HDD Laptop",
            StorageType::LaptopSsd => "SSD Laptop",
            StorageType::Virtual => "Virtual",
        }
    }
}

/// Game status values persisted in the database.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameStatus {
    BelumDownload,
    SudahAda,
    Dikecualikan,
    Dieliminasi,
}

impl GameStatus {
    pub const ALL: [GameStatus; 4] = [
        GameStatus::BelumDownload,
        GameStatus::SudahAda,
        GameStatus::Dikecualikan,
        GameStatus::Dieliminasi,
    ];

    pub fn as_db(self) -> &'static str {
        match self {
            GameStatus::BelumDownload => "BELUM_DOWNLOAD",
            GameStatus::SudahAda => "SUDAH_ADA",
            GameStatus::Dikecualikan => "DIKECUALIKAN",
            GameStatus::Dieliminasi => "DIELIMINASI",
        }
    }

    pub fn from_db(value: &str) -> Option<Self> {
        match value {
            "BELUM_DOWNLOAD" => Some(GameStatus::BelumDownload),
            "SUDAH_ADA" => Some(GameStatus::SudahAda),
            "DIKECUALIKAN" => Some(GameStatus::Dikecualikan),
            "DIELIMINASI" => Some(GameStatus::Dieliminasi),
            _ => None,
        }
    }

    /// Text used in the Excel and CSV export, matching the original workbook.
    pub fn as_excel(self) -> &'static str {
        match self {
            GameStatus::BelumDownload => "Belum Download",
            GameStatus::SudahAda => "Sudah Ada",
            GameStatus::Dikecualikan => "Dikecualikan",
            GameStatus::Dieliminasi => "Dieliminasi",
        }
    }

    /// Lenient text parse for CSV import.
    pub fn from_text(value: &str) -> Self {
        match value.trim().to_lowercase().as_str() {
            "sudah ada" | "sudahada" | "downloaded" => GameStatus::SudahAda,
            "dikecualikan" | "excluded" => GameStatus::Dikecualikan,
            "dieliminasi" | "eliminated" => GameStatus::Dieliminasi,
            _ => GameStatus::BelumDownload,
        }
    }
}
