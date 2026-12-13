use crate::utils::cell::{get_column_letter, validate};
use crate::Result;
#[derive(Clone, Debug, Default, PartialEq)]
pub enum CellValue {
    #[default]
    Empty,
    String(String),
    Integer(i64),
    Number(f64),
    Bool(bool),
    Formula(String),
    /// Readable, but export is rejected rather than silently converting Excel errors/dates.
    Unsupported(String),
}
impl From<&str> for CellValue {
    fn from(s: &str) -> Self {
        Self::from(s.to_owned())
    }
}
impl From<String> for CellValue {
    fn from(s: String) -> Self {
        if s.starts_with('=') && s.len() > 1 {
            Self::Formula(s)
        } else {
            Self::String(s)
        }
    }
}
impl From<i32> for CellValue {
    fn from(n: i32) -> Self {
        Self::Integer(n.into())
    }
}
impl From<i64> for CellValue {
    fn from(n: i64) -> Self {
        Self::Integer(n)
    }
}
impl From<u32> for CellValue {
    fn from(n: u32) -> Self {
        Self::Integer(n.into())
    }
}
impl From<f64> for CellValue {
    fn from(n: f64) -> Self {
        Self::Number(n)
    }
}
impl From<bool> for CellValue {
    fn from(b: bool) -> Self {
        Self::Bool(b)
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Cell {
    row: u32,
    column: u32,
    pub value: CellValue,
    pub style: Option<crate::styles::Format>,
}
impl Cell {
    pub fn new(row: u32, column: u32) -> Result<Self> {
        validate(row, column)?;
        Ok(Self {
            row,
            column,
            value: CellValue::Empty,
            style: None,
        })
    }
    pub fn row(&self) -> u32 {
        self.row
    }
    pub fn column(&self) -> u32 {
        self.column
    }
    pub fn coordinate(&self) -> String {
        format!(
            "{}{}",
            get_column_letter(self.column).expect("validated column"),
            self.row
        )
    }
    pub fn set_value(&mut self, value: impl Into<CellValue>) {
        self.value = value.into();
    }
    pub fn set_style(&mut self, style: crate::styles::Format) {
        self.style = Some(style);
    }
    pub fn data_type(&self) -> &'static str {
        match &self.value {
            CellValue::Empty | CellValue::Integer(_) | CellValue::Number(_) => "n",
            CellValue::String(_) => "s",
            CellValue::Bool(_) => "b",
            CellValue::Formula(_) => "f",
            CellValue::Unsupported(_) => "?",
        }
    }
}
