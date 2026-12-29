//! Edits: typed text as a value, and copy and paste as tab-separated text.

use super::{CellValue, ColumnSpec, Decimal, Editor, Finite, RowSource};
use crate::model::base::{Id, ModelError};
use crate::model::export::{Delimiter, Field, ReadLimits, WriteOptions, read, write};
use crate::model::time::Date;

/// The proposal to change one cell. The host applies or ignores it.
#[derive(Clone, Debug, PartialEq)]
pub struct CellChange {
    /// The row.
    pub row: Id,
    /// The column.
    pub column: Id,
    /// The value that the user saw.
    pub before: CellValue,
    /// The value that the user wants.
    pub after: CellValue,
}

impl Editor {
    /// The value of a text in the form that [`CellValue`] writes. Empty text is a missing value;
    /// `None` is text that this editor cannot read.
    pub fn read(self, text: &str) -> Option<CellValue> {
        if text.is_empty() {
            return Some(CellValue::Missing);
        }
        if self == Editor::Text {
            return Some(CellValue::Text(text.into()));
        }
        let text = text.trim();
        match self {
            Editor::Text => None,
            Editor::Integer => text.parse().ok().map(CellValue::Integer),
            Editor::Decimal => Decimal::parse(text).map(CellValue::Decimal),
            Editor::Float => {
                let value = text.parse().ok().and_then(|v| Finite::new(v).ok());
                value.map(CellValue::Float)
            }
            Editor::Boolean => text.parse().ok().map(CellValue::Boolean),
            Editor::Date => Date::parse(text).map(CellValue::Date),
        }
    }
}

fn field(value: CellValue) -> Field {
    match value {
        CellValue::Text(text) => Field::Text(text),
        other => Field::Plain(other.to_string()),
    }
}

/// The cells of these rows and columns as tab-separated text without a header.
pub fn copy(
    source: &impl RowSource,
    rows: &[usize],
    columns: &[&Id],
    options: WriteOptions,
) -> String {
    let line = |&row: &usize| {
        columns
            .iter()
            .map(|id| field(source.value(row, id)))
            .collect()
    };
    let lines: Vec<Vec<Field>> = rows.iter().map(line).collect();
    write(&lines, Delimiter::Tsv, options)
}

/// Rows of these columns below a row with their titles, for a file.
pub fn table(
    source: &impl RowSource,
    rows: &[usize],
    columns: &[&ColumnSpec],
    delimiter: Delimiter,
    options: WriteOptions,
) -> String {
    let titles = columns
        .iter()
        .map(|c| Field::Text(c.title.clone()))
        .collect();
    let line = |&row: &usize| {
        columns
            .iter()
            .map(|c| field(source.value(row, &c.id)))
            .collect()
    };
    let lines: Vec<Vec<Field>> = std::iter::once(titles)
        .chain(rows.iter().map(line))
        .collect();
    write(&lines, delimiter, options)
}

/// The changes of a paste whose first cell is the first of `rows` and `columns`, which hold every row
/// and column from there on. The whole text fits and can be read, or there is an error and no
/// change. Cells that would stay the same are left out.
pub fn paste(
    source: &impl RowSource,
    rows: &[usize],
    columns: &[&ColumnSpec],
    text: &str,
    limits: ReadLimits,
) -> Result<Vec<CellChange>, ModelError> {
    let lines = lines_of(text, limits)?;
    let shape = [lines.len(), lines.first().map_or(0, Vec::len)];
    propose(source, rows, columns, &lines, shape)
}

/// The fields of pasted text, line by line; every line has the same number of them.
pub(super) fn lines_of(text: &str, limits: ReadLimits) -> Result<Vec<Vec<String>>, ModelError> {
    let lines = read(text, Delimiter::Tsv, limits)?;
    let width = lines.first().map_or(0, Vec::len);
    let even = lines.iter().all(|line| line.len() == width);
    even.then_some(lines).ok_or(ModelError::PasteShape)
}

/// The changes that put `lines` into the first `shape` of `rows` and `columns`, over and over where
/// the shape is larger than they are.
pub(super) fn propose(
    source: &impl RowSource,
    rows: &[usize],
    columns: &[&ColumnSpec],
    lines: &[Vec<String>],
    shape: [usize; 2],
) -> Result<Vec<CellChange>, ModelError> {
    let [height, width] = shape;
    let targets = columns.get(..width).zip(rows.get(..height));
    let (targets, rows) = targets.ok_or(ModelError::PasteShape)?;
    let editors: Option<Vec<Editor>> = targets.iter().map(|c| c.editor).collect();
    // A column that cannot be edited is no target.
    let editors = editors.ok_or(ModelError::PasteShape)?;
    let mut out = Vec::new();
    for (y, &row) in rows.iter().enumerate() {
        let line = &lines[y % lines.len()];
        for x in 0..width {
            let index = y * width + x;
            let after = editors[x]
                .read(&line[x % line.len()])
                .ok_or(ModelError::InvalidNumber { index })?;
            let column = &targets[x].id;
            let before = source.value(row, column);
            if before != after {
                out.push(CellChange {
                    row: source.id(row).clone(),
                    column: column.clone(),
                    before,
                    after,
                });
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Rows(Vec<Id>);

    impl RowSource for Rows {
        fn len(&self) -> usize {
            self.0.len()
        }
        fn id(&self, row: usize) -> &Id {
            &self.0[row]
        }
        fn value(&self, row: usize, column: &Id) -> CellValue {
            match column.as_str() {
                "name" => CellValue::Text(format!("=n{row}")),
                "count" => i64::try_from(row).map_or(CellValue::Missing, CellValue::Integer),
                _ => CellValue::Missing,
            }
        }
    }

    fn column(id: &str, editor: Option<Editor>) -> ColumnSpec {
        ColumnSpec {
            id: Id::new(id),
            title: id.into(),
            width: 80.0,
            editor,
            aggregate: None,
        }
    }

    fn try_paste(text: &str) -> Result<Vec<CellChange>, ModelError> {
        let rows = Rows(["a", "b", "c"].map(Id::new).into());
        let all = [
            column("name", Some(Editor::Text)),
            column("count", Some(Editor::Integer)),
            column("fixed", None),
        ];
        let columns: Vec<_> = all.iter().collect();
        // The cursor is in the second row.
        paste(&rows, &[1, 2], &columns, text, ReadLimits::default())
    }

    #[test]
    fn dgr033_a_paste_is_one_list_of_changes() {
        let changes = try_paste("x\t1\r\ny\t\r\n").unwrap();
        let seen: Vec<_> = changes
            .iter()
            .map(|c| format!("{}.{} {}>{}", c.row, c.column, c.before, c.after))
            .collect();
        // The count of row b is 1 already.
        assert_eq!(seen, ["b.name =n1>x", "c.name =n2>y", "c.count 2>"]);
        assert_eq!(try_paste(""), Ok(vec![]));
    }

    #[test]
    fn dgr034_a_paste_that_does_not_fit_changes_nothing() {
        for text in ["a\nb\nc", "a\t1\tz", "a\t1\nb", "a\t1\tz\tz"] {
            assert_eq!(try_paste(text), Err(ModelError::PasteShape), "{text:?}");
        }
        let error = try_paste("a\t1\nb\tsecret").unwrap_err();
        assert_eq!(error, ModelError::InvalidNumber { index: 3 });
        assert!(!format!("{error} {error:?}").contains("secret"));
    }

    #[test]
    fn dgr021_copied_formulas_are_neutralized_unless_the_host_turns_it_off() {
        let rows = Rows(["a", "b"].map(Id::new).into());
        let ids = [Id::new("name"), Id::new("count")];
        let columns: Vec<_> = ids.iter().collect();
        let text = |neutralize_formulas| {
            copy(
                &rows,
                &[1, 0],
                &columns,
                WriteOptions {
                    neutralize_formulas,
                },
            )
        };
        assert_eq!(text(true), "'=n1\t1\r\n'=n0\t0\r\n");
        assert_eq!(text(false), "=n1\t1\r\n=n0\t0\r\n");
    }

    #[test]
    fn dgr033_editors_read_what_values_write() {
        let good = [
            (Editor::Text, " a "),
            (Editor::Integer, "-5"),
            (Editor::Decimal, "12.50"),
            (Editor::Float, "1e-7"),
            (Editor::Boolean, "true"),
            (Editor::Date, "2026-12-23"),
        ];
        for (editor, text) in good {
            assert_eq!(editor.read(text).unwrap().to_string(), text);
            assert_eq!(editor.read(""), Some(CellValue::Missing));
        }
        let bad = [
            (Editor::Integer, "1.5"),
            (Editor::Integer, "99999999999999999999"),
            (Editor::Decimal, "1,5"),
            (Editor::Float, "NaN"),
            (Editor::Float, "inf"),
            (Editor::Boolean, "yes"),
            (Editor::Date, "23.12.2026"),
        ];
        for (editor, text) in bad {
            assert_eq!(editor.read(text), None, "{text}");
        }
    }
}
