use crate::{Error, Result, Worksheet};
use std::path::Path;
#[derive(Clone, Debug)]
pub struct Workbook {
    sheets: Vec<Worksheet>,
    active: usize,
    pub(crate) imported: bool,
}
impl Default for Workbook {
    fn default() -> Self {
        Self::new()
    }
}
impl Workbook {
    pub fn new() -> Self {
        Self {
            sheets: vec![Worksheet::new("Sheet".into())],
            active: 0,
            imported: false,
        }
    }
    pub(crate) fn imported() -> Self {
        Self {
            sheets: vec![],
            active: 0,
            imported: true,
        }
    }
    pub fn active(&self) -> &Worksheet {
        &self.sheets[self.active]
    }
    pub fn active_mut(&mut self) -> &mut Worksheet {
        &mut self.sheets[self.active]
    }
    pub fn set_active(&mut self, index: usize) -> Result<()> {
        if index >= self.sheets.len() {
            return Err(Error::SheetNotFound(index.to_string()));
        }
        self.active = index;
        Ok(())
    }
    pub fn worksheets(&self) -> &[Worksheet] {
        &self.sheets
    }
    pub fn sheetnames(&self) -> Vec<&str> {
        self.sheets.iter().map(Worksheet::title).collect()
    }
    pub fn get_sheet_by_name(&self, title: &str) -> Result<&Worksheet> {
        self.sheets
            .iter()
            .find(|s| s.title() == title)
            .ok_or_else(|| Error::SheetNotFound(title.into()))
    }
    pub fn get_sheet_by_name_mut(&mut self, title: &str) -> Result<&mut Worksheet> {
        self.sheets
            .iter_mut()
            .find(|s| s.title() == title)
            .ok_or_else(|| Error::SheetNotFound(title.into()))
    }
    fn validate_title(&self, title: &str, except: Option<usize>) -> Result<()> {
        if title.is_empty()
            || title.encode_utf16().count() > 31
            || title
                .chars()
                .any(|c| c.is_control() || "[]:*?/\\".contains(c))
            || title.starts_with('\'')
            || title.ends_with('\'')
        {
            return Err(Error::InvalidTitle(title.into()));
        }
        if self
            .sheets
            .iter()
            .enumerate()
            .any(|(i, s)| Some(i) != except && s.title().to_lowercase() == title.to_lowercase())
        {
            return Err(Error::DuplicateTitle(title.into()));
        }
        Ok(())
    }
    pub fn create_sheet(&mut self, title: &str) -> Result<&mut Worksheet> {
        self.validate_title(title, None)?;
        self.sheets.push(Worksheet::new(title.into()));
        Ok(self.sheets.last_mut().unwrap())
    }
    pub fn rename_sheet(&mut self, old: &str, new: &str) -> Result<()> {
        let idx = self
            .sheets
            .iter()
            .position(|s| s.title() == old)
            .ok_or_else(|| Error::SheetNotFound(old.into()))?;
        if self.sheets.iter().any(|s| !s.features.is_empty()) {
            return Err(Error::Unsupported("rename with feature references".into()));
        }
        self.validate_title(new, Some(idx))?;
        self.sheets[idx].set_title(new.into());
        Ok(())
    }
    pub fn remove(&mut self, title: &str) -> Result<Worksheet> {
        let idx = self
            .sheets
            .iter()
            .position(|s| s.title() == title)
            .ok_or_else(|| Error::SheetNotFound(title.into()))?;
        if self.sheets.len() == 1 {
            return Err(Error::LastSheet);
        }
        if self.sheets.iter().any(|s| !s.features.is_empty()) {
            return Err(Error::Unsupported("remove with feature references".into()));
        }
        let sheet = self.sheets.remove(idx);
        if idx < self.active {
            self.active -= 1;
        } else if self.active >= self.sheets.len() {
            self.active = self.sheets.len() - 1;
        }
        Ok(sheet)
    }
    pub fn copy_worksheet(&mut self, source: &str, new_title: &str) -> Result<&mut Worksheet> {
        self.validate_title(new_title, None)?;
        let mut sheet = self.get_sheet_by_name(source)?.clone();
        if !sheet.features.is_empty() {
            return Err(Error::Unsupported("copy with feature references".into()));
        }
        sheet.set_title(new_title.into());
        self.sheets.push(sheet);
        Ok(self.sheets.last_mut().unwrap())
    }
    /// Save a new workbook. Imported files must use the explicit lossy export API.
    pub fn save(&self, path: impl AsRef<Path>) -> Result<()> {
        crate::writer::excel::save_workbook(self, path)
    }
    pub fn save_values_only(&self, path: impl AsRef<Path>) -> Result<()> {
        crate::writer::excel::save_values_only(self, path)
    }
}
