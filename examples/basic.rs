use openrsxl_native::{CellValue, Result, Workbook};
fn main() -> Result<()> {
    let mut wb = Workbook::new();
    let ws = wb.active_mut();
    ws.append(["Name", "Score"])?;
    ws.append([CellValue::from("Isaiah"), CellValue::from(95)])?;
    ws.set("C2", "=B2*2")?;
    wb.save("example.xlsx")?;
    Ok(())
}
