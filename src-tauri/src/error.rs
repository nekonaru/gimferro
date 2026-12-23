use serde::Serialize;
use serde::ser::Serializer;

/// A command error that reaches the frontend as a plain message.
#[derive(Debug)]
pub struct AppError(pub String);

impl AppError {
    pub fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for AppError {}

impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.0.serialize(serializer)
    }
}

impl From<gimferro_data::DataError> for AppError {
    fn from(value: gimferro_data::DataError) -> Self {
        AppError(value.to_string())
    }
}

impl From<gimferro_excel::ExcelError> for AppError {
    fn from(value: gimferro_excel::ExcelError) -> Self {
        AppError(value.to_string())
    }
}

impl From<rusqlite::Error> for AppError {
    fn from(value: rusqlite::Error) -> Self {
        AppError(value.to_string())
    }
}

impl From<std::io::Error> for AppError {
    fn from(value: std::io::Error) -> Self {
        AppError(value.to_string())
    }
}

impl From<serde_json::Error> for AppError {
    fn from(value: serde_json::Error) -> Self {
        AppError(value.to_string())
    }
}

impl From<tauri::Error> for AppError {
    fn from(value: tauri::Error) -> Self {
        AppError(value.to_string())
    }
}

pub fn err(message: impl Into<String>) -> AppError {
    AppError::new(message)
}

pub type AppResult<T> = std::result::Result<T, AppError>;
