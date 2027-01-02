//! Module `model.export`: delimited text, written and read by the rules of RFC 4180
//! (`data-grid`); with the feature `export` also Excel workbooks (`excel-export`), pictures as PNG
//! (`chart-export`) and pages as PDF (`print-view`).
//!
//! All of it is a plain function over data that gives text or bytes. The host writes the file.

use std::borrow::Cow;

use crate::model::base::ModelError;
use crate::model::base::unseen::is_unseen;

#[cfg(feature = "file-export")]
mod drawing;
#[cfg(feature = "print-view")]
mod paper;
#[cfg(feature = "file-export")]
mod pdf;
#[cfg(feature = "file-export")]
mod picture;
#[cfg(feature = "file-export")]
mod sheet;
#[cfg(feature = "file-export")]
mod workbook;
#[cfg(feature = "file-export")]
pub(in crate::model) mod xml;
#[cfg(feature = "file-export")]
mod zip;

#[cfg(feature = "file-export")]
pub use drawing::Drawing;
#[cfg(feature = "file-export")]
pub(crate) use drawing::{End, Ink, Item, Stroke, Way, rounded};
#[cfg(feature = "print-view")]
pub(crate) use paper::lines;
#[cfg(feature = "print-view")]
pub use paper::{PageSetup, Paper};
#[cfg(feature = "file-export")]
pub use pdf::PdfWriter;
#[cfg(feature = "file-export")]
pub use picture::Picture;
#[cfg(feature = "file-export")]
pub use sheet::{Sheet, SheetCell, SheetColumn};
#[cfg(feature = "file-export")]
pub use workbook::{WorkbookLimits, workbook};

/// The checksum of ZIP and PNG over these parts in turn.
#[cfg(feature = "file-export")]
fn crc32(parts: &[&[u8]]) -> u32 {
    const TABLE: [u32; 256] = {
        let mut table = [0; 256];
        let mut at = 0;
        while at < 256 {
            let mut value = at as u32;
            let mut bit = 0;
            while bit < 8 {
                value = if value & 1 == 1 {
                    0xEDB8_8320 ^ (value >> 1)
                } else {
                    value >> 1
                };
                bit += 1;
            }
            table[at] = value;
            at += 1;
        }
        table
    };
    let bytes = parts.iter().copied().flatten();
    !bytes.fold(!0, |sum, byte| {
        TABLE[((sum ^ u32::from(*byte)) & 0xFF) as usize] ^ (sum >> 8)
    })
}

/// What separates the fields.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Delimiter {
    /// A comma.
    Csv,
    /// A tab.
    Tsv,
}

impl Delimiter {
    fn char(self) -> char {
        match self {
            Delimiter::Csv => ',',
            Delimiter::Tsv => '\t',
        }
    }
}

/// A field to write. Only text can be mistaken for a formula.
#[derive(Clone, Debug, PartialEq)]
pub enum Field {
    /// Text, which may come from anyone.
    Text(String),
    /// The text of a number, date or other value, which is written as it is.
    Plain(String),
}

/// How text is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WriteOptions {
    /// Puts `'` before text that a spreadsheet would run as a formula. On by default.
    pub neutralize_formulas: bool,
}

impl Default for WriteOptions {
    fn default() -> WriteOptions {
        WriteOptions {
            neutralize_formulas: true,
        }
    }
}

/// How much text is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReadLimits {
    /// The most bytes, checked before reading.
    pub bytes: usize,
    /// The most fields, checked while reading.
    pub cells: usize,
}

impl Default for ReadLimits {
    fn default() -> ReadLimits {
        ReadLimits {
            bytes: 16_777_216,
            cells: 1_000_000,
        }
    }
}

/// The rows as delimited text; every row ends with CR and LF.
pub fn write(rows: &[Vec<Field>], delimiter: Delimiter, options: WriteOptions) -> String {
    let mut out = String::new();
    for row in rows {
        for (i, field) in row.iter().enumerate() {
            if i > 0 {
                out.push(delimiter.char());
            }
            // A row with one empty field would look like no row to other programs.
            write_field(&mut out, field, delimiter, options, row.len() == 1);
        }
        out.push_str("\r\n");
    }
    out
}

fn write_field(
    out: &mut String,
    field: &Field,
    delimiter: Delimiter,
    options: WriteOptions,
    alone: bool,
) {
    let (text, formula) = match field {
        Field::Text(text) => (text, text.starts_with('\r') || starts_formula(text)),
        Field::Plain(text) => (text, false),
    };
    let special = |c: char| c == delimiter.char() || matches!(c, '"' | '\r' | '\n');
    let quoted = text.contains(special)
        || text.starts_with(' ')
        || text.ends_with(' ')
        || (alone && text.is_empty());
    if quoted {
        out.push('"');
    }
    if formula && options.neutralize_formulas {
        out.push('\'');
    }
    let inside = matches!(field, Field::Text(_)) && delimiter == Delimiter::Csv;
    let text = if inside && options.neutralize_formulas {
        neutralize_parts(text)
    } else {
        Cow::Borrowed(text.as_str())
    };
    if quoted {
        out.push_str(&text.replace('"', "\"\""));
        out.push('"');
    } else {
        out.push_str(&text);
    }
}

/// Whether a text begins like a formula. Quotes, spaces and invisible characters before it do not stop
/// every program, and some read full-width signs like the usual ones.
fn starts_formula(text: &str) -> bool {
    let skipped = |c: char| c != '\t' && (c == '"' || c.is_whitespace() || is_unseen(c));
    let start = text.trim_start_matches(skipped);
    start.starts_with(['=', '+', '-', '@', '\t', '＝', '＋', '－', '＠'])
}

/// Neutralizes each formula inside a text. A spreadsheet set to semicolons, as in much of Europe,
/// cuts a file with commas at the semicolons and line ends of a text, also between quotes.
fn neutralize_parts(text: &str) -> Cow<'_, str> {
    let cut = |c: char| matches!(c, ';' | '\r' | '\n');
    if !text.contains(cut) {
        return Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(text.len());
    for (i, part) in text.split_inclusive(cut).enumerate() {
        if i > 0 && starts_formula(part) {
            out.push('\'');
        }
        out.push_str(part);
    }
    Cow::Owned(out)
}

/// The fields of delimited text, row by row. CR, LF or both end a row outside quotes. A quote that
/// is not at the start of a field is an ordinary character, as spreadsheets read it.
pub fn read(
    text: &str,
    delimiter: Delimiter,
    limits: ReadLimits,
) -> Result<Vec<Vec<String>>, ModelError> {
    if text.len() > limits.bytes {
        return Err(ModelError::LimitExceeded {
            limit: "paste_bytes",
        });
    }
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut cells = 0;
    let mut rest = text;
    while !rest.is_empty() || !row.is_empty() {
        cells += 1;
        if cells > limits.cells {
            return Err(ModelError::LimitExceeded {
                limit: "paste_cells",
            });
        }
        let (field, after) = read_field(rest, delimiter);
        row.push(field);
        if let Some(next) = after.strip_prefix(delimiter.char()) {
            rest = next;
            continue;
        }
        rows.push(std::mem::take(&mut row));
        let next = after.strip_prefix("\r\n");
        rest = next.unwrap_or_else(|| after.strip_prefix(['\r', '\n']).unwrap_or(after));
    }
    Ok(rows)
}

/// One field and the text after it, which is empty or begins with what ended the field.
fn read_field(text: &str, delimiter: Delimiter) -> (String, &str) {
    let mut field = String::new();
    let mut rest = text;
    if let Some(mut inner) = text.strip_prefix('"') {
        loop {
            let Some(quote) = inner.find('"') else {
                // The closing quote is missing: the field goes on to the end.
                field.push_str(inner);
                return (field, "");
            };
            field.push_str(&inner[..quote]);
            inner = &inner[quote + 1..];
            match inner.strip_prefix('"') {
                Some(next) => {
                    field.push('"');
                    inner = next;
                }
                None => break,
            }
        }
        rest = inner;
    }
    let end = rest
        .find([delimiter.char(), '\r', '\n'])
        .unwrap_or(rest.len());
    field.push_str(&rest[..end]);
    (field, &rest[end..])
}

#[cfg(test)]
mod tests {
    use crate::model::base::ModelError;
    use crate::model::export::{Delimiter, Field, ReadLimits, WriteOptions, read, write};

    fn t(text: &str) -> Field {
        Field::Text(text.into())
    }

    #[test]
    fn dgr020_and_dgr021_fields_are_quoted_and_formulas_neutralized() {
        let rows = [
            vec![t("a,b"), t("say \"hi\""), t("two\nlines"), t(" space")],
            vec![
                t("=1+1"),
                t("-x"),
                Field::Plain("-12.50".into()),
                t("=\"a\""),
            ],
            vec![t("tab\there"), t("\tx"), t(""), t("plain")],
        ];
        let options = WriteOptions::default();
        assert_eq!(
            write(&rows, Delimiter::Csv, options),
            "\"a,b\",\"say \"\"hi\"\"\",\"two\nlines\",\" space\"\r\n\
             '=1+1,'-x,-12.50,\"'=\"\"a\"\"\"\r\n\
             tab\there,'\tx,,plain\r\n"
        );
        assert!(
            write(&rows, Delimiter::Tsv, options).ends_with("\"tab\there\"\t\"'\tx\"\t\tplain\r\n")
        );
    }

    #[test]
    fn dgr021_no_formula_appears_when_the_file_is_read_with_semicolons() {
        let csv = |text: &str| {
            write(
                &[vec![t("x"), t(text)]],
                Delimiter::Csv,
                WriteOptions::default(),
            )
        };
        assert_eq!(csv("a;=1+1"), "x,a;'=1+1\r\n");
        assert_eq!(csv("a;\"=1\""), "x,\"a;'\"\"=1\"\"\"\r\n");
        assert_eq!(csv("a\n@b\r\n +1"), "x,\"a\n'@b\r\n' +1\"\r\n");
        assert_eq!(csv("a; b; c"), "x,a; b; c\r\n");
        let off = WriteOptions {
            neutralize_formulas: false,
        };
        assert_eq!(write(&[vec![t("a;=1")]], Delimiter::Csv, off), "a;=1\r\n");
        // A table for the clipboard has tabs and stays as it is.
        let tsv = write(&[vec![t("a;=1")]], Delimiter::Tsv, WriteOptions::default());
        assert_eq!(tsv, "a;=1\r\n");
    }

    #[test]
    fn dgr021_a_formula_after_a_space_or_with_full_width_signs_is_neutralized() {
        for text in [
            " =1+1",
            "\u{a0}@x",
            "\"=1\"",
            "\u{200b}+1",
            "\n=1",
            "\"\tx",
            "＝1+1",
            " ＋1",
            "－x",
            "＠x",
        ] {
            for delimiter in [Delimiter::Csv, Delimiter::Tsv] {
                let line = write(&[vec![t(text)]], delimiter, WriteOptions::default());
                let line = line.trim_start_matches('"');
                assert!(line.starts_with('\''), "{text:?}: {line:?}");
            }
        }
        let same = |text: &str| write(&[vec![t(text)]], Delimiter::Tsv, WriteOptions::default());
        assert_eq!(same("a =1"), "a =1\r\n");
        assert_eq!(same("漢＝1"), "漢＝1\r\n");
        assert_eq!(same("a;＝1"), "a;＝1\r\n");
        let csv = write(&[vec![t("a;＝1")]], Delimiter::Csv, WriteOptions::default());
        assert_eq!(csv, "a;'＝1\r\n");
    }

    #[test]
    fn dgr023_every_short_text_reads_back() {
        let parts = ["", "a", "\"", ",", "\t", "\r", "\n", " ", "=", "é"];
        let options = WriteOptions {
            neutralize_formulas: false,
        };
        for a in parts {
            for b in parts {
                for c in parts {
                    let one = format!("{a}{b}{c}");
                    let two = format!("{c}{a}");
                    for rows in [
                        vec![vec![one.clone()]],
                        vec![vec![one.clone(), two.clone()], vec![two, one]],
                    ] {
                        let fields: Vec<Vec<Field>> = rows
                            .iter()
                            .map(|r| r.iter().map(|f| t(f)).collect())
                            .collect();
                        for delimiter in [Delimiter::Csv, Delimiter::Tsv] {
                            let text = write(&fields, delimiter, options);
                            assert_eq!(
                                read(&text, delimiter, ReadLimits::default()).unwrap(),
                                rows,
                                "{text:?}"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn dgr022_limits_apply_and_odd_text_is_read() {
        let limit = |bytes, cells| read("a,b\nc,d", Delimiter::Csv, ReadLimits { bytes, cells });
        assert_eq!(limit(7, 4).unwrap().len(), 2);
        assert_eq!(
            limit(6, 4),
            Err(ModelError::LimitExceeded {
                limit: "paste_bytes"
            })
        );
        assert_eq!(
            limit(7, 3),
            Err(ModelError::LimitExceeded {
                limit: "paste_cells"
            })
        );
        let csv = |text| read(text, Delimiter::Csv, ReadLimits::default()).unwrap();
        assert!(csv("").is_empty());
        assert_eq!(csv("a\rb\r\nc\n"), [["a"], ["b"], ["c"]]);
        assert_eq!(csv("a,"), [["a", ""]]);
        assert_eq!(csv("\n"), [[""]]);
        assert_eq!(csv("\"open"), [["open"]]);
        assert_eq!(csv("\"a\"b,c\"d"), [["ab", "c\"d"]]);
    }
}
