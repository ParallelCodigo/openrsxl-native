use crate::{CellValue, Error, Result, Workbook};
use calamine::{open_workbook, Data, Reader, Xlsx};
use std::path::Path;
#[derive(Clone, Copy, Debug, Default)]
pub struct LoadOptions {
    pub data_only: bool,
}
pub fn load_workbook(path: impl AsRef<Path>) -> Result<Workbook> {
    load_workbook_with_options(path, LoadOptions::default())
}
pub fn load_workbook_with_options(
    path: impl AsRef<Path>,
    options: LoadOptions,
) -> Result<Workbook> {
    if !path
        .as_ref()
        .extension()
        .and_then(|s| s.to_str())
        .is_some_and(|s| s.eq_ignore_ascii_case("xlsx"))
    {
        return Err(Error::Unsupported("only .xlsx input is supported".into()));
    }
    let mut source: Xlsx<_> = open_workbook(path)?;
    let names = source.sheet_names().to_vec();
    let mut workbook = Workbook::imported();
    for name in names {
        let sheet = workbook.create_sheet(&name)?;
        let range = source.worksheet_range(&name)?;
        if let Some((r0, c0)) = range.start() {
            for (r, c, value) in range.used_cells() {
                let v = match value {
                    Data::Empty => continue,
                    Data::String(s) => CellValue::String(s.clone()),
                    Data::Int(n) => CellValue::Integer(*n),
                    Data::Float(n) => CellValue::Number(*n),
                    Data::Bool(b) => CellValue::Bool(*b),
                    other => CellValue::Unsupported(other.to_string()),
                };
                sheet.cell(r0 + r as u32 + 1, c0 + c as u32 + 1)?.value = v;
            }
        }
        if !options.data_only {
            let formulas = source.worksheet_formula(&name)?;
            if let Some((r0, c0)) = formulas.start() {
                for (r, c, formula) in formulas.used_cells() {
                    if formula.is_empty() {
                        continue;
                    }
                    let f = if formula.starts_with('=') {
                        formula.clone()
                    } else {
                        format!("={formula}")
                    };
                    sheet.cell(r0 + r as u32 + 1, c0 + c as u32 + 1)?.value = CellValue::Formula(f);
                }
            }
        }
    }
    if workbook.worksheets().is_empty() {
        return Err(Error::LastSheet);
    }
    Ok(workbook)
}
