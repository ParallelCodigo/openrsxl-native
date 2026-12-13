//! Native XLSX writer types exposed through openpyxl-inspired modules.
pub mod image {
    pub use rust_xlsxwriter::Image;
}
pub use image::Image;
