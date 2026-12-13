//! Native XLSX writer types exposed through openpyxl-inspired modules.
pub mod table {
    pub use rust_xlsxwriter::{PivotTable, PivotTableFunction, PivotTableValueField};
}
pub use table::*;
