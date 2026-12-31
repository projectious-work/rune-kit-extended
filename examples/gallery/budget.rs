//! The page `budget`: blocks of cells to fill, copy and paste, colors and bars that follow the
//! values, titles above columns, pinned rows and a chart of the selected cells (`range-entry`,
//! `grid-formats`, `chart-from-cells`).

use rune::{El, Tx, col, row};
use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::chart::ChartSpec;
use rune_kit_extended::model::grid::{
    Aggregate, CellValue, ColumnSpec, ColumnView, Decimal, Direction, EditHistory, Editor, Filter,
    FormatRule, FormatStyle, Mark, ViewConfig,
};
use rune_kit_extended::rune_kit::{Button, ButtonVariant, Checkbox, Kit};
use rune_kit_extended::view::charts::{ChartState, ChartView};
use rune_kit_extended::view::grid::{
    ColumnGroup, ColumnManager, DataGrid, DataGridEvent, DataGridState, PINNED_ROWS,
};

use super::tables::{Row, Sheet, read, work};
use super::{Gallery, export, layout, phone, space, tables};

const COLUMNS: [&str; 8] = ["item", "before", "q1", "q2", "q3", "q4", "plan", "change"];
/// The columns of the plan that the user writes.
const QUARTERS: std::ops::Range<usize> = 2..6;
/// The height of the chart below the table.
const CHART: f32 = 260.0;
/// The most that a cell of the plan may hold, in thousands of euros.
const MOST: i64 = 1000;

/// Item, the year before and the four quarters, in thousands of euros.
#[rustfmt::skip] // One item to a line reads as the table it is.
const ITEMS: [[&str; 6]; 14] = [
    ["Salaries", "1840", "470", "470", "485", "485"],
    ["Social insurance", "386", "99", "99", "102", "102"],
    ["Training", "42", "8", "14", "14", "8"],
    ["Rent", "216", "54", "54", "54", "54"],
    ["Energy", "58", "21", "12", "10", "19"],
    ["Cleaning", "24", "6", "6", "6", "6"],
    ["Cloud services", "164", "48", "52", "", ""],
    ["Software licences", "92", "31", "18", "18", "31"],
    ["Computers", "75", "35", "10", "10", "10"],
    ["Travel", "61", "9", "15", "13", "12"],
    ["Advertising", "120", "25", "45", "30", "50"],
    ["Trade fairs", "88", "0", "34", "0", "38"],
    ["Insurance", "31", "32", "0", "0", "0"],
    ["Tax adviser", "27", "5", "12", "5", "6"],
];

/// The state of the page.
pub struct Budget {
    sheet: Sheet,
    grid: DataGridState,
    history: EditHistory,
    /// Which formats are shown: colors, bars and signs.
    looks: [bool; 3],
    /// The chart below the table, while it is open.
    chart: Option<ChartState>,
    said: String,
}

fn columns() -> Vec<ColumnSpec> {
    let column = |at: usize, title: &str, width: f32, editor| ColumnSpec {
        id: Id::new(COLUMNS[at]),
        title: title.into(),
        width,
        editor,
        aggregate: matches!(at, 1 | 6).then_some(Aggregate::Sum),
    };
    let quarter = |at, title| column(at, title, 62.0, Some(Editor::Decimal));
    vec![
        column(0, "Item", 135.0, Some(Editor::Text)),
        column(1, "Actual", 85.0, None),
        quarter(2, "Q1"),
        quarter(3, "Q2"),
        quarter(4, "Q3"),
        quarter(5, "Q4"),
        column(6, "Year", 66.0, None),
        column(7, "in %", 80.0, None),
    ]
}

/// The number of a cell, close enough for a share or a limit.
fn number(value: &CellValue) -> Option<f64> {
    value.exact()?.to_string().parse().ok()
}

/// The table has no formulas: the host works out what follows from an entry.
fn total(sheet: &mut Sheet) {
    for row in &mut sheet.rows {
        let quarters = row.cells[QUARTERS].iter().filter_map(CellValue::exact);
        let sum = quarters.fold(Decimal::parse("0"), |sum, v| sum?.checked_add(v).ok());
        row.cells[6] = sum.map_or(CellValue::Missing, CellValue::Decimal);
        let share = number(&row.cells[6]).zip(number(&row.cells[1]).filter(|v| *v > 0.0));
        row.cells[7] = share.map_or(CellValue::Missing, |(plan, before)| {
            let change = (plan / before - 1.0) * 100.0;
            read(Editor::Integer, &format!("{change:.0}"))
        });
    }
}

fn formats([colors, bars, signs]: [bool; 3]) -> Vec<FormatRule> {
    let rule = |on: bool, column: &str, style| {
        on.then(|| FormatRule {
            column: Id::new(column),
            style,
        })
    };
    let above = FormatStyle::Mark {
        when: Filter::AtLeast(CellValue::Integer(10)),
        mark: Mark::Attention,
        words: "Much more than before".into(),
    };
    let zero = Decimal::parse("0").map(CellValue::Decimal);
    let rules = [
        rule(bars, "before", FormatStyle::Bar),
        rule(colors, "change", FormatStyle::Scale { middle: zero }),
        rule(signs, "change", above),
    ];
    rules.into_iter().flatten().collect()
}

impl Budget {
    pub fn new() -> Option<Budget> {
        let row = |(at, item): (usize, &[&str; 6])| {
            let mut cells = vec![read(Editor::Text, item[0])];
            cells.extend(item[1..].iter().map(|v| read(Editor::Decimal, v)));
            cells.resize(COLUMNS.len(), CellValue::Missing);
            Row {
                id: Id::new(format!("item-{at}")),
                above: None,
                cells,
            }
        };
        let mut sheet = Sheet {
            columns: &COLUMNS,
            rows: ITEMS.iter().enumerate().map(row).collect(),
        };
        total(&mut sheet);
        let mut grid = DataGridState::new("budget", columns()).with_blocks();
        let group = |title: &str, columns: &[&str]| ColumnGroup {
            title: title.into(),
            columns: columns.iter().map(|c| Id::new(*c)).collect(),
        };
        grid.set_column_groups(vec![
            group("2025", &["before"]),
            group("Plan 2026", &["q1", "q2", "q3", "q4", "plan"]),
            group("Change", &["change"]),
        ])
        .ok()?;
        let first = ColumnView {
            id: Id::new("item"),
            visible: true,
            width: 135.0,
            frozen: true,
        };
        grid.set_config(ViewConfig {
            columns: vec![first],
            ..ViewConfig::default()
        })
        .ok()?;
        let looks = [true; 3];
        grid.set_formats(formats(looks));
        grid.set_pinned([Id::new("item-3")]);
        // An error stays in the state, which shows it.
        let _ = grid.refresh(&sheet);
        Some(Budget {
            sheet,
            grid,
            history: EditHistory::default(),
            looks,
            chart: None,
            said: "Drag over cells, or hold Shift and use the arrow keys".into(),
        })
    }

    fn event(&mut self, event: &DataGridEvent) {
        self.said = match event {
            DataGridEvent::Edited(changes) => {
                self.sheet.apply(changes);
                self.history.accepted(changes.clone());
                self.refresh();
                format!("Cells changed: {}", changes.len())
            }
            DataGridEvent::Undo => self.step(Direction::Undo),
            DataGridEvent::Redo => self.step(Direction::Redo),
            DataGridEvent::PinnedChanged(rows) => format!("Pinned rows: {}", rows.len()),
            _ => return,
        };
    }

    fn step(&mut self, direction: Direction) -> String {
        let said = self.sheet.step(&mut self.history, direction);
        self.refresh();
        said
    }

    fn refresh(&mut self) {
        total(&mut self.sheet);
        let _ = self.grid.refresh(&self.sheet);
    }

    fn look(&mut self, at: usize) {
        self.looks[at] = !self.looks[at];
        self.grid.set_formats(formats(self.looks));
        let _ = self.grid.refresh(&self.sheet);
    }

    /// Pins the row of the cursor, or takes it out of the pinned ones.
    fn pin(&mut self) {
        let Some((row, _)) = self.grid.cursor() else {
            self.said = "Choose a cell of the row first".into();
            return;
        };
        let mut pinned = self.grid.pinned().to_vec();
        match pinned.iter().position(|id| *id == row) {
            Some(at) => {
                pinned.remove(at);
            }
            None => pinned.push(row),
        }
        let count = pinned.len();
        self.grid.set_pinned(pinned);
        self.said = if count > PINNED_ROWS {
            "No more rows can be pinned".into()
        } else {
            format!("Pinned rows: {count}")
        };
        let _ = self.grid.refresh(&self.sheet);
    }

    fn show_chart(&mut self, spec: ChartSpec) {
        self.chart = ChartState::new("budget-chart", spec).ok();
        self.said = if self.chart.is_some() {
            "Chart of the selected cells".into()
        } else {
            "These cells make no chart".into()
        };
    }
}

fn page_mut(g: &mut Gallery) -> &mut Budget {
    &mut tables::of_mut(g).budget
}

fn grid(g: &Gallery) -> &DataGridState {
    &tables::of(g).budget.grid
}

fn grid_mut(g: &mut Gallery) -> &mut DataGridState {
    &mut page_mut(g).grid
}

fn sheet(g: &Gallery) -> &Sheet {
    &tables::of(g).budget.sheet
}

/// The chart, which only its view asks for.
fn drawn(g: &Gallery) -> &ChartState {
    let chart = tables::of(g).budget.chart.as_ref();
    chart.unwrap_or_else(|| unreachable!())
}

fn drawn_mut(g: &mut Gallery) -> &mut ChartState {
    let chart = page_mut(g).chart.as_mut();
    chart.unwrap_or_else(|| unreachable!())
}

/// Why a value is refused: the plan takes no negative and no huge number.
fn check(_: &Gallery, _: &Id, column: &Id, value: &CellValue) -> Option<String> {
    if column.as_str() == "item" {
        return value.is_missing().then(|| "An item needs a name.".into());
    }
    let number = number(value)?;
    let most = f64::from(i32::try_from(MOST).unwrap_or(i32::MAX));
    (!(0.0..=most).contains(&number)).then(|| format!("Enter a number from 0 to {MOST}."))
}

fn table() -> DataGrid<Gallery, Sheet> {
    DataGrid::new("Budget", grid, grid_mut, sheet)
        .check(check)
        .on_chart(|g: &mut Gallery, spec, _| page_mut(g).show_chart(spec))
        .on_event(|g: &mut Gallery, event, _| page_mut(g).event(&event))
}

/// Hands a paste of the window to the grid of the page.
pub fn paste(state: &mut Gallery, text: &str, tx: &mut Tx) {
    table().take_paste(state, text, tx);
}

/// The page `budget` in a window of this width.
pub fn page(state: &Gallery, k: &Kit, width: f32) -> El {
    let page = &tables::of(state).budget;
    let button = |label: &str, key: &str, off: bool, press: fn(&mut Budget)| {
        Button::new(label)
            .press_on_return(true)
            .disabled(off)
            .on_press(move |g: &mut Gallery| press(page_mut(g)))
            .build(k)
            .key(format!("budget/{key}"))
    };
    let controls = layout::controls(
        k,
        [
            row().gap(space::of(k).related).children([
                button("Undo", "undo", page.history.undo_len() == 0, |p| {
                    p.said = p.step(Direction::Undo);
                }),
                button("Redo", "redo", page.history.redo_len() == 0, |p| {
                    p.said = p.step(Direction::Redo);
                }),
                button("Pin or unpin the row", "pin", false, Budget::pin),
            ]),
            layout::status(k, "budget/said", &page.said),
        ],
    );
    let look = |label: &str, at: usize| {
        Checkbox::new(page.looks[at])
            .label(label)
            .on_toggle(move |g: &mut Gallery| page_mut(g).look(at))
            .build(k)
            .key(format!("budget/look/{at}"))
    };
    let looks = col().gap(space::of(k).related).children([
        look("Colors for the change", 0),
        look("Bars for the year before", 1),
        look("Signs from 10 % more", 2),
    ]);
    let columns = ColumnManager::new(grid, grid_mut, sheet).build(state, k);
    let shown = page.chart.is_some().then(|| {
        let close = Button::new("Close the chart")
            .variant(ButtonVariant::Ghost)
            .press_on_return(true)
            .on_press(|g: &mut Gallery| page_mut(g).chart = None)
            .build(k)
            .key("budget/close");
        let view = ChartView::new(drawn, drawn_mut).build(state, k);
        let view = export::on(state, k, "budget-chart", drawn, view);
        col()
            .w_full()
            .gap(space::of(k).control)
            .child(col().w_full().h(CHART).child(view))
            .child(row().child(close))
    });
    work(
        k,
        width,
        controls,
        [
            None,
            Some(table().cards(phone::compact(k).on).build(state, k)),
            shown,
        ],
        [("Formats", looks), ("Columns", columns)],
    )
}
