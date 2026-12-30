//! Cells as text with tabs between them, as spreadsheets put them on the clipboard.

use super::{COLUMNS, ROWS, TEXTS, limit};
use crate::model::base::ModelError;

/// Reads the cells that a spreadsheet such as Excel or Google Sheets put on the clipboard: a tab between
/// cells, a line break between rows, and quotes around cells that hold one of them.
///
/// # Errors
///
/// More than 1,000,000 bytes, 500 rows or 50 columns.
pub fn cells_from_text(text: &str) -> Result<Vec<Vec<String>>, ModelError> {
    if text.len() > TEXTS {
        return Err(limit());
    }
    let mut rows = vec![vec![String::new()]];
    let mut rest = text.chars().peekable();
    // Whether a cell begins here, in which alone a quote opens.
    let mut fresh = true;
    while let Some(letter) = rest.next() {
        let row = match rows.last_mut() {
            Some(row) if rows_fit(row) => row,
            _ => return Err(limit()),
        };
        match letter {
            '"' if fresh => {
                let (cell, after) = quoted(rest.clone());
                // A quote that nothing closes is a letter as others are.
                match cell {
                    Some(cell) => {
                        rest = after;
                        put(row, &cell);
                    }
                    None => put(row, "\""),
                }
                fresh = false;
            }
            '\t' => {
                row.push(String::new());
                fresh = true;
            }
            '\r' | '\n' => {
                if letter == '\r' && rest.peek() == Some(&'\n') {
                    rest.next();
                }
                // The break after the last row begins no other one.
                if rest.peek().is_some() {
                    rows.push(vec![String::new()]);
                }
                fresh = true;
            }
            other => {
                if let Some(cell) = row.last_mut() {
                    cell.push(other);
                }
                fresh = false;
            }
        }
        if rows.len() > ROWS {
            return Err(limit());
        }
    }
    if rows.last().is_some_and(|row| !rows_fit(row)) {
        return Err(limit());
    }
    Ok(rows)
}

fn rows_fit(row: &[String]) -> bool {
    row.len() <= COLUMNS
}

fn put(row: &mut [String], text: &str) {
    if let Some(cell) = row.last_mut() {
        cell.push_str(text);
    }
}

type Letters<'a> = std::iter::Peekable<std::str::Chars<'a>>;

/// The text up to the quote that closes it, and what follows.
fn quoted(mut rest: Letters<'_>) -> (Option<String>, Letters<'_>) {
    let mut out = String::new();
    while let Some(letter) = rest.next() {
        match letter {
            '"' if rest.peek() == Some(&'"') => {
                rest.next();
                out.push('"');
            }
            '"' => {
                // Only a cell that ends here was quoted; `"a" b` is a text with quotes.
                let ends = matches!(rest.peek(), None | Some('\t' | '\r' | '\n'));
                return (ends.then_some(out), rest);
            }
            '\r' => {
                if rest.peek() == Some(&'\n') {
                    rest.next();
                }
                out.push('\n');
            }
            other => out.push(other),
        }
    }
    (None, rest)
}

/// Writes cells for the clipboard, so that a spreadsheet reads them as cells.
///
/// Texts go out as they are. A spreadsheet reads one that begins with `=` as a formula, as it does when
/// its user types it.
pub fn cells_to_text(rows: &[Vec<&str>]) -> String {
    let cell = |text: &&str| {
        if text.contains(['\t', '\n', '\r']) || text.starts_with('"') {
            format!("\"{}\"", text.replace('"', "\"\""))
        } else {
            (*text).to_owned()
        }
    };
    let row = |row: &Vec<&str>| row.iter().map(cell).collect::<Vec<_>>().join("\t");
    rows.iter().map(row).collect::<Vec<_>>().join("\n")
}
