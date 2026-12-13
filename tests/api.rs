use openrsxl_native::utils::cell::*;
use openrsxl_native::{load_workbook, CellValue, Workbook};
#[test]
fn coordinates() {
    assert_eq!(
        coordinate_to_tuple("$XFD$1048576").unwrap(),
        (MAX_ROW, MAX_COLUMN)
    );
    for n in 1..=MAX_COLUMN {
        assert_eq!(
            column_index_from_string(&get_column_letter(n).unwrap()).unwrap(),
            n
        );
    }
    for x in ["A0", "XFE1", "A1048577", "A-1", "1A", "A+1", "A1:Z2", "é1"] {
        assert!(coordinate_to_tuple(x).is_err());
    }
    assert_eq!(range_boundaries("B2:D4").unwrap(), (2, 2, 4, 4));
}
#[test]
fn worksheet_api() {
    let mut w = Workbook::new();
    let s = w.active_mut();
    s.set("C3", 42).unwrap();
    s.append([true, false]).unwrap();
    assert_eq!(s.max_row(), 4);
    assert_eq!(s.max_column(), 3);
    assert_eq!(s.calculate_dimension(), "A3:C4");
    s.insert_rows(3, 2).unwrap();
    assert_eq!(s.get("C5").unwrap().unwrap().value, CellValue::Integer(42));
    s.delete_rows(3, 2).unwrap();
    assert_eq!(s.get("C3").unwrap().unwrap().value, CellValue::Integer(42));
    assert_eq!(s.iter_rows(3, 4, 1, 3).unwrap().count(), 2);
    assert_eq!(s.iter_cols(3, 4, 1, 3).unwrap().count(), 3);
}
#[test]
fn workbook_api() {
    let mut w = Workbook::new();
    w.create_sheet("Data").unwrap();
    assert!(w.create_sheet("data").is_err());
    w.set_active(1).unwrap();
    w.copy_worksheet("Data", "Copy").unwrap();
    w.remove("Sheet").unwrap();
    assert_eq!(w.active().title(), "Data");
    w.rename_sheet("Copy", "Results").unwrap();
    assert_eq!(w.sheetnames(), vec!["Data", "Results"]);
}
#[test]
fn xlsx_round_trip() {
    let dir = std::env::temp_dir().join(format!(
        "openrsxl-native-{}-{:?}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&dir).unwrap();
    let p = dir.join("source.xlsx");
    let q = dir.join("copy.xlsx");
    let mut w = Workbook::new();
    let s = w.active_mut();
    s.set("C7", CellValue::String("=literal".into())).unwrap();
    s.set("D7", 42).unwrap();
    s.set("E7", true).unwrap();
    s.set("F8", "=D7*2").unwrap();
    w.create_sheet("Second")
        .unwrap()
        .set("A1", "Hello")
        .unwrap();
    w.save(&p).unwrap();
    assert!(w.save(&p).is_err());
    let mut loaded = load_workbook(&p).unwrap();
    assert_eq!(loaded.sheetnames(), vec!["Sheet", "Second"]);
    assert_eq!(
        loaded.active().get("C7").unwrap().unwrap().value,
        CellValue::String("=literal".into())
    );
    assert_eq!(
        loaded.active().get("F8").unwrap().unwrap().value,
        CellValue::Formula("=D7*2".into())
    );
    loaded.active_mut().set("C7", "updated").unwrap();
    assert!(loaded.save(&q).is_err());
    loaded.save_values_only(&q).unwrap();
    assert_eq!(
        load_workbook(&q)
            .unwrap()
            .active()
            .get("C7")
            .unwrap()
            .unwrap()
            .value,
        CellValue::String("updated".into())
    );
    std::fs::remove_dir_all(dir).unwrap();
}
