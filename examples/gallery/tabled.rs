//! The tables of values beside the charts of the pages from `shares` to `maps`: which ones there are,
//! how their rows are read, and what a page says where they make no chart (`edit-beside@v1`).

use std::collections::BTreeMap;

use rune::{El, Tx};
use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::chart::{ChartSpec, Mark, Series};
use rune_kit_extended::model::grid::{CellValue, ColumnSpec, Editor, EntryTable};
use rune_kit_extended::model::plot::Sample;
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts::{ChartState, ValueMove};
use rune_kit_extended::view::grid::{EntryEditor, EntryState};

use super::values::{self, DAY_MS, Order, Row};
use super::{Gallery, compare, layout, maps, shares, special, spreadsheet, trends};

/// The width of a column of names, of one of short names and of one of numbers.
const NAMES: f32 = 124.0;
const SHORT: f32 = 100.0;
const NUMBERS: f32 = 72.0;
/// The room of a letter of a title, of what stands beside it, and the most that a title gets.
const LETTER: f32 = 8.0;
const EDGES: f32 = 28.0;
const WIDEST: f32 = 180.0;

/// Why the rows make no chart, in words for the user.
#[derive(Debug)]
pub struct Wrong(pub String);

pub type Made<T> = Result<T, Wrong>;

impl From<&str> for Wrong {
    fn from(words: &str) -> Wrong {
        Wrong(words.into())
    }
}

impl From<String> for Wrong {
    fn from(words: String) -> Wrong {
        Wrong(words)
    }
}

impl From<ModelError> for Wrong {
    fn from(error: ModelError) -> Wrong {
        Wrong(match error {
            ModelError::DuplicateId { id } if id.as_str().is_empty() => {
                "Two rows have no name".into()
            }
            ModelError::DuplicateId { id } => format!("{} is there twice", quoted(id.as_str())),
            ModelError::UnknownId { id } => {
                format!("{} has no row of its own", quoted(id.as_str()))
            }
            ModelError::NonFinite { .. } | ModelError::Overflow => {
                "A value is too large for the chart".into()
            }
            ModelError::ParentCycle { .. } | ModelError::DependencyCycle { .. } => {
                "The rows lead back to themselves in a circle".into()
            }
            ModelError::InvalidCandle { .. } => {
                "Each close must lie between the lowest and the highest price of its day".into()
            }
            other => values::refused(&other),
        })
    }
}

/// A name in quotes, cut where it is long.
pub fn quoted(name: &str) -> String {
    format!("“{}”", values::short(name))
}

/// A table as it is first shown.
pub struct First {
    pub columns: Vec<ColumnSpec>,
    pub rows: Vec<Vec<String>>,
}

/// The cells of a row, each as it would be typed.
macro_rules! cells {
    ($($cell:expr),+ $(,)?) => { vec![$($cell.to_string()),+] };
}
pub(super) use cells;

/// A number as it would be typed, or nothing.
pub fn typed(value: Option<f64>) -> String {
    value.map_or_else(String::new, |v| (v + 0.0).to_string())
}

/// Rows with a name and its numbers.
pub fn named(rows: &[(&str, &[f64])]) -> Vec<Vec<String>> {
    let row = |(name, values): &(&str, &[f64])| {
        let values = values.iter().map(f64::to_string);
        std::iter::once((*name).to_owned()).chain(values).collect()
    };
    rows.iter().map(row).collect()
}

fn column(title: &str, width: f32, editor: Editor) -> ColumnSpec {
    let long = title.chars().count() as f32 * LETTER + EDGES;
    values::column(title, title, width.max(long.min(WIDEST)), editor)
}

/// A column for names.
pub fn names(title: &str) -> ColumnSpec {
    column(title, NAMES, Editor::Text)
}

/// A column for short names.
pub fn short(title: &str) -> ColumnSpec {
    column(title, SHORT, Editor::Text)
}

/// A column for days.
pub fn dates(title: &str) -> ColumnSpec {
    column(title, SHORT, Editor::Date)
}

/// A column for numbers.
pub fn numbers(title: &str) -> ColumnSpec {
    column(title, NUMBERS, Editor::Decimal)
}

/// This column and one for numbers under each title.
pub fn with(first: ColumnSpec, titles: &[&str]) -> Vec<ColumnSpec> {
    let numbers = titles.iter().map(|title| numbers(title));
    std::iter::once(first).chain(numbers).collect()
}

/// The rows of a table in which something stands.
#[derive(Clone)]
pub struct Read<'t> {
    columns: &'t [ColumnSpec],
    rows: Vec<Row<'t>>,
}

impl<'t> Read<'t> {
    pub fn of(table: &'t EntryTable) -> Read<'t> {
        Read {
            columns: table.columns(),
            rows: values::rows(table).collect(),
        }
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn rows(&self) -> impl Iterator<Item = Row<'t>> + '_ {
        self.rows.iter().copied()
    }

    /// The titles of the columns from this place on.
    pub fn titles(&self, from: usize) -> impl Iterator<Item = &'t str> + use<'t> {
        self.columns[from..].iter().map(|c| c.title.as_str())
    }

    /// The names in a column.
    pub fn names(&self, at: usize) -> Vec<String> {
        self.rows().map(|row| name(row, at).to_owned()).collect()
    }

    /// The numbers in a column.
    pub fn numbers(&self, at: usize) -> Vec<Option<f64>> {
        self.rows().map(|row| row.number(at)).collect()
    }

    /// The number of a cell that must have one.
    pub fn need(&self, row: Row<'t>, at: usize) -> Made<f64> {
        let title = self.columns.get(at).map_or("", |c| c.title.as_str());
        Ok(row.needs(row.number(at), title)?)
    }

    /// The number or the time of the day in a cell that must have one.
    pub fn place(&self, row: Row<'t>, at: usize) -> Made<f64> {
        match row.date(at) {
            Some(day) => Ok(day.day_number() as f64 * DAY_MS),
            None => self.need(row, at),
        }
    }

    /// The places in a column of numbers or days; each row has one.
    pub fn places(&self, at: usize) -> Made<Vec<f64>> {
        self.rows().map(|row| self.place(row, at)).collect()
    }

    /// The rows by their place in this column, from the smallest on, so that a new row can stand
    /// anywhere.
    pub fn sorted(mut self, at: usize) -> Made<Read<'t>> {
        let places = self.places(at)?;
        let rows = places.into_iter().zip(&self.rows);
        let rows = rows.map(|(place, row)| (place, *row, *row)).collect();
        let rows = values::ordered(rows, "value")?;
        self.rows = rows.into_iter().map(|(_, row)| row).collect();
        Ok(self)
    }

    /// The names of a column, each once and in the order of the rows, and which of them each row has.
    pub fn groups(&self, at: usize) -> (Vec<String>, Vec<usize>) {
        let mut names: Vec<String> = Vec::new();
        let mut places = BTreeMap::new();
        let of = self.rows().map(|row| {
            let name = name(row, at);
            *places.entry(name).or_insert_with(|| {
                names.push(name.to_owned());
                names.len() - 1
            })
        });
        let of = of.collect();
        (names, of)
    }

    /// The values of the column `at` for a chart whose rows are categories.
    pub fn categories(&self, at: usize) -> Vec<Sample> {
        let values = (0..).zip(self.numbers(at));
        values.map(|(i, y)| Sample { x: f64::from(i), y }).collect()
    }

    /// The values of the column `at` along the places of the first one.
    pub fn along(&self, at: usize) -> Made<Vec<Sample>> {
        let samples = self.places(0)?.into_iter().zip(self.numbers(at));
        Ok(samples.map(|(x, y)| Sample { x, y }).collect())
    }
}

/// The text in a column without the spaces around it; empty where there is none.
pub fn name(row: Row<'_>, at: usize) -> &str {
    row.text(at).unwrap_or_default().trim()
}

/// A table: its name, its first rows, and what draws it anew.
pub struct Table {
    pub id: &'static str,
    /// The columns and rows as the page first shows them. `None` would be a mistake in this folder.
    pub first: fn(&'static str) -> Option<First>,
    pub draw: fn(&mut Gallery, &'static str, &Read<'_>) -> Made<()>,
}

/// All of them, by page.
fn all() -> impl Iterator<Item = &'static Table> {
    let pages: [&'static [Table]; 6] = [
        &shares::TABLES,
        &special::TABLES,
        &compare::TABLES,
        &trends::TABLES,
        &spreadsheet::TABLES,
        &maps::TABLES,
    ];
    pages.into_iter().flatten()
}

/// The values of the tables, which the user can change.
#[derive(Default)]
pub struct Tabled(BTreeMap<&'static str, (&'static Table, EntryState)>);

impl Tabled {
    pub fn new() -> Tabled {
        let made = all().filter_map(|table| {
            let First { columns, rows } = (table.first)(table.id)?;
            let rows: Vec<Vec<&str>> = rows
                .iter()
                .map(|row| row.iter().map(String::as_str).collect())
                .collect();
            let rows: Vec<&[&str]> = rows.iter().map(Vec::as_slice).collect();
            let values = EntryTable::read(columns, &rows).ok()?;
            let key = format!("{}-values", table.id);
            Some((table.id, (table, EntryState::new(key, values))))
        });
        Tabled(made.collect())
    }

    /// The rows of a table as they are now.
    pub fn read(&self, id: &str) -> Option<Read<'_>> {
        self.0.get(id).map(|(_, state)| Read::of(state.table()))
    }

    /// Takes back what was wrong with a table, because a change of another one put it right.
    pub fn settle(&mut self, id: &str) {
        if let Some((_, state)) = self.0.get_mut(id) {
            state.set_mistake(None);
        }
    }
}

fn state<'g>(g: &'g Gallery, id: &str) -> &'g EntryState {
    let found = g.tabled.0.get(id);
    &found.unwrap_or_else(|| unreachable!("{id}")).1
}

fn state_mut<'g>(g: &'g mut Gallery, id: &str) -> &'g mut EntryState {
    let found = g.tabled.0.get_mut(id);
    &mut found.unwrap_or_else(|| unreachable!("{id}")).1
}

/// Draws the values as they are, or says why they make no chart. The last chart stays then.
pub fn redraw(g: &mut Gallery, id: &'static str) {
    // The page has the other tables while it reads this one.
    let Some((table, mut values)) = g.tabled.0.remove(id) else {
        return;
    };
    let drawn = (table.draw)(g, id, &Read::of(values.table()));
    values.set_mistake(drawn.err().map(|wrong| wrong.0));
    g.tabled.0.insert(id, (table, values));
}

fn editor(id: &'static str) -> EntryEditor<Gallery> {
    EntryEditor::new(
        "Values",
        move |g: &Gallery| state(g, id),
        move |g: &mut Gallery| state_mut(g, id),
        move |g: &mut Gallery, _: &mut Tx| redraw(g, id),
    )
}

/// The table with this name.
pub fn table(g: &Gallery, k: &Kit, id: &'static str) -> El {
    editor(id).build(g, k)
}

/// A chart with its table.
pub fn beside(g: &Gallery, k: &Kit, id: &'static str, chart: El) -> El {
    if !g.tabled.0.contains_key(id) {
        return chart;
    }
    layout::with_values(k, chart, table(g, k, id))
}

/// A chart whose values the user moves, with its table. The chart hands each of them to [`moved`] or
/// [`put`].
pub fn movable(g: &Gallery, k: &Kit, id: &'static str, chart: El) -> El {
    beside(g, k, id, moving(k, id, values::MOVES, chart))
}

/// The same without the table.
pub fn moving(k: &Kit, id: &'static str, hint: &'static str, chart: El) -> El {
    values::movable(k, chart, hint, move |g, back| {
        if g.tabled.0.contains_key(id) && values::step(state_mut(g, id), back) {
            redraw(g, id);
        }
    })
}

/// Writes a value that the user moved in a chart into the table, as one step, and draws it. `name` is
/// that of the series in the table.
pub fn moved(g: &mut Gallery, id: &'static str, order: Order, name: &str, moved: &ValueMove) {
    if let Some(cells) = values::cells_of(state(g, id).table(), order, name, moved) {
        put(g, id, &cells);
    }
}

/// Writes into the cells of these rows and columns, as one step, and draws the table.
pub fn put(g: &mut Gallery, id: &'static str, cells: &[(usize, usize, CellValue)]) {
    if values::write(state_mut(g, id), cells) {
        redraw(g, id);
    }
}

/// Hands a paste of the window to the table that has the focus.
pub fn paste(g: &mut Gallery, text: &str, tx: &mut Tx) {
    for table in all() {
        if g.tabled.0.contains_key(table.id) && editor(table.id).take_paste(g, text, tx) {
            return;
        }
    }
}

/// Shows other values in a chart. The axes follow them unless the user looks at a part of them.
pub fn show(chart: &mut ChartState, spec: ChartSpec) -> Made<()> {
    values::draw(chart, Ok(spec)).map_or(Ok(()), |words| Err(words.into()))
}

/// A series whose title is its identity too.
pub fn series(title: &str, mark: Mark, samples: Vec<Sample>) -> Series {
    Series::new(Id::new(title), title, mark, samples)
}
