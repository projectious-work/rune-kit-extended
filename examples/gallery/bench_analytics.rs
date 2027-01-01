//! An analytics application: a grid with groups and totals, a time chart and a Pareto chart in one
//! dashboard. One filter and one selection are shared by all three (`workbench-examples@v1`).
//!
//! # Parts used
//! `Dashboard`, `DataGrid`, `FilterBar`, `ChartView`, `StatisticalChart`, `StatePanel`.
//!
//! # Where your data go in
//! Replace [`Sales::made_up`] with your records, [`PRODUCTS`] and [`columns`] with your categories
//! and columns, and [`Analytics::redraw`] shows how the charts are made from the rows that pass.
//!
//! # How to copy it
//! Keep an [`Analytics`] in your state, implement [`Host`] for that state (two methods), call
//! [`view`] from your view and hand pasted text of the window to [`paste`]. [`commands`] and
//! [`run`] are only for a command palette. This file needs no other file of the gallery.
//!
//! # Events it answers
//! - Grid: an edit, undo, redo, a changed selection, a changed filter, sort or group.
//! - Time chart: *Enter* on a month shows only that month.
//! - Pareto chart: a press or *Enter* on a product shows only that product.
//! - *Clear filters*, above the grid, removes every filter, the search and the selection in one
//!   action.
//!
//! The grid's filter is the only filter: a choice in a chart is a filter of its column in the grid,
//! so no view can show another set than the others. A chart does not apply the filter of its own
//! column, so that another value can be chosen in it. The grid owns the selection.

use rune::{El, Tx, col, row, text};
use rune_kit_extended::model::base::{Applied, Id, ModelError};
use rune_kit_extended::model::chart::{
    AxisKind, AxisSpec, ChartSpec, Mark, ParetoItem, Series, StatSpec,
};
use rune_kit_extended::model::grid::{
    Aggregate, Blocked, CellChange, CellValue, ColumnSpec, Direction, EditHistory, Editor, Filter,
    FilterSpec, PlanRow, RowSource, ViewConfig, plan,
};
use rune_kit_extended::model::plot::Sample;
use rune_kit_extended::model::time::Date;
use rune_kit_extended::rune_kit::{Button, ControlSize, Kit};
use rune_kit_extended::view::charts::{
    ChartEvent, ChartState, ChartView, StatItem, StatisticalChart, StatisticalEvent,
    StatisticalState,
};
use rune_kit_extended::view::grid::{DataGrid, DataGridEvent, DataGridState, FilterBar};
use rune_kit_extended::view::patterns::{Command, StatePanel};
use rune_kit_extended::view::tokens::Design;
use rune_kit_extended::view::workbench::{
    Dashboard, DashboardLayout, DashboardNode, DashboardState, PanelAxis,
};

/// The categories that the Pareto chart shows.
pub const PRODUCTS: [&str; 5] = ["Sensors", "Valves", "Pumps", "Drives", "Cables"];
/// The height of a panel where the panels stand below each other, in a narrow window.
const PANEL: f32 = 440.0;
const REGIONS: [&str; 4] = ["North", "South", "West", "East"];
/// The short names of the months.
pub const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
const COLUMNS: [&str; 6] = ["order", "region", "product", "month", "units", "revenue"];
const PANELS: [(&str, &str); 3] = [
    ("orders", "Orders"),
    ("months", "Revenue by month"),
    ("products", "Revenue by product"),
];

/// The application's state holds one [`Analytics`].
pub trait Host: 'static {
    /// The analytics part of the state.
    fn analytics(&self) -> &Analytics;
    /// The same, to change it.
    fn analytics_mut(&mut self) -> &mut Analytics;
}

/// The records. The grid never changes them.
pub struct Sales(Vec<(Id, [CellValue; 6])>);

/// A number that looks random and is the same on every platform.
fn mixed(n: u64) -> u64 {
    n.wrapping_add(7).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 24
}

fn pick(list: &[&str], n: u64) -> CellValue {
    let at = usize::try_from(n).unwrap_or(0) % list.len();
    CellValue::Text(list[at].into())
}

fn whole(n: u64) -> CellValue {
    CellValue::Integer(i64::try_from(n).unwrap_or(0))
}

impl Sales {
    /// This many made-up orders of 2026.
    fn made_up(count: u64) -> Sales {
        let row = |i: u64| {
            let number = format!("S-{:03}", i + 1);
            let month = 1 + i8::try_from(mixed(i) / 7 % 12).unwrap_or(0);
            let month = Date::new(2026, month, 1).map_or(CellValue::Missing, CellValue::Date);
            let product = mixed(i) / 11 % 9;
            // The first products sell more often, so that the Pareto chart has a slope.
            let product = [0, 0, 0, 1, 1, 2, 2, 3, 4][usize::try_from(product).unwrap_or(0)];
            let units = 1 + mixed(i) / 13 % 20;
            let price = 40 + mixed(i) / 17 % 200;
            let cells = [
                CellValue::Text(number.clone()),
                pick(&REGIONS, mixed(i) / 5),
                pick(&PRODUCTS, product),
                month,
                whole(units),
                whole(units * price),
            ];
            (Id::new(number), cells)
        };
        Sales((0..count).map(row).collect())
    }

    fn apply(&mut self, change: &CellChange) {
        let at = COLUMNS.iter().position(|c| *c == change.column.as_str());
        let row = self.0.iter_mut().find(|(id, _)| *id == change.row);
        if let (Some(at), Some((_, cells))) = (at, row) {
            cells[at] = change.after.clone();
        }
    }

    fn revenue(&self, row: usize) -> f64 {
        match self.0[row].1[5] {
            CellValue::Integer(n) => n as f64,
            _ => 0.0,
        }
    }

    /// The month of a row, from 0.
    fn month(&self, row: usize) -> Option<usize> {
        match self.0[row].1[3] {
            CellValue::Date(date) => usize::try_from(date.month() - 1).ok(),
            _ => None,
        }
    }
}

impl RowSource for Sales {
    fn len(&self) -> usize {
        self.0.len()
    }

    fn id(&self, row: usize) -> &Id {
        &self.0[row].0
    }

    fn value(&self, row: usize, column: &Id) -> CellValue {
        let at = COLUMNS.iter().position(|c| *c == column.as_str());
        at.map_or(CellValue::Missing, |at| self.0[row].1[at].clone())
    }
}

fn columns() -> Vec<ColumnSpec> {
    let column = |at: usize, title: &str, width: f32, editor, aggregate| ColumnSpec {
        id: Id::new(COLUMNS[at]),
        title: title.into(),
        width,
        editor,
        aggregate,
    };
    let (number, sum) = (Some(Editor::Integer), Some(Aggregate::Sum));
    vec![
        column(0, "Order", 104.0, None, None),
        column(1, "Region", 96.0, None, None),
        column(2, "Product", 100.0, None, None),
        column(3, "Month", 110.0, None, None),
        column(4, "Units", 76.0, number, sum),
        column(5, "Revenue", 110.0, number, sum),
    ]
}

/// The state of the analytics application.
pub struct Analytics {
    sales: Sales,
    grid: DataGridState,
    edits: EditHistory,
    months: ChartState,
    products: StatisticalState,
    board: DashboardState,
    /// What the charts show: revenue by month of the shown and of the selected rows, and revenue
    /// by product. The charts are set anew only when these change, so a zoom stays.
    drawn: ([f64; 12], [f64; 12], [f64; 5]),
    /// How many rows are shown, their revenue, the selected ones among them and theirs.
    totals: (usize, f64, usize, f64),
    said: String,
}

fn month_chart(shown: &[f64; 12], selected: &[f64; 12]) -> ChartSpec {
    let samples = |values: &[f64; 12]| {
        let sample = |(i, &y): (usize, &f64)| Sample {
            x: i as f64,
            y: Some(y),
        };
        values.iter().enumerate().map(sample).collect::<Vec<_>>()
    };
    let months: Vec<String> = MONTHS.map(String::from).into();
    let series = |id: &str, title: &str, values| {
        Series::new(Id::new(id), title, Mark::Bars, samples(values))
    };
    let chart = ChartSpec::new(
        "Revenue by month",
        AxisSpec::new("Month of 2026", AxisKind::Categories(months.into())),
        AxisSpec::new("Euros", AxisKind::Linear),
    )
    .series(series("shown", "Shown", shown));
    // The bars share their place, so there is a second one only with something to show.
    if selected.iter().any(|&y| y > 0.0) {
        chart.series(series("selected", "Selected", selected))
    } else {
        chart
    }
}

fn product_chart(values: &[f64; 5]) -> StatSpec {
    let items = PRODUCTS.iter().zip(values);
    let items = items.map(|(name, &value)| ParetoItem::new(*name, Some(value)));
    StatSpec::pareto("Revenue by product", items.collect()).y_title("Euros")
}

fn layout() -> DashboardLayout {
    let panel = |at: usize| Box::new(DashboardNode::Panel(Id::new(PANELS[at].0)));
    let mut layout = DashboardLayout::columns([]);
    layout.root = Some(DashboardNode::Split {
        axis: PanelAxis::Vertical,
        ratio: 0.48,
        first: panel(0),
        second: Box::new(DashboardNode::Split {
            axis: PanelAxis::Horizontal,
            ratio: 0.52,
            first: panel(1),
            second: panel(2),
        }),
    });
    layout
}

impl Analytics {
    /// The application as it starts, grouped by region. `None` would be a mistake in this file.
    pub fn new() -> Option<Analytics> {
        let sales = Sales::made_up(240);
        let mut grid = DataGridState::new("analytics-grid", columns());
        let config = ViewConfig {
            group: vec![Id::new("region")],
            ..ViewConfig::default()
        };
        grid.set_config(config).ok()?;
        grid.refresh(&sales).ok()?;
        let blank = ([0.0; 12], [0.0; 12], [0.0; 5]);
        let panels = PANELS.map(|(id, _)| Id::new(id));
        let mut out = Analytics {
            sales,
            grid,
            edits: EditHistory::default(),
            months: ChartState::new("analytics-months", month_chart(&blank.0, &blank.1)).ok()?,
            products: StatisticalState::new("analytics-products", product_chart(&blank.2)).ok()?,
            board: DashboardState::new("analytics-board", panels, layout()).ok()?,
            drawn: blank,
            totals: (0, 0.0, 0, 0.0),
            said: String::new(),
        };
        out.redraw();
        Some(out)
    }

    /// The grid, the only owner of the filter and the selection.
    #[allow(dead_code)] // Used by the tests.
    pub fn grid(&self) -> &DataGridState {
        &self.grid
    }

    /// The revenue by month that the time chart draws: of the shown and of the selected orders.
    #[allow(dead_code)] // Used by the tests.
    pub fn by_month(&self) -> [Vec<f64>; 2] {
        let series = self.months.spec().all_series();
        let values = |at: usize| {
            let samples = series.get(at).into_iter().flat_map(|s| s.samples.iter());
            samples.filter_map(|s| s.y).collect()
        };
        [values(0), values(1)]
    }

    /// The revenue by product that the Pareto chart draws, in the order of [`PRODUCTS`].
    #[allow(dead_code)] // Used by the tests.
    pub fn by_product(&self) -> [f64; 5] {
        self.drawn.2
    }

    /// The rows that pass the grid's filters and search, without the filter of `column`.
    fn passing(&self, column: Option<&str>) -> Vec<usize> {
        let mut config = self.grid.config().clone();
        config.filters.retain(|f| column != Some(f.column.as_str()));
        config.group.clear();
        config.sort.clear();
        let planned = plan(&self.sales, &columns(), &config).map(|p| p.rows);
        let rows = planned.unwrap_or_default().into_iter();
        rows.filter_map(|row| match row {
            PlanRow::Data { row } => Some(row),
            PlanRow::Group { .. } => None,
        })
        .collect()
    }

    /// Makes what the charts and the caption show from the grid's rows. Call it after every change
    /// of the data, the filter or the selection.
    fn redraw(&mut self) {
        let selected: std::collections::BTreeSet<Id> = self.grid.selection().into_iter().collect();
        let is_selected = |row: &usize| selected.contains(self.sales.id(*row));
        let mut months = [0.0; 12];
        let mut chosen = [0.0; 12];
        for row in self.passing(Some("month")) {
            let Some(month) = self.sales.month(row) else {
                continue;
            };
            months[month] += self.sales.revenue(row);
            if is_selected(&row) {
                chosen[month] += self.sales.revenue(row);
            }
        }
        let mut products = [0.0; 5];
        for row in self.passing(Some("product")) {
            let name = self.sales.value(row, &Id::new("product")).to_string();
            if let Some(at) = PRODUCTS.iter().position(|p| *p == name) {
                products[at] += self.sales.revenue(row);
            }
        }
        let shown = self.passing(None);
        let sum = |rows: &[usize]| rows.iter().map(|&r| self.sales.revenue(r)).sum::<f64>();
        let picked: Vec<usize> = shown.iter().copied().filter(is_selected).collect();
        self.totals = (shown.len(), sum(&shown), picked.len(), sum(&picked));
        // The data are made here and fit the charts; a refusal would keep the old picture.
        if (months, chosen) != (self.drawn.0, self.drawn.1)
            && self.months.set_spec(month_chart(&months, &chosen)).is_ok()
        {
            self.months.reset_viewport();
        }
        if products != self.drawn.2 {
            let _ = self.products.set_spec(product_chart(&products));
        }
        self.drawn = (months, chosen, products);
        // The chart marks the product that the grid is filtered to.
        let product = match self.chosen("product") {
            Some([CellValue::Text(name)]) => PRODUCTS.iter().position(|p| p == name),
            _ => None,
        };
        self.products.set_chosen(product.map(StatItem::Category));
    }

    /// The values that a column is filtered to.
    fn chosen(&self, column: &str) -> Option<&[CellValue]> {
        let filters = self.grid.config().filters.iter();
        filters
            .filter(|f| f.column.as_str() == column)
            .find_map(|f| match &f.filter {
                Filter::Is(values) => Some(values.as_slice()),
                _ => None,
            })
    }

    /// Shows only the rows with `value` in `column`, or all again if only those are shown.
    fn choose(&mut self, column: &str, value: CellValue) {
        let already = self.chosen(column) == Some(std::slice::from_ref(&value));
        let mut config = self.grid.config().clone();
        config.filters.retain(|f| f.column.as_str() != column);
        if !already {
            config.filters.push(FilterSpec {
                column: Id::new(column),
                filter: Filter::Is(vec![value]),
            });
        }
        self.arrange(config);
    }

    fn arrange(&mut self, config: ViewConfig) {
        if self.grid.set_config(config).is_ok() && self.grid.refresh(&self.sales).is_ok() {
            self.redraw();
            self.said = format!("Orders shown: {}", self.totals.0);
        }
    }

    /// Removes every filter, the search and the selection.
    pub fn clear(&mut self) {
        self.grid.clear_selection();
        let mut config = self.grid.config().clone();
        config.filters.clear();
        config.search.clear();
        self.arrange(config);
    }

    fn accept(&mut self, changes: &[CellChange]) -> Result<(), ModelError> {
        changes.iter().for_each(|change| self.sales.apply(change));
        self.grid.refresh(&self.sales)?;
        self.redraw();
        Ok(())
    }

    fn step(&mut self, direction: Direction) {
        let proposal = match direction {
            Direction::Undo => self.edits.undo(&self.sales),
            Direction::Redo => self.edits.redo(&self.sales),
        };
        self.said = match proposal {
            Ok(proposal) => {
                if self.edits.accept(&proposal) == Applied::Accepted {
                    // An error stays in the grid, which shows it.
                    let _ = self.accept(&proposal.changes);
                }
                format!("Changed back, cells: {}", proposal.changes.len())
            }
            Err(Blocked::Empty) => "No edit left in this direction".into(),
            Err(Blocked::Changed(_)) => "Not possible, the cells changed since".into(),
        };
    }

    fn grid_event(&mut self, event: &DataGridEvent) {
        match event {
            DataGridEvent::Edited(changes) => {
                let _ = self.accept(changes);
                self.edits.accepted(changes.clone());
                self.said = format!("Saved, cells changed: {}", changes.len());
            }
            DataGridEvent::Undo => self.step(Direction::Undo),
            DataGridEvent::Redo => self.step(Direction::Redo),
            DataGridEvent::SelectionChanged(_) | DataGridEvent::ConfigChanged(_) => self.redraw(),
            // Folds, exports and what a later version adds change no data.
            _ => {}
        }
    }

    /// The caption: what is shown, filtered and selected.
    fn caption(&self) -> String {
        let (count, sum, picked, part) = self.totals;
        let mut line = format!("{count} orders · {} €", grouped(sum));
        for column in ["product", "month"] {
            if let Some([value]) = self.chosen(column) {
                line.push_str(&format!(" · only {column} {value}"));
            }
        }
        if picked > 0 {
            line.push_str(&format!(" · {picked} selected: {} €", grouped(part)));
        }
        line
    }
}

/// `345,138`: a sum in whole euros as people read it.
fn grouped(sum: f64) -> String {
    let digits = format!("{:.0}", sum.abs());
    let mut text = String::from(if sum <= -0.5 { "-" } else { "" });
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

fn grid<S: Host>(s: &S) -> &DataGridState {
    &s.analytics().grid
}

fn grid_mut<S: Host>(s: &mut S) -> &mut DataGridState {
    &mut s.analytics_mut().grid
}

fn sales<S: Host>(s: &S) -> &Sales {
    &s.analytics().sales
}

fn months<S: Host>(s: &S) -> &ChartState {
    &s.analytics().months
}

fn months_mut<S: Host>(s: &mut S) -> &mut ChartState {
    &mut s.analytics_mut().months
}

fn products<S: Host>(s: &S) -> &StatisticalState {
    &s.analytics().products
}

fn products_mut<S: Host>(s: &mut S) -> &mut StatisticalState {
    &mut s.analytics_mut().products
}

fn table<S: Host>() -> DataGrid<S, Sales> {
    DataGrid::new("Orders", grid::<S>, grid_mut::<S>, sales::<S>)
        .on_event(|s: &mut S, event, _| s.analytics_mut().grid_event(&event))
}

/// Hands text pasted into the window to the grid.
pub fn paste<S: Host>(state: &mut S, text: &str, tx: &mut Tx) {
    table::<S>().take_paste(state, text, tx);
}

fn orders_panel<S: Host>(state: &S, k: &Kit) -> El {
    let bar = FilterBar::new(grid::<S>, grid_mut::<S>, sales::<S>)
        .on_event(|s: &mut S, event, _| s.analytics_mut().grid_event(&event))
        .on_clear(
            |s: &S| !s.analytics().grid.selection().is_empty(),
            |s: &mut S, _| s.analytics_mut().clear(),
        )
        .build(state, k);
    col()
        .w_full()
        .h_full()
        .gap(k.ext::<Design>().spacing().related)
        .child(bar)
        .child(table::<S>().cards(k.touch_controls()).build(state, k))
}

fn nothing(k: &Kit, key: &str) -> El {
    StatePanel::no_results(key).build(k).w_full().h_full()
}

fn months_panel<S: Host>(state: &S, k: &Kit) -> El {
    // The rows that this chart draws, not those of the grid: the chart undoes its own filter.
    if state.analytics().drawn.0.iter().all(|&v| v == 0.0) {
        return nothing(k, "analytics/months/none");
    }
    ChartView::new(months::<S>, months_mut::<S>)
        .title(false)
        .toolbar(false)
        .on_event(|s: &mut S, event, _| {
            if let ChartEvent::Activated { index, .. } = event {
                let month = i8::try_from(index + 1).ok();
                if let Some(date) = month.and_then(|m| Date::new(2026, m, 1)) {
                    s.analytics_mut().choose("month", CellValue::Date(date));
                }
            }
        })
        .build(state, k)
}

fn products_panel<S: Host>(state: &S, k: &Kit) -> El {
    if state.analytics().drawn.2.iter().all(|&v| v == 0.0) {
        return nothing(k, "analytics/products/none");
    }
    StatisticalChart::new(products::<S>, products_mut::<S>)
        .title(false)
        .toolbar(false)
        .legend(false)
        .on_event(|s: &mut S, event, _| {
            if let StatisticalEvent::Activated(StatItem::Category(at)) = event
                && let Some(name) = PRODUCTS.get(at)
            {
                let value = CellValue::Text((*name).into());
                s.analytics_mut().choose("product", value);
            }
        })
        .build(state, k)
}

fn action<S: Host>(k: &Kit, id: &'static str, title: &str, enabled: bool) -> El {
    Button::new(title.to_owned())
        .control_size(ControlSize::Small)
        .press_on_return(true)
        .disabled(!enabled)
        .on_press(move |s: &mut S| run(s.analytics_mut(), id))
        .build(k)
        .key(format!("analytics/{id}"))
}

/// The whole application.
pub fn view<S: Host>(state: &S, k: &Kit) -> El {
    let own = state.analytics();
    let caption = text(own.caption())
        .key("analytics/caption")
        .role("status")
        .font(k.ty.small)
        .color(k.c.text_muted)
        .pl(k.ext::<Design>().spacing().related)
        .grow(1.0)
        .min_w(0.0)
        .selectable(true)
        .selection_color(k.selection());
    let bar = row()
        .gap(k.ext::<Design>().spacing().related)
        .items_center()
        .self_stretch()
        .children([
            action::<S>(k, "undo", "Undo", own.edits.undo_len() > 0),
            action::<S>(k, "redo", "Redo", own.edits.redo_len() > 0),
            caption,
        ]);
    let mut board = Dashboard::new(
        "Analytics",
        |s: &S| &s.analytics().board,
        |s: &mut S| &mut s.analytics_mut().board,
        |panel: &Id, k: &Kit| match panel.as_str() {
            "orders" => orders_panel(state, k),
            "months" => months_panel(state, k),
            _ => products_panel(state, k),
        },
    );
    for (id, title) in PANELS {
        board = board.title(Id::new(id), title);
    }
    board = board.stacked(PANEL);
    col()
        .grow(1.0)
        .self_stretch()
        .min_h(0.0)
        .gap(k.ext::<Design>().spacing().group)
        .child(bar)
        .child(board.build(state, k))
}

/// The main actions, for a command palette.
pub fn commands() -> Vec<Command> {
    let of = |id: &str, title: String| Command::new(id, title).group("Analytics");
    let mut all = vec![
        of("clear", "Clear filters and selection".into()),
        of("undo", "Undo".into()),
        of("redo", "Redo".into()),
    ];
    for (at, name) in PRODUCTS.iter().enumerate() {
        all.push(of(&format!("product-{at}"), format!("Show only {name}")));
    }
    all
}

/// Runs a command of [`commands`].
pub fn run(own: &mut Analytics, id: &str) {
    match id {
        "clear" => own.clear(),
        "undo" => own.step(Direction::Undo),
        "redo" => own.step(Direction::Redo),
        _ => {
            let at = id.strip_prefix("product-").and_then(|n| n.parse().ok());
            if let Some(name) = at.and_then(|at: usize| PRODUCTS.get(at)) {
                own.choose("product", CellValue::Text((*name).into()));
            }
        }
    }
}
