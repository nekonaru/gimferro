use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::enums::{GameStatus, StorageType};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Storage {
    pub id: i64,
    pub nama: String,
    pub tipe: StorageType,
    pub kapasitas_gb: Option<f64>,
    pub batas_gb: Option<f64>,
    pub urutan: i32,
    pub grup: Option<String>,
    pub folder_path: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Game {
    pub id: i64,
    pub nama: String,
    pub versi: Option<String>,
    pub ukuran_gb: f64,
    pub status: GameStatus,
    pub selesai_main: bool,
    pub storage_id: Option<i64>,
    pub asal_storage: Option<String>,
    pub alasan: Option<String>,
    pub catatan: Option<String>,
    pub urutan: i32,
    pub dibuat_pada: DateTime<Utc>,
    pub path_exe: Option<String>,
    pub dimainkan_pada: Option<DateTime<Utc>>,
    pub jumlah_main: i32,
    pub favorit: bool,
    pub rating: i32,
    pub prioritas: i32,
    pub folder_path: Option<String>,
    pub total_detik: i64,
    pub target_minutes: i32,
}

impl Game {
    /// A new game with defaults, ready to be inserted.
    pub fn new(nama: impl Into<String>, ukuran_gb: f64, status: GameStatus) -> Self {
        Self {
            id: 0,
            nama: nama.into(),
            versi: None,
            ukuran_gb,
            status,
            selesai_main: false,
            storage_id: None,
            asal_storage: None,
            alasan: None,
            catatan: None,
            urutan: 0,
            dibuat_pada: Utc::now(),
            path_exe: None,
            dimainkan_pada: None,
            jumlah_main: 0,
            favorit: false,
            rating: 0,
            prioritas: 0,
            folder_path: None,
            total_detik: 0,
            target_minutes: 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Tag {
    pub id: i64,
    pub nama: String,
    pub color: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RiwayatEntry {
    pub id: i64,
    pub game_id: i64,
    pub dari_storage_id: Option<i64>,
    pub ke_storage_id: Option<i64>,
    pub waktu: DateTime<Utc>,
}

/// Per-storage aggregate used by the dashboard and the storage page.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StorageSummary {
    pub storage: Storage,
    pub game_count: i64,
    pub total_gb: f64,
    pub remaining_gb: Option<f64>,
    pub progress: Option<f64>,
    pub over_limit: bool,
}
