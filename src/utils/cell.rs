//! One-based Excel coordinates, as used by openpyxl.
use crate::{Error, Result};
pub const MAX_ROW: u32 = 1_048_576;
pub const MAX_COLUMN: u32 = 16_384;
pub fn validate(row: u32, column: u32) -> Result<()> {
    if row == 0 || row > MAX_ROW || column == 0 || column > MAX_COLUMN {
        return Err(Error::InvalidCoordinate(format!("({row}, {column})")));
    }
    Ok(())
}
pub fn column_index_from_string(s: &str) -> Result<u32> {
    let mut n = 0u32;
    if s.is_empty() || s.len() > 3 {
        return Err(Error::InvalidCoordinate(s.into()));
    }
    for b in s.bytes() {
        if !b.is_ascii_alphabetic() {
            return Err(Error::InvalidCoordinate(s.into()));
        }
        n = n * 26 + u32::from(b.to_ascii_uppercase() - b'A' + 1);
    }
    validate(1, n)?;
    Ok(n)
}
pub fn get_column_letter(mut n: u32) -> Result<String> {
    validate(1, n)?;
    let mut v = Vec::with_capacity(3);
    while n > 0 {
        n -= 1;
        v.push((b'A' + (n % 26) as u8) as char);
        n /= 26;
    }
    Ok(v.into_iter().rev().collect())
}
pub fn coordinate_from_string(s: &str) -> Result<(String, u32)> {
    let s = s.strip_prefix('$').unwrap_or(s);
    let split = s.bytes().take_while(|b| b.is_ascii_alphabetic()).count();
    let (letters, digits) = s.split_at(split);
    let digits = digits.strip_prefix('$').unwrap_or(digits);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err(Error::InvalidCoordinate(s.into()));
    }
    let row = digits
        .parse::<u32>()
        .map_err(|_| Error::InvalidCoordinate(s.into()))?;
    validate(row, column_index_from_string(letters)?)?;
    Ok((letters.to_ascii_uppercase(), row))
}
pub fn coordinate_to_tuple(s: &str) -> Result<(u32, u32)> {
    let (col, row) = coordinate_from_string(s)?;
    Ok((row, column_index_from_string(&col)?))
}
pub fn range_boundaries(s: &str) -> Result<(u32, u32, u32, u32)> {
    let (a, b) = s.split_once(':').unwrap_or((s, s));
    let (r1, c1) = coordinate_to_tuple(a)?;
    let (r2, c2) = coordinate_to_tuple(b)?;
    if r1 > r2 || c1 > c2 {
        return Err(Error::InvalidRange);
    }
    Ok((c1, r1, c2, r2))
}
