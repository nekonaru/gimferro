use thiserror::Error;

#[derive(Debug, Error)]
pub enum ExcelError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    #[error("spreadsheet error: {0}")]
    Spreadsheet(String),

    #[error("invalid data: {0}")]
    Invalid(String),

    #[error("csv error: {0}")]
    Csv(#[from] csv::Error),

    #[error("xlsx write error: {0}")]
    XlsxWrite(#[from] rust_xlsxwriter::XlsxError),
}

impl From<calamine::Error> for ExcelError {
    fn from(value: calamine::Error) -> Self {
        ExcelError::Spreadsheet(value.to_string())
    }
}

pub type Result<T> = std::result::Result<T, ExcelError>;
