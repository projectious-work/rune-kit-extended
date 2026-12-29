//! A pivot as tab-separated text, with its headers (`PVT-026`).

use super::{Pivot, PivotAxis};
use crate::model::export::{Delimiter, Field, WriteOptions, write};
use crate::model::grid::CellValue;

/// The words that the text of a pivot needs from the user's language.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PivotWords {
    /// The header of the grand totals.
    pub total: String,
    /// The member of missing values.
    pub missing: String,
    /// The title of each measure, in their order.
    pub measures: Vec<String>,
}

impl PivotWords {
    fn member(&self, value: &CellValue) -> Field {
        match value {
            CellValue::Missing => Field::Text(self.missing.clone()),
            other => field(other),
        }
    }
}

fn field(value: &CellValue) -> Field {
    match value {
        CellValue::Text(text) => Field::Text(text.clone()),
        other => Field::Plain(other.to_string()),
    }
}

fn blank() -> Field {
    Field::Plain(String::new())
}

impl Pivot {
    /// The shown lines of both axes, as [`Pivot::lines`] gives them, with a header line for each
    /// column field and one for the measures, and a header column for each row field. A member is
    /// written where it begins; a combination without rows is an empty field.
    pub fn text(
        &self,
        rows: &[usize],
        columns: &[usize],
        words: &PivotWords,
        options: WriteOptions,
    ) -> String {
        let side = self.fields(PivotAxis::Rows).len().max(1);
        let measures = self.measures();
        let mut out: Vec<Vec<Field>> = Vec::new();
        for level in 1..=self.fields(PivotAxis::Columns).len() {
            let mut line: Vec<Field> = (0..side).map(|_| blank()).collect();
            for &column in columns {
                let node = self.node(PivotAxis::Columns, column);
                let title = match node {
                    Some(n) if n.depth == level => words.member(&n.value),
                    Some(n) if n.depth == 0 && level == 1 => Field::Text(words.total.clone()),
                    _ => blank(),
                };
                line.push(title);
                line.extend((1..measures).map(|_| blank()));
            }
            out.push(line);
        }
        let mut titles: Vec<Field> = (0..side).map(|_| blank()).collect();
        for _ in columns {
            titles.extend(words.measures.iter().map(|m| Field::Text(m.clone())));
        }
        out.push(titles);
        for &row in rows {
            let mut line: Vec<Field> = (0..side).map(|_| blank()).collect();
            if let Some(node) = self.node(PivotAxis::Rows, row) {
                if node.depth == 0 {
                    line[0] = Field::Text(words.total.clone());
                } else {
                    line[node.depth - 1] = words.member(&node.value);
                }
            }
            for &column in columns {
                line.extend(
                    (0..measures)
                        .map(|measure| self.value(row, column, measure).map_or_else(blank, field)),
                );
            }
            out.push(line);
        }
        write(&out, Delimiter::Tsv, options)
    }
}
