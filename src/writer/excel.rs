use crate::{CellValue, Error, Result, Workbook};
use rust_xlsxwriter::{Format, Workbook as NativeWorkbook, Worksheet as NativeSheet};
use std::path::Path;

pub fn save_workbook(book: &Workbook, path: impl AsRef<Path>) -> Result<()> {
    if book.imported {
        return Err(Error::Unsupported("Imported workbook: use preservation::patch_cells for existing scalar edits or save_values_only for explicit lossy export".into()));
    }
    save(book, path.as_ref(), true)
}
pub fn save_values_only(book: &Workbook, path: impl AsRef<Path>) -> Result<()> {
    save(book, path.as_ref(), false)
}

pub(crate) fn write_value(
    dest: &mut NativeSheet,
    r: u32,
    c: u16,
    v: &CellValue,
    format: Option<&Format>,
) -> Result<()> {
    let default = Format::new();
    let f = format.unwrap_or(&default);
    match v {
        CellValue::Empty => {
            if format.is_some() {
                dest.write_blank(r, c, f)?;
            }
        }
        CellValue::String(s) => {
            dest.write_string_with_format(r, c, s.as_str(), f)?;
        }
        CellValue::Integer(n) => {
            if n.unsigned_abs() > 9_007_199_254_740_991 {
                return Err(Error::InvalidValue(
                    "integer outside exact f64 range".into(),
                ));
            }
            dest.write_number_with_format(r, c, *n as f64, f)?;
        }
        CellValue::Number(n) => {
            if !n.is_finite() {
                return Err(Error::InvalidValue("non-finite number".into()));
            }
            dest.write_number_with_format(r, c, *n, f)?;
        }
        CellValue::Bool(b) => {
            dest.write_boolean_with_format(r, c, *b, f)?;
        }
        CellValue::Formula(s) => {
            dest.write_formula_with_format(r, c, s.as_str(), f)?;
        }
        CellValue::Unsupported(s) => return Err(Error::Unsupported(s.clone())),
    }
    Ok(())
}
fn save(book: &Workbook, path: &Path, features: bool) -> Result<()> {
    let mut output = NativeWorkbook::new();
    for source in book.worksheets() {
        let dest = output.add_worksheet();
        dest.set_name(source.title())?;
        if source.title() == book.active().title() {
            dest.set_active(true);
        }
        if features {
            for b in &source.features.merges {
                let (r, c, r2, c2) = b.native();
                let f = source
                    .used_cells()
                    .find(|cell| cell.row() == b.r1 && cell.column() == b.c1)
                    .and_then(|cell| cell.style.as_ref())
                    .cloned()
                    .unwrap_or_default();
                dest.merge_range(r, c, r2, c2, "", &f)?;
            }
        }
        for cell in source.used_cells() {
            write_value(
                dest,
                cell.row() - 1,
                (cell.column() - 1) as u16,
                &cell.value,
                if features { cell.style.as_ref() } else { None },
            )?;
        }
        if features {
            for op in &source.features.operations {
                op(dest)?;
            }
        }
    }
    save_native(&mut output, path)
}
/// Serialize into a temporary file then persist without replacing the destination.
pub(crate) fn save_native(book: &mut NativeWorkbook, path: &Path) -> Result<()> {
    if !path
        .extension()
        .and_then(|s| s.to_str())
        .is_some_and(|s| s.eq_ignore_ascii_case("xlsx"))
    {
        return Err(Error::Unsupported("only .xlsx output is supported".into()));
    }
    let dir = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut temp = tempfile::NamedTempFile::new_in(dir)?;
    book.save_to_writer(temp.as_file_mut())?;
    temp.as_file().sync_all()?;
    temp.persist_noclobber(path)
        .map_err(|e| Error::Io(e.error))?;
    Ok(())
}
