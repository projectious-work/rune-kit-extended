//! The sparklines with the table of their values (`edit-beside@v1`).

use rune::{El, Tx, col, row, text};
use rune_kit_extended::model::base::ModelError;
use rune_kit_extended::model::chart::Mark;
use rune_kit_extended::model::export::{Sheet, SheetCell, SheetColumn};
use rune_kit_extended::model::grid::{CellValue, Editor, EntryTable};
use rune_kit_extended::model::plot::Sample;
use rune_kit_extended::model::time::Zone;
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts::{Sparkline, SparklineData};
use rune_kit_extended::view::export::Exportable;
use rune_kit_extended::view::grid::{EntryEditor, EntryState};

use super::super::values::{cell, column, number, ordered, rows, table};
use super::super::{Gallery, export, layout, space};
use super::wave;

/// The sparklines: name, mark and the middle of their values.
const SPARKLINES: [(&str, Mark, f64); 4] = [
    ("Visits", Mark::Line, 60.0),
    ("Sign-ups", Mark::Area, 30.0),
    ("Tickets", Mark::Bars, 12.0),
    ("Response time", Mark::Step, 8.0),
];

/// The samples of the sparklines and their table. The gallery keeps them in its state, as a host does:
/// what a sparkline reads from a [`SparklineData`] stays with it, so its samples are read once and not
/// on every build.
pub struct Sparklines {
    values: Option<EntryState>,
    lines: [SparklineData; 4],
    days: Vec<Day>,
}

/// A day with the value of each sparkline.
type Day = (f64, [Option<f64>; 4]);

fn days(values: &EntryTable) -> Result<Vec<Day>, String> {
    let mut days = Vec::new();
    for row in rows(values) {
        let day = row.needs(row.number(0), "The day")?;
        days.push((day, row, [1, 2, 3, 4].map(|at| row.number(at))));
    }
    ordered(days, "day")
}

fn spark_values() -> Result<EntryState, ModelError> {
    let mut columns = vec![column("day", "Day", 60.0, Editor::Integer)];
    columns.extend(SPARKLINES.map(|(name, ..)| {
        let width = if name.len() > 8 { 112.0 } else { 76.0 };
        column(name, name, width, Editor::Decimal)
    }));
    let value = |i: u32, base: f64| (i != 11).then(|| wave(i * 9, base, base / 2.0));
    let row = |i: u32| {
        let day = CellValue::Integer(i64::from(i) + 1);
        let values = SPARKLINES.map(|(_, _, base)| cell(value(i, base), number));
        std::iter::once(day).chain(values).collect()
    };
    table("sparklines-values", columns, (0..30).map(row).collect())
}

/// The sparklines as the page first shows them.
pub fn sparkline_data() -> Sparklines {
    let mut sparklines = Sparklines {
        values: spark_values().ok(),
        lines: SPARKLINES.map(|_| SparklineData::new(Vec::new())),
        days: Vec::new(),
    };
    sparklines.draw();
    sparklines
}

impl Sparklines {
    /// Draws the values, or says why they make no lines.
    fn draw(&mut self) {
        let Some(values) = &mut self.values else {
            return;
        };
        let mistake = match days(values.table()) {
            Ok(days) => {
                let sample = |at: usize| move |&(x, y): &Day| Sample { x, y: y[at] };
                let line = |at| days.iter().map(sample(at)).collect::<Vec<_>>();
                self.lines = [0, 1, 2, 3].map(|at| SparklineData::new(line(at)));
                self.days = days;
                None
            }
            Err(mistake) => Some(mistake),
        };
        values.set_mistake(mistake);
    }
}

/// The sparklines have no state of their own, so the page says what their files hold.
impl Exportable for Sparklines {
    fn export_name(&self, _: &Kit) -> String {
        "The last 30 days".into()
    }

    fn export_sheet(&self, _: &Zone, _: &Kit) -> Option<Sheet> {
        let column = |title: &str| SheetColumn {
            title: title.into(),
            width: 16.0,
        };
        let names = SPARKLINES.iter().map(|(name, ..)| column(name));
        let value = |y: Option<f64>| y.map_or(SheetCell::Empty, SheetCell::Float);
        let row = |(day, values): &Day| {
            // The editor of the column takes only whole numbers.
            let day = SheetCell::Integer(*day as i64);
            std::iter::once(day).chain(values.map(value)).collect()
        };
        Some(Sheet {
            name: "Sparklines".into(),
            columns: std::iter::once(column("Day")).chain(names).collect(),
            rows: self.days.iter().map(row).collect(),
        })
    }
}

fn values(g: &Gallery) -> &EntryState {
    let values = g.sparklines.values.as_ref();
    values.unwrap_or_else(|| unreachable!())
}

/// The table. The page asks only while it is there.
fn editor() -> EntryEditor<Gallery> {
    EntryEditor::new(
        "Values",
        values,
        |g: &mut Gallery| {
            let values = g.sparklines.values.as_mut();
            values.unwrap_or_else(|| unreachable!())
        },
        |g: &mut Gallery, _| g.sparklines.draw(),
    )
}

/// Hands a paste of the window to the table.
pub fn paste(g: &mut Gallery, text: &str, tx: &mut Tx) {
    if g.sparklines.values.is_some() {
        editor().take_paste(g, text, tx);
    }
}

/// The sparklines in a row, with their table.
pub fn sparklines(state: &Gallery, k: &Kit) -> El {
    let entries = SPARKLINES.iter().zip(&state.sparklines.lines);
    let entries = entries.map(|(&(name, mark, _), data)| {
        // A clone shares the samples and what was read from them.
        let line = Sparkline::new(name, data.clone())
            .mark(mark)
            .mark_last(true)
            .build(k);
        col()
            .w(180.0)
            .gap(space::of(k).control)
            .child(
                text(name)
                    .selectable(true)
                    .selection_color(k.selection())
                    .font(k.ty.small)
                    .color(k.c.text_muted),
            )
            .child(col().h(40.0).self_stretch().child(line))
    });
    let lines = row()
        .flex_wrap()
        .self_stretch()
        .gap(space::of(k).group)
        .children(entries.collect::<Vec<_>>());
    let lines = col().self_stretch().child(lines);
    let lines = export::on(state, k, "sparklines", |g| &*g.sparklines, lines);
    if state.sparklines.values.is_none() {
        return lines;
    }
    layout::with_values(k, lines, editor().build(state, k))
}
