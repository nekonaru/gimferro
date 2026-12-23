//! Excel and CSV import and export for GimFerro.
//!
//! The Excel reader follows the Koleksi_Game.xlsx layout by content patterns,
//! never fixed cell positions. The writer reproduces the same sheet layout.

pub mod csv_io;
pub mod error;
pub mod exporter;
pub mod importer;
pub mod models;

pub use csv_io::{CsvGameRow, CsvImportPreview, export_csv, preview_csv};
pub use error::{ExcelError, Result};
pub use exporter::export_workbook;
pub use importer::preview;
pub use models::{
    GamePreview, ImportMode, ImportPreview, ImportResult, RingkasanComparison, RingkasanRow,
    StoragePreview,
};
