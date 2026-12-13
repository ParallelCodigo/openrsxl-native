use crate::utils::cell::{coordinate_to_tuple, get_column_letter, validate, MAX_COLUMN, MAX_ROW};
use crate::{Cell, CellValue, Error, Result};
use std::collections::BTreeMap;
#[derive(Clone, Debug)]
pub struct Worksheet {
    title: String,
    cells: BTreeMap<(u32, u32), Cell>,
    append_row: u32,
    pub(crate) features: super::features::Features,
}
impl Worksheet {
    pub(crate) fn new(title: String) -> Self {
        Self {
            title,
            cells: BTreeMap::new(),
            append_row: 0,
            features: Default::default(),
        }
    }
    pub fn title(&self) -> &str {
        &self.title
    }
    pub(crate) fn set_title(&mut self, title: String) {
        self.title = title;
    }
    pub fn cell(&mut self, row: u32, column: u32) -> Result<&mut Cell> {
        validate(row, column)?;
        if self.features.is_covered(row, column) {
            return Err(Error::InvalidRange);
        }
        self.append_row = self.append_row.max(row);
        Ok(self
            .cells
            .entry((row, column))
            .or_insert(Cell::new(row, column)?))
    }
    pub fn get(&self, coordinate: &str) -> Result<Option<&Cell>> {
        let pos = coordinate_to_tuple(coordinate)?;
        Ok(self.cells.get(&pos))
    }
    pub fn get_mut(&mut self, coordinate: &str) -> Result<&mut Cell> {
        let (r, c) = coordinate_to_tuple(coordinate)?;
        self.cell(r, c)
    }
    pub fn set(&mut self, coordinate: &str, value: impl Into<CellValue>) -> Result<()> {
        self.get_mut(coordinate)?.set_value(value);
        Ok(())
    }
    pub fn append<I, V>(&mut self, values: I) -> Result<()>
    where
        I: IntoIterator<Item = V>,
        V: Into<CellValue>,
    {
        let row = self.append_row.checked_add(1).ok_or(Error::InvalidRange)?;
        validate(row, 1)?;
        // Collect at most one row, so an invalid width leaves the sheet unchanged.
        let values: Vec<CellValue> = values
            .into_iter()
            .take(MAX_COLUMN as usize + 1)
            .map(Into::into)
            .collect();
        if values.len() > MAX_COLUMN as usize {
            return Err(Error::InvalidRange);
        }
        if (1..=values.len() as u32).any(|c| self.features.is_covered(row, c)) {
            return Err(Error::InvalidRange);
        }
        for (i, v) in values.into_iter().enumerate() {
            self.cell(row, i as u32 + 1)?.set_value(v);
        }
        self.append_row = row;
        Ok(())
    }
    pub fn max_row(&self) -> u32 {
        self.cells.keys().next_back().map_or(1, |p| p.0)
    }
    pub fn max_column(&self) -> u32 {
        self.cells.keys().map(|p| p.1).max().unwrap_or(1)
    }
    pub fn calculate_dimension(&self) -> String {
        let Some((&(min_r, _), _)) = self.cells.first_key_value() else {
            return "A1:A1".into();
        };
        let min_c = self.cells.keys().map(|p| p.1).min().unwrap_or(1);
        format!(
            "{}{}:{}{}",
            get_column_letter(min_c).unwrap(),
            min_r,
            get_column_letter(self.max_column()).unwrap(),
            self.max_row()
        )
    }
    pub fn iter_rows(
        &self,
        min_row: u32,
        max_row: u32,
        min_col: u32,
        max_col: u32,
    ) -> Result<impl Iterator<Item = Vec<Option<&Cell>>> + '_> {
        validate(min_row, min_col)?;
        validate(max_row, max_col)?;
        if min_row > max_row || min_col > max_col {
            return Err(Error::InvalidRange);
        }
        Ok((min_row..=max_row).map(move |r| {
            (min_col..=max_col)
                .map(|c| self.cells.get(&(r, c)))
                .collect()
        }))
    }
    pub fn iter_cols(
        &self,
        min_row: u32,
        max_row: u32,
        min_col: u32,
        max_col: u32,
    ) -> Result<impl Iterator<Item = Vec<Option<&Cell>>> + '_> {
        validate(min_row, min_col)?;
        validate(max_row, max_col)?;
        if min_row > max_row || min_col > max_col {
            return Err(Error::InvalidRange);
        }
        Ok((min_col..=max_col).map(move |c| {
            (min_row..=max_row)
                .map(|r| self.cells.get(&(r, c)))
                .collect()
        }))
    }
    pub fn values(&self) -> impl Iterator<Item = Vec<Option<&CellValue>>> + '_ {
        let max_col = self.max_column();
        (1..=self.max_row()).map(move |r| {
            (1..=max_col)
                .map(|c| self.cells.get(&(r, c)).map(|cell| &cell.value))
                .collect()
        })
    }
    pub fn set_style(&mut self, coordinate: &str, style: crate::styles::Format) -> Result<()> {
        self.get_mut(coordinate)?.set_style(style);
        Ok(())
    }
    pub fn merge_cells(&mut self, range: &str) -> Result<()> {
        let bounds = super::features::Bounds::parse(range)?;
        if bounds.single()
            || self.features.merges.iter().any(|b| b.overlaps(bounds))
            || self.cells.iter().any(|(&(r, c), cell)| {
                bounds.covered(r, c) && (cell.value != CellValue::Empty || cell.style.is_some())
            })
        {
            return Err(Error::InvalidRange);
        }
        self.cells.retain(|&(r, c), _| !bounds.covered(r, c));
        self.features.merges.push(bounds);
        Ok(())
    }
    pub fn unmerge_cells(&mut self, range: &str) -> Result<()> {
        let bounds = super::features::Bounds::parse(range)?;
        let i = self
            .features
            .merges
            .iter()
            .position(|b| *b == bounds)
            .ok_or(Error::InvalidRange)?;
        self.features.merges.remove(i);
        Ok(())
    }
    pub fn used_cells(&self) -> impl Iterator<Item = &Cell> {
        self.cells.values()
    }
    pub fn delete_rows(&mut self, idx: u32, amount: u32) -> Result<()> {
        if amount == 0 {
            return Ok(());
        }
        if !self.features.is_empty() {
            return Err(Error::Unsupported(
                "row changes with merged ranges or drawing/rule anchors".into(),
            ));
        }
        validate(idx, 1)?;
        let end = idx.checked_add(amount - 1).ok_or(Error::InvalidRange)?;
        if end > MAX_ROW {
            return Err(Error::InvalidRange);
        }
        let mut out = BTreeMap::new();
        for ((r, c), cell) in std::mem::take(&mut self.cells) {
            if r >= idx && r <= end {
                continue;
            }
            let nr = if r > end { r - amount } else { r };
            let mut new = Cell::new(nr, c)?;
            new.value = cell.value;
            new.style = cell.style;
            out.insert((nr, c), new);
        }
        self.cells = out;
        self.append_row = self.cells.keys().next_back().map_or(0, |p| p.0);
        Ok(())
    }
    pub fn insert_rows(&mut self, idx: u32, amount: u32) -> Result<()> {
        if amount == 0 {
            return Ok(());
        }
        if !self.features.is_empty() {
            return Err(Error::Unsupported(
                "row changes with merged ranges or drawing/rule anchors".into(),
            ));
        }
        validate(idx, 1)?;
        if self
            .cells
            .keys()
            .any(|&(r, _)| r >= idx && r.checked_add(amount).map_or(true, |n| n > MAX_ROW))
        {
            return Err(Error::InvalidRange);
        }
        let mut out = BTreeMap::new();
        for ((r, c), cell) in std::mem::take(&mut self.cells) {
            let nr = if r >= idx { r + amount } else { r };
            let mut new = Cell::new(nr, c)?;
            new.value = cell.value;
            new.style = cell.style;
            out.insert((nr, c), new);
        }
        self.cells = out;
        self.append_row = self.cells.keys().next_back().map_or(0, |p| p.0);
        Ok(())
    }
}
