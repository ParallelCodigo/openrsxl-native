//! Native XLSX writer types exposed through openpyxl-inspired modules.
pub mod rule {
    pub use rust_xlsxwriter::{
        ConditionalFormat, ConditionalFormat2ColorScale, ConditionalFormat3ColorScale,
        ConditionalFormatCell, ConditionalFormatCellRule, ConditionalFormatFormula,
    };
}
pub use rule::*;
