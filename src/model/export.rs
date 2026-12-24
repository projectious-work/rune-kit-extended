//! Module `model.export`: delimited text, written and read by the rules of RFC 4180
//! (`data-grid`).

use crate::model::base::ModelError;

/// What separates the fields.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
        Field::Text(text) => (text, text.starts_with(['=', '+', '-', '@', '\t', '\r'])),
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
    if quoted {
        out.push_str(&text.replace('"', "\"\""));
        out.push('"');
    } else {
        out.push_str(text);
    }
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
