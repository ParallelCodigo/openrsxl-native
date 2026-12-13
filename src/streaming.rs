//! One-pass values-only reading and disk-backed sequential writing.
use crate::utils::cell::{validate, MAX_COLUMN};
use crate::{CellValue, Error, Result};
use calamine::{open_workbook, Xlsx};
use std::path::Path;

/// Visit nonempty cells without building a dense worksheet range. Shared strings may still be buffered.
pub fn read_only(
    path: impl AsRef<Path>,
    sheet: &str,
    mut visit: impl FnMut(u32, u32, CellValue) -> Result<()>,
) -> Result<()> {
    let mut book: Xlsx<_> = open_workbook(path)?;
    let mut reader = book.worksheet_cells_reader(sheet)?;
    while let Some(cell) = reader.next_cell()? {
        let (r, c) = cell.get_position();
        let value = cell.get_value().clone();
        use calamine::DataRef;
        let value = match value {
            DataRef::Empty => continue,
            DataRef::String(s) => CellValue::String(s),
            DataRef::SharedString(s) => CellValue::String(s.to_owned()),
            DataRef::Int(n) => CellValue::Integer(n),
            DataRef::Float(n) => CellValue::Number(n),
            DataRef::Bool(b) => CellValue::Bool(b),
            other => CellValue::Unsupported(format!("{other:?}")),
        };
        visit(r + 1, c + 1, value)?;
    }
    Ok(())
}
/// A one-sheet append-only workbook. Rows flush to a temporary file as the next row begins.
pub struct WriteOnlyWorkbook {
    native: rust_xlsxwriter::Workbook,
    next_row: u32,
    failed: bool,
}
impl WriteOnlyWorkbook {
    pub fn new(title: &str) -> Result<Self> {
        let mut native = rust_xlsxwriter::Workbook::new();
        native
            .add_worksheet_with_constant_memory()?
            .set_name(title)?;
        Ok(Self {
            native,
            next_row: 1,
            failed: false,
        })
    }
    pub fn append<I, V>(&mut self, values: I) -> Result<()>
    where
        I: IntoIterator<Item = V>,
        V: Into<CellValue>,
    {
        if self.failed {
            return Err(Error::Unsupported("stream previously failed".into()));
        }
        validate(self.next_row, 1)?;
        let row: Vec<CellValue> = values
            .into_iter()
            .take(MAX_COLUMN as usize + 1)
            .map(Into::into)
            .collect();
        if row.len() > MAX_COLUMN as usize {
            return Err(Error::InvalidRange);
        }
        let dest = self.native.worksheet_from_index(0)?;
        for (c, v) in row.iter().enumerate() {
            if let Err(e) =
                crate::writer::excel::write_value(dest, self.next_row - 1, c as u16, v, None)
            {
                self.failed = true;
                return Err(e);
            }
        }
        self.next_row += 1;
        Ok(())
    }
    pub fn save(mut self, path: impl AsRef<Path>) -> Result<()> {
        if self.failed {
            return Err(Error::Unsupported("cannot save a failed stream".into()));
        }
        crate::writer::excel::save_native(&mut self.native, path.as_ref())
    }
}
