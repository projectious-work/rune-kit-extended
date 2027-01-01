//! What the tables of values beside the charts share (`edit-beside@v1`): their columns, their rows and
//! the words that say why nothing can be drawn from them. A page turns its table into a chart; what it
//! refuses leaves the chart as it is.

use rune::{El, KeyEvent, Tx, col};
use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::chart::ChartSpec;
use rune_kit_extended::model::grid::{
    CellChange, CellValue, ColumnSpec, Editor, EntryTable, RowSource,
};
use rune_kit_extended::model::time::Date;
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts::{ChartState, ValueMove};
use rune_kit_extended::view::grid::EntryState;

use super::patterns::words;
use super::{Gallery, space};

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
    /// Its place in the table, among the empty rows too.
    pub fn place(self) -> usize {
        self.at
    }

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

/// How the values of a chart lie in its table, so that one that the user moved finds its cell.
#[derive(Clone, Copy)]
pub enum Order {
    /// A column for each series, and the rows in the order of the table.
    Listed,
    /// The same with the rows in the order of their first column.
    Sorted,
    /// A row for each value, with the name of its series, its place and its height.
    Grouped,
}

/// The cells of a value that the user moved (`value-dragging@v1`) and what shall stand there. `name` is
/// that of the series in the table.
pub fn cells_of(
    table: &EntryTable,
    order: Order,
    name: &str,
    moved: &ValueMove,
) -> Option<Vec<(usize, usize, CellValue)>> {
    let named = |row: &Row<'_>| row.text(0).unwrap_or_default().trim() == name.trim();
    let row = match order {
        Order::Listed => rows(table).nth(moved.index)?,
        Order::Grouped => rows(table).filter(named).nth(moved.index)?,
        Order::Sorted => {
            let place = |row: Row<'_>| {
                let day = row.date(0).map(|day| day.day_number() as f64);
                day.or(row.number(0))
            };
            let mut all: Vec<_> = rows(table).filter_map(|r| Some((place(r)?, r))).collect();
            all.sort_by(|a, b| a.0.total_cmp(&b.0));
            all.get(moved.index)?.1
        }
    };
    let value = cell(moved.to.y, number);
    // The cell still has what the chart shows.
    let holds = |at: usize| row.number(at) == moved.from.y;
    if let Order::Grouped = order {
        if row.number(1) != Some(moved.from.x) || !holds(2) {
            return None;
        }
        let place = (row.at, 1, number(moved.to.x));
        return Some(vec![place, (row.at, 2, value)]);
    }
    let mut columns = table.columns().iter().skip(1);
    let at = 1 + columns.position(|c| c.id.as_str() == name || c.title == name)?;
    holds(at).then(|| vec![(row.at, at, value)])
}

/// Writes into cells as one step that the table takes back. Whether something is different now. While
/// the table has a mistake, the drawing shows other rows than the table, and nothing is written.
pub fn write(state: &mut EntryState, cells: &[(usize, usize, CellValue)]) -> bool {
    if state.mistake().is_some() {
        return false;
    }
    let table = state.table();
    let change = |(row, column, after): &(usize, usize, CellValue)| {
        let before = table.rows().nth(*row)?.get(*column)?.clone();
        Some(CellChange {
            row: table.id(*row).clone(),
            column: table.columns().get(*column)?.id.clone(),
            before,
            after: after.clone(),
        })
    };
    let changes: Vec<CellChange> = cells.iter().filter_map(change).collect();
    let mut done = false;
    state.change(|table| done = table.apply(&changes));
    done
}

/// What a page says below a chart whose values the user moves.
pub const MOVES: &str = "Drag a value to change it, or choose it and press Alt with an arrow key. \
    On a phone, tap it and pull its ring.";

/// A drawing whose values the user moves into a table: the words that say how, and the keys that take a
/// step back or do it again, as in the table itself. `step` does that, and `true` stands for back.
pub fn movable(
    k: &Kit,
    drawing: El,
    hint: &'static str,
    step: impl Fn(&mut Gallery, bool) + 'static,
) -> El {
    let drawing = drawing.on_key(move |g: &mut Gallery, event: &KeyEvent, _: &mut Tx| {
        let again = event.is_command('y') || (event.is_command('z') && event.mods.shift);
        let asked = !event.mods.alt && (again || event.is_command('z'));
        if asked {
            step(g, !again);
        }
        asked
    });
    col()
        .self_stretch()
        .gap(space::of(k).related)
        .child(drawing)
        .child(words(k, hint))
}

/// Takes back the last step of a table, or does it again. Whether there was one.
pub fn step(state: &mut EntryState, back: bool) -> bool {
    let mut done = false;
    state.change(|table| done = if back { table.undo() } else { table.redo() });
    done
}
