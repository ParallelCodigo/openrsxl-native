//! Experimental native Rust workbook API inspired by openpyxl.
#![forbid(unsafe_code)]
pub mod cell;
pub mod chart;
pub mod drawing;
pub mod formatting;
pub mod pivot;
pub mod preservation;
pub mod reader;
pub mod streaming;
pub mod styles;
pub mod utils;
pub mod workbook;
pub mod worksheet;
pub mod writer;
pub use cell::{Cell, CellValue};
pub use reader::excel::{load_workbook, load_workbook_with_options, LoadOptions};
pub use workbook::Workbook;
pub use worksheet::Worksheet;

#[derive(Debug)]
pub enum Error {
    InvalidCoordinate(String),
    InvalidTitle(String),
    DuplicateTitle(String),
    SheetNotFound(String),
    InvalidRange,
    LastSheet,
    InvalidValue(String),
    Unsupported(String),
    Read(calamine::XlsxError),
    Write(rust_xlsxwriter::XlsxError),
    Io(std::io::Error),
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidCoordinate(s) => write!(f, "Invalid coordinate: {s}"),
            Self::InvalidTitle(s) => write!(f, "Invalid sheet title: {s}"),
            Self::DuplicateTitle(s) => write!(f, "Duplicate sheet title: {s}"),
            Self::SheetNotFound(s) => write!(f, "Sheet not found: {s}"),
            Self::InvalidRange => write!(f, "Invalid cell range"),
            Self::LastSheet => write!(f, "A workbook must contain at least one sheet"),
            Self::InvalidValue(s) => write!(f, "Invalid cell value: {s}"),
            Self::Unsupported(s) => write!(f, "Unsupported: {s}"),
            Self::Read(e) => write!(f, "XLSX read error: {e}"),
            Self::Write(e) => write!(f, "XLSX write error: {e}"),
            Self::Io(e) => write!(f, "I/O error: {e}"),
        }
    }
}
impl std::error::Error for Error {}
impl From<calamine::XlsxError> for Error {
    fn from(e: calamine::XlsxError) -> Self {
        Self::Read(e)
    }
}
impl From<rust_xlsxwriter::XlsxError> for Error {
    fn from(e: rust_xlsxwriter::XlsxError) -> Self {
        Self::Write(e)
    }
}
impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}
pub type Result<T> = std::result::Result<T, Error>;
