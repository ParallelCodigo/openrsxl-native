use openrsxl_native::chart::{Chart, ChartType};
use openrsxl_native::formatting::{ConditionalFormatCell, ConditionalFormatCellRule};
use openrsxl_native::pivot::{PivotTable, PivotTableValueField};
use openrsxl_native::preservation::{patch_cells, CellEdit};
use openrsxl_native::streaming::{read_only, WriteOnlyWorkbook};
use openrsxl_native::styles::{Format, FormatAlign, FormatBorder};
use openrsxl_native::worksheet::data_validation::{DataValidation, DataValidationRule};
use openrsxl_native::{load_workbook, CellValue, Result, Workbook};
use std::{fs::File, io::Read, path::Path};
fn part(p: &Path, name: &str) -> String {
    let mut z = zip::ZipArchive::new(File::open(p).unwrap()).unwrap();
    let mut s = String::new();
    z.by_name(name).unwrap().read_to_string(&mut s).unwrap();
    s
}
#[test]
fn rich_workbook() -> Result<()> {
    let d = tempfile::tempdir()?;
    let p = d.path().join("rich.xlsx");
    let mut w = Workbook::new();
    w.rename_sheet("Sheet", "Data")?;
    let s = w.active_mut();
    s.append(["Region", "Amount"])?;
    s.append([CellValue::from("East"), CellValue::from(10)])?;
    s.append([CellValue::from("West"), CellValue::from(20)])?;
    s.set_style(
        "A1",
        Format::new()
            .set_bold()
            .set_font_color("#FFFFFF")
            .set_background_color("#225588")
            .set_align(FormatAlign::Center)
            .set_border(FormatBorder::Thin),
    )?;
    s.set("D1", "Title")?;
    s.merge_cells("D1:F1")?;
    assert!(s.set("E1", 1).is_err());
    assert!(s.merge_cells("E1:G1").is_err());
    assert!(s.insert_rows(1, 1).is_err());
    s.add_data_validation(
        "B2:B3",
        DataValidation::new().allow_whole_number(DataValidationRule::Between(1, 100)),
    )?;
    s.add_conditional_format(
        "B2:B3",
        ConditionalFormatCell::new()
            .set_rule(ConditionalFormatCellRule::GreaterThan(15))
            .set_format(Format::new().set_bold()),
    )?;
    let mut chart = Chart::new(ChartType::Column);
    chart
        .add_series()
        .set_categories("Data!$A$2:$A$3")
        .set_values("Data!$B$2:$B$3");
    s.add_chart(chart, "H1")?;
    let pivot = PivotTable::new()
        .set_data_source("Data!A1:B3")
        .add_row_field("Region")
        .add_value_field(&PivotTableValueField::new("Amount"));
    w.create_sheet("Summary")?.add_pivot(pivot, "A3")?;
    w.save(&p)?;
    let sheet = part(&p, "xl/worksheets/sheet1.xml");
    assert!(sheet.contains("mergeCell"));
    assert!(sheet.contains("dataValidation"));
    assert!(sheet.contains("conditionalFormatting"));
    assert!(sheet.contains("drawing"));
    assert!(part(&p, "xl/styles.xml").contains("225588"));
    let z = zip::ZipArchive::new(File::open(&p)?).unwrap();
    assert!(z
        .file_names()
        .any(|n| n.starts_with("xl/pivotTables/pivotTable")));
    assert!(z.file_names().any(|n| n.starts_with("xl/charts/chart")));
    Ok(())
}
#[test]
fn preservation() -> Result<()> {
    let d = tempfile::tempdir()?;
    let p = d.path().join("in.xlsx");
    let q = d.path().join("out.xlsx");
    let mut w = Workbook::new();
    let s = w.active_mut();
    s.set("A1", 2)?;
    s.set_style("A1", Format::new().set_bold())?;
    s.set("B1", "=A1+2")?;
    s.set("C1", "Other")?;
    s.merge_cells("C1:D1")?;
    w.save(&p)?;
    patch_cells(&p, &q, &[CellEdit::new("Sheet", "A1", 7)])?;
    assert_eq!(part(&p, "xl/styles.xml"), part(&q, "xl/styles.xml"));
    assert_eq!(part(&p, "xl/workbook.xml"), part(&q, "xl/workbook.xml"));
    assert!(part(&q, "xl/worksheets/sheet1.xml").contains("mergeCell"));
    assert!(part(&q, "xl/worksheets/sheet1.xml").contains("A1+2"));
    assert!(matches!(
        load_workbook(&q)?.active().get("A1")?.unwrap().value,
        CellValue::Integer(7) | CellValue::Number(7.0)
    ));
    assert!(patch_cells(
        &p,
        d.path().join("bad.xlsx"),
        &[CellEdit::new("Sheet", "B1", 1)]
    )
    .is_err());
    assert!(patch_cells(
        &p,
        d.path().join("absent.xlsx"),
        &[CellEdit::new("Sheet", "Z1", 1)]
    )
    .is_err());
    assert!(patch_cells(&p, &p, &[CellEdit::new("Sheet", "A1", 1)]).is_err());
    Ok(())
}
#[test]
fn streaming() -> Result<()> {
    let d = tempfile::tempdir()?;
    let p = d.path().join("stream.xlsx");
    let mut w = WriteOnlyWorkbook::new("Rows")?;
    for i in 0..100 {
        w.append([i, i + 1])?;
    }
    w.save(&p)?;
    let mut cells = 0;
    read_only(&p, "Rows", |_, _, _| {
        cells += 1;
        Ok(())
    })?;
    assert_eq!(cells, 200);
    Ok(())
}
