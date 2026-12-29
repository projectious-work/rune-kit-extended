//! Excel workbooks (`excel-export`): sheets of values, written as Office Open XML.
//!
//! A program that opens a workbook keeps numbers with 15 digits. What needs more is written as text,
//! so that no digit changes; the same holds for dates before March 1900, which Excel counts wrongly.

use std::collections::BTreeSet;
use std::fmt::Write;

use super::sheet::{DAY_MS, Sheet, SheetCell, decimal, figure};
use super::{xml, zip::Archive};
use crate::model::base::ModelError;

/// The most rows, columns and characters of a cell that Excel opens.
const MOST_ROWS: usize = 1_048_576;
const MOST_COLUMNS: usize = 16_384;
const MOST_TEXT: usize = 32_767;
/// The most characters of the name of a sheet.
const MOST_NAME: usize = 31;
/// The digits of a number that Excel keeps.
const DIGITS: u32 = 15;
/// The most places after the point that Excel shows.
const MOST_SCALE: u8 = 30;
/// The day number of 1899-12-30, from which Excel counts days since March 1900.
const EPOCH: i64 = -25_569;
/// The days from 1900-03-01 up to 9999-12-31.
const DAYS: std::ops::RangeInclusive<i64> = -25_508..=2_932_896;

/// The formats of cells, by their place in the styles; the decimals follow them by their scale.
const HEAD: usize = 1;
const DATE: usize = 2;
const TIME: usize = 3;
const TIME_MS: usize = 4;
const WORDS: usize = 5;
const FIGURE_WORDS: usize = 6;
const SCALES: usize = 7;

/// How much is written at most.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorkbookLimits {
    /// The most cells of all sheets together.
    pub cells: usize,
}

impl Default for WorkbookLimits {
    fn default() -> WorkbookLimits {
        WorkbookLimits { cells: 2_000_000 }
    }
}

/// The bytes of an `.xlsx` file with these sheets. The same sheets give the same bytes.
///
/// It takes a while for large tables, so a host may call it on a thread of its own.
///
/// ```
/// use rune_kit_extended::model::export::{Sheet, SheetCell, SheetColumn, WorkbookLimits, workbook};
///
/// let sheet = Sheet {
///     name: "Orders".into(),
///     columns: vec![SheetColumn { title: "Amount".into(), width: 12.0 }],
///     rows: vec![vec![SheetCell::Decimal { mantissa: 1250, scale: 2 }]],
/// };
/// let bytes = workbook(&[sheet], WorkbookLimits::default())?;
/// assert!(bytes.starts_with(b"PK"));
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
///
/// # Errors
///
/// [`ModelError::LimitExceeded`] for more sheets, rows, columns, cells or characters of a cell than
/// Excel opens or the limits allow, and without a sheet; then nothing is written.
pub fn workbook(sheets: &[Sheet], limits: WorkbookLimits) -> Result<Vec<u8>, ModelError> {
    check(sheets, limits)?;
    let mut archive = Archive::default();
    let count = sheets.len();
    archive.add("[Content_Types].xml", content_types(count).as_bytes())?;
    archive.add("_rels/.rels", RELATIONS.as_bytes())?;
    archive.add("xl/workbook.xml", book(sheets).as_bytes())?;
    archive.add("xl/_rels/workbook.xml.rels", parts(count).as_bytes())?;
    archive.add("xl/styles.xml", styles().as_bytes())?;
    for (at, sheet) in sheets.iter().enumerate() {
        let name = format!("xl/worksheets/sheet{}.xml", at + 1);
        archive.add(&name, body(sheet).as_bytes())?;
    }
    archive.finish()
}

fn check(sheets: &[Sheet], limits: WorkbookLimits) -> Result<(), ModelError> {
    let refuse = |limit| Err(ModelError::LimitExceeded { limit });
    if sheets.is_empty() || sheets.len() > 255 {
        return refuse("workbook_sheets");
    }
    let mut cells = 0_usize;
    for sheet in sheets {
        let widest = sheet.rows.iter().map(Vec::len).max().unwrap_or(0);
        if sheet.rows.len() >= MOST_ROWS {
            return refuse("sheet_rows");
        }
        if sheet.columns.len().max(widest) > MOST_COLUMNS {
            return refuse("sheet_columns");
        }
        cells += sheet.columns.len() + sheet.rows.iter().map(Vec::len).sum::<usize>();
        if cells > limits.cells {
            return refuse("workbook_cells");
        }
        // Excel counts the units of UTF-16.
        let long = |text: &str| text.len() > MOST_TEXT && text.encode_utf16().count() > MOST_TEXT;
        let title = sheet.columns.iter().any(|c| long(&c.title));
        let within = |cell: &SheetCell| matches!(cell, SheetCell::Text(text) if long(text));
        if title || sheet.rows.iter().flatten().any(within) {
            return refuse("sheet_text");
        }
    }
    Ok(())
}

const DECLARATION: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n";
const MAIN: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const RELATIONS: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
<Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"xl/workbook.xml\"/>\
</Relationships>";

fn content_types(sheets: usize) -> String {
    const KIND: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml";
    let mut out = format!(
        "{DECLARATION}<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">\
         <Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\
         <Default Extension=\"xml\" ContentType=\"application/xml\"/>\
         <Override PartName=\"/xl/workbook.xml\" ContentType=\"{KIND}.sheet.main+xml\"/>\
         <Override PartName=\"/xl/styles.xml\" ContentType=\"{KIND}.styles+xml\"/>"
    );
    for at in 1..=sheets {
        let _ = write!(
            out,
            "<Override PartName=\"/xl/worksheets/sheet{at}.xml\" ContentType=\"{KIND}.worksheet+xml\"/>"
        );
    }
    out + "</Types>"
}

fn parts(sheets: usize) -> String {
    const KIND: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
    let mut out = format!(
        "{DECLARATION}<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">"
    );
    for at in 1..=sheets {
        let _ = write!(
            out,
            "<Relationship Id=\"rId{at}\" Type=\"{KIND}/worksheet\" Target=\"worksheets/sheet{at}.xml\"/>"
        );
    }
    let _ = write!(
        out,
        "<Relationship Id=\"rId{}\" Type=\"{KIND}/styles\" Target=\"styles.xml\"/></Relationships>",
        sheets + 1
    );
    out
}

/// The names of the tabs: none empty, none twice, none that Excel refuses.
fn names(sheets: &[Sheet]) -> Vec<String> {
    let mut taken = BTreeSet::new();
    let cut = |text: &str, most: usize| {
        let mut units = 0;
        let keep = text.chars().take_while(|c| {
            units += c.len_utf16();
            units <= most
        });
        keep.collect::<String>().trim_end().to_string()
    };
    let name = |sheet: &Sheet| {
        let refused = |c: char| "[]:*?/\\".contains(c) || c.is_control() || !xml::allowed(c);
        let clean = sheet.name.replace(refused, " ");
        let clean = cut(clean.trim(), MOST_NAME);
        let clean = clean.trim_matches(['\'', ' ']);
        // Excel keeps the name "History" for itself.
        let own = clean.eq_ignore_ascii_case("history");
        match clean {
            "" => "Sheet".to_string(),
            clean if own => format!("{clean} 1"),
            clean => clean.to_string(),
        }
    };
    let mut out = Vec::new();
    for sheet in sheets {
        let first = name(sheet);
        let mut wanted = first.clone();
        let mut number = 2;
        while !taken.insert(wanted.to_lowercase()) {
            let end = format!(" {number}");
            wanted = cut(&first, MOST_NAME - end.len()) + &end;
            number += 1;
        }
        out.push(wanted);
    }
    out
}

fn book(sheets: &[Sheet]) -> String {
    let mut out = format!(
        "{DECLARATION}<workbook xmlns=\"{MAIN}\" \
         xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\"><sheets>"
    );
    for (at, name) in names(sheets).iter().enumerate() {
        out.push_str("<sheet name=\"");
        xml::text(&mut out, name);
        let _ = write!(out, "\" sheetId=\"{0}\" r:id=\"rId{0}\"/>", at + 1);
    }
    out + "</sheets></workbook>"
}

fn styles() -> String {
    const OWN: usize = 164;
    let mut out = format!("{DECLARATION}<styleSheet xmlns=\"{MAIN}\">");
    let _ = write!(out, "<numFmts count=\"{}\">", 3 + usize::from(MOST_SCALE));
    for (at, code) in [
        "yyyy-mm-dd",
        "yyyy-mm-dd hh:mm:ss",
        "yyyy-mm-dd hh:mm:ss.000",
    ]
    .iter()
    .enumerate()
    {
        let _ = write!(
            out,
            "<numFmt numFmtId=\"{}\" formatCode=\"{code}\"/>",
            OWN + at
        );
    }
    for scale in 1..=usize::from(MOST_SCALE) {
        let (id, zeros) = (OWN + 2 + scale, "0".repeat(scale));
        let _ = write!(out, "<numFmt numFmtId=\"{id}\" formatCode=\"0.{zeros}\"/>");
    }
    out.push_str(
        "</numFmts><fonts count=\"2\"><font><sz val=\"11\"/><name val=\"Calibri\"/></font>\
         <font><b/><sz val=\"11\"/><name val=\"Calibri\"/></font></fonts>\
         <fills count=\"2\"><fill><patternFill patternType=\"none\"/></fill>\
         <fill><patternFill patternType=\"gray125\"/></fill></fills>\
         <borders count=\"1\"><border><left/><right/><top/><bottom/><diagonal/></border></borders>\
         <cellStyleXfs count=\"1\"><xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\"/></cellStyleXfs>",
    );
    let _ = write!(
        out,
        "<cellXfs count=\"{}\">",
        SCALES + 1 + usize::from(MOST_SCALE)
    );
    let mut style = |format: usize, font: usize, more: &str| {
        let _ = write!(
            out,
            "<xf numFmtId=\"{format}\" fontId=\"{font}\" fillId=\"0\" borderId=\"0\" xfId=\"0\" \
             applyNumberFormat=\"1\" applyFont=\"1\" applyAlignment=\"1\">{more}</xf>"
        );
    };
    style(0, 0, "");
    style(49, 1, "<alignment vertical=\"top\" wrapText=\"1\"/>");
    style(OWN, 0, "");
    style(OWN + 1, 0, "");
    style(OWN + 2, 0, "");
    style(49, 0, "");
    style(49, 0, "<alignment horizontal=\"right\"/>");
    style(1, 0, "");
    for scale in 1..=usize::from(MOST_SCALE) {
        style(OWN + 2 + scale, 0, "");
    }
    out + "</cellXfs><cellStyles count=\"1\"><cellStyle name=\"Normal\" xfId=\"0\" builtinId=\"0\"/></cellStyles></styleSheet>"
}

/// The letters of a column, counted from 0.
fn letters(column: usize) -> String {
    let mut at = column + 1;
    let mut out = Vec::new();
    while at > 0 {
        at -= 1;
        out.push(char::from(b'A' + (at % 26) as u8));
        at /= 26;
    }
    out.iter().rev().collect()
}

fn body(sheet: &Sheet) -> String {
    let widest = sheet.rows.iter().map(Vec::len).max().unwrap_or(0);
    let columns: Vec<String> = (0..sheet.columns.len().max(widest)).map(letters).collect();
    let mut out = format!("{DECLARATION}<worksheet xmlns=\"{MAIN}\">");
    out.push_str(
        "<sheetViews><sheetView workbookViewId=\"0\">\
         <pane ySplit=\"1\" topLeftCell=\"A2\" activePane=\"bottomLeft\" state=\"frozen\"/>\
         <selection pane=\"bottomLeft\"/></sheetView></sheetViews>",
    );
    if !sheet.columns.is_empty() {
        out.push_str("<cols>");
        for (at, column) in sheet.columns.iter().enumerate() {
            let width = if column.width.is_finite() {
                column.width.clamp(1.0, 255.0)
            } else {
                10.0
            };
            let _ = write!(
                out,
                "<col min=\"{0}\" max=\"{0}\" width=\"{width}\" customWidth=\"1\"/>",
                at + 1
            );
        }
        out.push_str("</cols>");
    }
    out.push_str("<sheetData><row r=\"1\">");
    for (column, letters) in sheet.columns.iter().zip(&columns) {
        string(&mut out, letters, 1, HEAD, &column.title);
    }
    out.push_str("</row>");
    for (at, row) in sheet.rows.iter().enumerate() {
        let number = at + 2;
        let _ = write!(out, "<row r=\"{number}\">");
        for (cell, letters) in row.iter().zip(&columns) {
            write_cell(&mut out, letters, number, cell);
        }
        out.push_str("</row>");
    }
    out.push_str("</sheetData>");
    if let Some(last) = sheet.columns.len().checked_sub(1) {
        let _ = write!(
            out,
            "<autoFilter ref=\"A1:{}{}\"/>",
            columns[last],
            sheet.rows.len() + 1
        );
    }
    out + "</worksheet>"
}

/// A cell with text. A character that XML refuses, and a carriage return, is written as `_x0001_`,
/// which Excel reads back; so is the beginning of a text that looks like that.
fn string(out: &mut String, letters: &str, row: usize, style: usize, value: &str) {
    let _ = write!(
        out,
        "<c r=\"{letters}{row}\" s=\"{style}\" t=\"inlineStr\"><is><t xml:space=\"preserve\">"
    );
    for (at, c) in value.char_indices() {
        let code = || value.as_bytes().get(at + 1..at + 7);
        let coded = |code: &[u8]| {
            code[0] == b'x' && code[5] == b'_' && code[1..5].iter().all(u8::is_ascii_hexdigit)
        };
        if !xml::allowed(c) || c == '\r' || (c == '_' && code().is_some_and(coded)) {
            let _ = write!(out, "_x{:04X}_", u32::from(c));
        } else {
            xml::text(out, c.encode_utf8(&mut [0; 4]));
        }
    }
    out.push_str("</t></is></c>");
}

fn write_cell(out: &mut String, letters: &str, row: usize, cell: &SheetCell) {
    let mut number = |style: usize, value: &dyn std::fmt::Display| {
        let _ = write!(
            out,
            "<c r=\"{letters}{row}\" s=\"{style}\"><v>{value}</v></c>"
        );
    };
    let exact = |digits: u128| digits < 10_u128.pow(DIGITS);
    match cell {
        SheetCell::Empty => return,
        SheetCell::Text(text) => return string(out, letters, row, WORDS, text),
        SheetCell::Boolean(value) => {
            let value = u8::from(*value);
            let _ = write!(out, "<c r=\"{letters}{row}\" t=\"b\"><v>{value}</v></c>");
            return;
        }
        SheetCell::Integer(value) if exact(value.unsigned_abs().into()) => {
            return number(SCALES, value);
        }
        SheetCell::Decimal { mantissa, scale }
            if *scale <= MOST_SCALE && exact(mantissa.unsigned_abs()) =>
        {
            return number(SCALES + usize::from(*scale), &decimal(*mantissa, *scale));
        }
        // Excel has no numbers below or above these.
        SheetCell::Float(v) if *v == 0.0 || (1e-307..1e308).contains(&v.abs()) => {
            return number(0, &format_args!("{v:?}"));
        }
        SheetCell::Date(day) if DAYS.contains(day) => return number(DATE, &(day - EPOCH)),
        SheetCell::Time(wall) if DAYS.contains(&wall.div_euclid(DAY_MS)) => {
            let (day, rest) = (wall.div_euclid(DAY_MS), wall.rem_euclid(DAY_MS));
            let serial = (day - EPOCH) as f64 + rest as f64 / DAY_MS as f64;
            return number(if rest % 1000 == 0 { TIME } else { TIME_MS }, &serial);
        }
        _ => {}
    }
    string(out, letters, row, FIGURE_WORDS, &figure(cell));
}

#[cfg(test)]
mod tests;
