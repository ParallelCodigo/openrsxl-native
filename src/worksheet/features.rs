use crate::utils::cell::{coordinate_to_tuple, range_boundaries};
use crate::{Error, Result, Worksheet};
use rust_xlsxwriter::{
    Chart, ConditionalFormat, DataValidation, Image, PivotTable, Worksheet as NativeSheet,
};
use std::{fmt, sync::Arc};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Bounds {
    pub r1: u32,
    pub c1: u32,
    pub r2: u32,
    pub c2: u32,
}
impl Bounds {
    pub fn parse(range: &str) -> Result<Self> {
        let (c1, r1, c2, r2) = range_boundaries(range)?;
        Ok(Self { r1, c1, r2, c2 })
    }
    pub fn single(self) -> bool {
        self.r1 == self.r2 && self.c1 == self.c2
    }
    pub fn covered(self, r: u32, c: u32) -> bool {
        r >= self.r1 && r <= self.r2 && c >= self.c1 && c <= self.c2 && (r, c) != (self.r1, self.c1)
    }
    pub fn overlaps(self, b: Self) -> bool {
        self.r1 <= b.r2 && b.r1 <= self.r2 && self.c1 <= b.c2 && b.c1 <= self.c2
    }
    pub fn native(self) -> (u32, u16, u32, u16) {
        (
            self.r1 - 1,
            (self.c1 - 1) as u16,
            self.r2 - 1,
            (self.c2 - 1) as u16,
        )
    }
}
type Apply = Arc<dyn Fn(&mut NativeSheet) -> Result<()> + Send + Sync>;
#[derive(Clone, Default)]
pub(crate) struct Features {
    pub merges: Vec<Bounds>,
    pub operations: Vec<Apply>,
}
impl fmt::Debug for Features {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Features")
            .field("merges", &self.merges)
            .field("operations", &self.operations.len())
            .finish()
    }
}
impl Features {
    pub fn is_empty(&self) -> bool {
        self.merges.is_empty() && self.operations.is_empty()
    }
    pub fn is_covered(&self, r: u32, c: u32) -> bool {
        self.merges.iter().any(|b| b.covered(r, c))
    }
}
impl Worksheet {
    /// Apply a native conditional formatting rule to a one-based A1 range.
    pub fn add_conditional_format<T: ConditionalFormat + Send + Sync + 'static>(
        &mut self,
        range: &str,
        rule: T,
    ) -> Result<()> {
        let (r, c, r2, c2) = Bounds::parse(range)?.native();
        self.features.operations.push(Arc::new(move |s| {
            s.add_conditional_format(r, c, r2, c2, &rule)?;
            Ok(())
        }));
        Ok(())
    }
    pub fn add_data_validation(&mut self, range: &str, rule: DataValidation) -> Result<()> {
        let (r, c, r2, c2) = Bounds::parse(range)?.native();
        self.features.operations.push(Arc::new(move |s| {
            s.add_data_validation(r, c, r2, c2, &rule)?;
            Ok(())
        }));
        Ok(())
    }
    pub fn add_chart(&mut self, chart: Chart, anchor: &str) -> Result<()> {
        let (r, c) = coordinate_to_tuple(anchor)?;
        self.features.operations.push(Arc::new(move |s| {
            s.insert_chart(r - 1, (c - 1) as u16, &chart)?;
            Ok(())
        }));
        Ok(())
    }
    pub fn add_image(&mut self, image: Image, anchor: &str) -> Result<()> {
        let (r, c) = coordinate_to_tuple(anchor)?;
        self.features.operations.push(Arc::new(move |s| {
            s.insert_image(r - 1, (c - 1) as u16, &image)?;
            Ok(())
        }));
        Ok(())
    }
    pub fn add_pivot(&mut self, pivot: PivotTable, anchor: &str) -> Result<()> {
        let (r, c) = coordinate_to_tuple(anchor)?;
        self.features.operations.push(Arc::new(move |s| {
            s.add_pivot_table(r - 1, (c - 1) as u16, &pivot)?;
            Ok(())
        }));
        Ok(())
    }
    pub fn freeze_panes(&mut self, anchor: &str) -> Result<()> {
        let (r, c) = coordinate_to_tuple(anchor)?;
        self.features.operations.push(Arc::new(move |s| {
            s.set_freeze_panes(r - 1, (c - 1) as u16)?;
            Ok(())
        }));
        Ok(())
    }
    pub fn set_column_width(&mut self, column: u32, width: f64) -> Result<()> {
        crate::utils::cell::validate(1, column)?;
        if !width.is_finite() || width < 0.0 {
            return Err(Error::InvalidValue("column width".into()));
        }
        self.features.operations.push(Arc::new(move |s| {
            s.set_column_width((column - 1) as u16, width)?;
            Ok(())
        }));
        Ok(())
    }
}
