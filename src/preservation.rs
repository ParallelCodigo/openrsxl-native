//! Surgical edits of existing scalar cells, retaining unrelated OOXML part contents.
//! Not a general-purpose workbook round-trip serializer.
use crate::utils::cell::coordinate_to_tuple;
use crate::{CellValue, Error, Result};
use roxmltree::Document;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::File,
    io::{Read, Write},
    path::Path,
};
use zip::{write::SimpleFileOptions, ZipArchive, ZipWriter};
const MAIN: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const PKG: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
const LIMIT: u64 = 64 * 1024 * 1024;
fn unsupported(s: impl Into<String>) -> Error {
    Error::Unsupported(s.into())
}
fn ziperr(e: zip::result::ZipError) -> Error {
    unsupported(format!("ZIP: {e}"))
}
fn xml(s: &str) -> Result<Document<'_>> {
    Document::parse(s).map_err(|e| unsupported(format!("XML: {e}")))
}
fn read_part(a: &mut ZipArchive<File>, name: &str) -> Result<String> {
    let mut f = a.by_name(name).map_err(ziperr)?;
    if f.size() > LIMIT {
        return Err(unsupported("XML part exceeds 64 MiB"));
    }
    let mut s = String::new();
    f.by_ref().take(LIMIT + 1).read_to_string(&mut s)?;
    if s.len() as u64 > LIMIT {
        return Err(unsupported("XML part exceeds limit"));
    }
    Ok(s)
}
#[derive(Clone, Debug)]
pub struct CellEdit {
    pub sheet: String,
    pub coordinate: String,
    pub value: CellValue,
}
impl CellEdit {
    pub fn new(sheet: &str, coordinate: &str, value: impl Into<CellValue>) -> Self {
        Self {
            sheet: sheet.into(),
            coordinate: coordinate.into(),
            value: value.into(),
        }
    }
}
fn escape(s: &str) -> Result<String> {
    if s.encode_utf16().count()>32767||s.chars().any(|c|matches!(c,'\u{0}'..='\u{8}'|'\u{b}'|'\u{c}'|'\u{e}'..='\u{1f}'|'\u{fffe}'|'\u{ffff}'))||s.contains("_x"){return Err(Error::InvalidValue("invalid or OOXML escape-sensitive string".into()));}
    Ok(s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('\r', "&#13;"))
}
fn value_xml(v: &CellValue) -> Result<(&'static str, String)> {
    Ok(match v {
        CellValue::Empty => ("n", String::new()),
        CellValue::String(s) => (
            "inlineStr",
            format!("<is><t xml:space=\"preserve\">{}</t></is>", escape(s)?),
        ),
        CellValue::Bool(b) => ("b", format!("<v>{}</v>", u8::from(*b))),
        CellValue::Integer(n) if n.unsigned_abs() <= 9_007_199_254_740_991 => {
            ("n", format!("<v>{n}</v>"))
        }
        CellValue::Number(n) if n.is_finite() => ("n", format!("<v>{n}</v>")),
        _ => {
            return Err(unsupported(
                "patch supports only finite scalar values, not formulas/errors",
            ))
        }
    })
}
/// Patch only existing plain cells, writing a new archive. Other ZIP entries are raw-copied.
/// Cached formula results, pivot caches and external references are not recalculated.
/// Signed files, shared/array-formula sheets, and unusual cell metadata are rejected.
pub fn patch_cells(
    source: impl AsRef<Path>,
    destination: impl AsRef<Path>,
    edits: &[CellEdit],
) -> Result<()> {
    let destination = destination.as_ref();
    if !destination
        .extension()
        .and_then(|x| x.to_str())
        .is_some_and(|s| s.eq_ignore_ascii_case("xlsx"))
    {
        return Err(unsupported("only .xlsx output"));
    }
    let mut archive = ZipArchive::new(File::open(source)?).map_err(ziperr)?;
    let mut names = BTreeSet::new();
    for i in 0..archive.len() {
        let f = archive.by_index(i).map_err(ziperr)?;
        let name = f.name().to_owned();
        if !names.insert(name.clone())
            || name.to_ascii_lowercase().contains("_xmlsignatures")
            || name.to_ascii_lowercase().ends_with("vbaproject.bin")
        {
            return Err(unsupported("duplicate, signed or macro-enabled package"));
        }
    }
    let workbook = read_part(&mut archive, "xl/workbook.xml")?;
    let relationships = read_part(&mut archive, "xl/_rels/workbook.xml.rels")?;
    let wb = xml(&workbook)?;
    let rel = xml(&relationships)?;
    let mut groups: BTreeMap<String, BTreeMap<(u32, u32), &CellValue>> = BTreeMap::new();
    for edit in edits {
        let sheet = wb
            .descendants()
            .find(|n| {
                n.has_tag_name((MAIN, "sheet")) && n.attribute("name") == Some(edit.sheet.as_str())
            })
            .ok_or_else(|| Error::SheetNotFound(edit.sheet.clone()))?;
        let id = sheet
            .attribute((REL, "id"))
            .ok_or_else(|| unsupported("sheet relationship missing"))?;
        let r = rel
            .descendants()
            .find(|n| n.has_tag_name((PKG, "Relationship")) && n.attribute("Id") == Some(id))
            .ok_or_else(|| unsupported("sheet relationship missing"))?;
        if r.attribute("Type")
            != Some("http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet")
            || r.attribute("TargetMode") == Some("External")
        {
            return Err(unsupported("not an internal worksheet"));
        }
        let t = r
            .attribute("Target")
            .ok_or_else(|| unsupported("sheet target missing"))?;
        let path = if let Some(t) = t.strip_prefix('/') {
            t.to_owned()
        } else {
            format!("xl/{t}")
        };
        if !path.starts_with("xl/worksheets/") || path.contains("..") || path.contains('\\') {
            return Err(unsupported("unusual worksheet path"));
        }
        if groups
            .entry(path)
            .or_default()
            .insert(coordinate_to_tuple(&edit.coordinate)?, &edit.value)
            .is_some()
        {
            return Err(unsupported("duplicate edit"));
        }
    }
    let mut changed = BTreeMap::new();
    for (part, edits) in groups {
        let source = read_part(&mut archive, &part)?;
        let doc = xml(&source)?;
        let root = doc.root_element();
        if !root.has_tag_name((MAIN, "worksheet")) || root.lookup_namespace_uri(None) != Some(MAIN)
        {
            return Err(unsupported("nonstandard worksheet namespace"));
        }
        if doc
            .descendants()
            .any(|n| n.has_tag_name((MAIN, "f")) && n.attribute("t").is_some_and(|t| t != "normal"))
        {
            return Err(unsupported("worksheet contains shared or array formulas"));
        }
        let mut replacements = Vec::new();
        let mut seen = BTreeSet::new();
        for n in doc.descendants().filter(|n| {
            n.has_tag_name((MAIN, "c"))
                && n.parent().is_some_and(|p| p.has_tag_name((MAIN, "row")))
                && n.parent()
                    .and_then(|p| p.parent())
                    .is_some_and(|p| p.has_tag_name((MAIN, "sheetData")))
        }) {
            let Some(coord) = n.attribute("r") else {
                continue;
            };
            let pos = coordinate_to_tuple(coord)?;
            let Some(value) = edits.get(&pos) else {
                continue;
            };
            if !seen.insert(pos)
                || n.attributes()
                    .any(|a| a.namespace().is_some() || !matches!(a.name(), "r" | "s" | "t"))
                || n.children()
                    .any(|x| x.is_element() && !matches!(x.tag_name().name(), "v" | "is"))
                || n.descendants().any(|x| x.has_tag_name((MAIN, "r")))
            {
                return Err(unsupported(format!("complex cell {coord}")));
            }
            if n.attribute("t")
                .is_some_and(|t| !matches!(t, "n" | "b" | "s" | "inlineStr" | "str"))
            {
                return Err(unsupported(format!("unsupported original type at {coord}")));
            }
            let range = n.range();
            if !source[range.clone()].starts_with("<c") {
                return Err(unsupported("prefixed cell"));
            }
            let style = if let Some(s) = n.attribute("s") {
                let index = s
                    .parse::<u32>()
                    .map_err(|_| unsupported("invalid style id"))?;
                format!(" s=\"{index}\"")
            } else {
                String::new()
            };
            let (t, content) = value_xml(value)?;
            let coord = format!("{}{}", crate::utils::cell::get_column_letter(pos.1)?, pos.0);
            replacements.push((
                range,
                format!("<c r=\"{coord}\"{style} t=\"{t}\">{content}</c>"),
            ));
        }
        if seen.len() != edits.len() {
            return Err(unsupported(
                "patch target must be an existing explicit cell",
            ));
        }
        replacements.sort_by_key(|(r, _)| std::cmp::Reverse(r.start));
        let mut out = source.clone();
        for (range, content) in replacements {
            out.replace_range(range, &content);
        }
        xml(&out)?;
        changed.insert(part, out);
    }
    let dir = destination
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    {
        let mut writer = ZipWriter::new(tmp.as_file_mut());
        for i in 0..archive.len() {
            let file = archive.by_index(i).map_err(ziperr)?;
            if let Some(content) = changed.get(file.name()) {
                writer
                    .start_file(
                        file.name(),
                        SimpleFileOptions::default()
                            .compression_method(zip::CompressionMethod::Deflated),
                    )
                    .map_err(ziperr)?;
                writer.write_all(content.as_bytes())?;
            } else {
                writer.raw_copy_file(file).map_err(ziperr)?;
            }
        }
        writer.finish().map_err(ziperr)?;
    }
    tmp.as_file().sync_all()?;
    tmp.persist_noclobber(destination)
        .map_err(|e| Error::Io(e.error))?;
    Ok(())
}
