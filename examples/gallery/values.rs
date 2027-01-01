//! What the tables of values beside the charts share (`edit-beside@v1`): their columns, their rows and
//! the words that say why nothing can be drawn from them. A page turns its table into a chart; what it
//! refuses leaves the chart as it is.

use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::chart::ChartSpec;
use rune_kit_extended::model::grid::{CellValue, ColumnSpec, Editor, EntryTable};
use rune_kit_extended::model::time::Date;
use rune_kit_extended::view::charts::ChartState;
use rune_kit_extended::view::grid::EntryState;

/// The length of a day on a time axis, which counts milliseconds.
pub const DAY_MS: f64 = 86_400_000.0;

/// A column that the user fills.
pub fn column(id: &str, title: &str, width: f32, editor: Editor) -> ColumnSpec {
    ColumnSpec {
        id: Id::new(id),
        title: title.into(),
        width,
        editor: Some(editor),
        aggregate: None,
    }
}

/// A computed number as an exact one, as if the user had typed it.
pub fn number(value: f64) -> CellValue {
    Editor::Decimal
        .read(&value.to_string())
        .unwrap_or(CellValue::Missing)
}

/// A cell for what may be missing.
pub fn cell<T>(value: Option<T>, of: impl Fn(T) -> CellValue) -> CellValue {
    value.map_or(CellValue::Missing, of)
}

/// The state of a table with these values.
pub fn table(
    key: &str,
    columns: Vec<ColumnSpec>,
    rows: Vec<Vec<CellValue>>,
) -> Result<EntryState, ModelError> {
    Ok(EntryState::new(key, EntryTable::new(columns, rows)?))
}

/// A row of a table in which something stands.
#[derive(Clone, Copy)]
pub struct Row<'a> {
    at: usize,
    cells: &'a [CellValue],
}

/// The rows of a table without the empty ones, so that a new row waits for its values.
pub fn rows(table: &EntryTable) -> impl Iterator<Item = Row<'_>> {
    let rows = table.rows().enumerate();
    rows.map(|(at, cells)| Row { at, cells })
        .filter(|row| row.cells.iter().any(|cell| !cell.is_missing()))
}

impl<'a> Row<'a> {
    pub fn text(self, column: usize) -> Option<&'a str> {
        match self.cells.get(column)? {
            CellValue::Text(text) => Some(text),
            _ => None,
        }
    }

    pub fn number(self, column: usize) -> Option<f64> {
        self.cells.get(column)?.number()
    }

    pub fn date(self, column: usize) -> Option<Date> {
        match self.cells.get(column)? {
            CellValue::Date(date) => Some(*date),
            _ => None,
        }
    }

    pub fn is_true(self, column: usize) -> bool {
        self.cells.get(column) == Some(&CellValue::Boolean(true))
    }

    /// Words about this row. The user may have sorted the table, so they name what stands in its first
    /// column.
    pub fn fault(self, words: &str) -> String {
        match self.cells.first() {
            Some(CellValue::Date(date)) => format!("{}: {words}", written(*date)),
            Some(first) if !first.is_missing() => {
                format!("{}: {words}", short(&first.to_string()))
            }
            _ => format!("Row {}: {words}", self.at + 1),
        }
    }

    /// The value, or that this row needs it.
    pub fn needs<T>(self, value: Option<T>, what: &str) -> Result<T, String> {
        value.ok_or_else(|| self.fault(&format!("{what} is missing")))
    }
}

/// A day as the table writes it.
fn written(date: Date) -> String {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let month = usize::try_from(date.month() - 1).ok();
    let month = month.and_then(|at| MONTHS.get(at)).unwrap_or(&"");
    format!("{} {month} {}", date.day(), date.year())
}

/// The most letters of a name in a sentence.
const NAME: usize = 24;

/// A name that someone pasted may be of any length.
pub fn short(name: &str) -> String {
    let mut letters = name.chars();
    let mut short: String = letters.by_ref().take(NAME).collect();
    if letters.next().is_some() {
        short.push('…');
    }
    short
}

/// Rows in the order of their place on the axis, whatever their order in the table. No place comes twice.
pub fn ordered<T>(mut rows: Vec<(f64, Row, T)>, what: &str) -> Result<Vec<(f64, T)>, String> {
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    if let Some(pair) = rows.windows(2).find(|pair| pair[0].0 == pair[1].0) {
        return Err(pair[1].1.fault(&format!("This {what} is there twice")));
    }
    Ok(rows.into_iter().map(|(at, _, value)| (at, value)).collect())
}

/// The names of rows, of which none comes twice.
pub fn different<'a>(rows: impl IntoIterator<Item = Row<'a>>) -> Result<(), String> {
    let mut seen = std::collections::HashSet::new();
    for row in rows {
        if !seen.insert(row.text(0)) {
            return Err(row.fault("This name is there twice"));
        }
    }
    Ok(())
}

/// Why a chart refuses values that the table takes.
pub fn refused(error: &ModelError) -> String {
    match error {
        ModelError::LimitExceeded { .. } => "These are more values than the chart can show",
        ModelError::DuplicateId { .. } => "Each name can be there only once",
        _ => "These values are too far apart for one chart",
    }
    .into()
}

/// Draws the values, or says why they make no chart. The axis follows them unless the user looks at a part.
pub fn draw(chart: &mut ChartState, spec: Result<ChartSpec, String>) -> Option<String> {
    let whole = chart.shows_all();
    let drawn = spec.and_then(|spec| chart.set_spec(spec).map_err(|e| refused(&e)));
    if drawn.is_ok() && whole {
        chart.reset_viewport();
    }
    drawn.err()
}
