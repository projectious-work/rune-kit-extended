//! `chart-from-cells@v1`: a chart of the cells of a block.

use rune_kit_extended::model::chart::{AxisKind, ChartSpec, Mark};
use rune_kit_extended::model::grid::{
    CHART_ROWS, CHART_SERIES, CellBlock, CellChart, ChartRefusal, ColumnSpec, Editor, cell_chart,
};
use rune_kit_extended::view::grid::DataGridState;

use crate::fixture::{App, Rows, Window, column, id, int, open, order_columns, orders, text};

const ALL: [usize; 6] = [0, 1, 2, 3, 4, 5];

fn chart(rows: &[usize], columns: &[&str], names: &str) -> Result<CellChart, ChartRefusal> {
    let all = order_columns();
    let find = |name: &str| all.iter().find(|one| one.id.as_str() == name).unwrap();
    let columns: Vec<_> = columns.iter().map(|one| find(one)).collect();
    cell_chart(&orders(), rows, &columns, Some(find(names)))
}

/// `CFC-001`, J1.1: columns of numbers are series, the first other column names the rows, further
/// ones are left out by name.
#[test]
fn cfc001_columns_of_numbers_are_series() {
    let found = chart(&ALL, &["city", "note", "amount", "count"], "city").unwrap();
    assert_eq!(
        found.categories,
        ["Bonn", "Aachen", "Bonn", "Berlin", "Aachen", "Berlin"]
    );
    assert_eq!(found.left_out, ["Note"]);
    let titles: Vec<_> = found.series.iter().map(|one| one.title.as_str()).collect();
    assert_eq!(titles, ["Amount", "Count"]);
    let amounts = [
        Some(10.0),
        Some(4.6),
        None,
        Some(5.0),
        Some(20.0),
        Some(7.5),
    ];
    assert_eq!(found.series[0].values, amounts);
    let counts = [3.0, 1.0, 2.0, 5.0, 4.0, 6.0].map(Some);
    assert_eq!(found.series[1].values, counts);
    let other = chart(&ALL, &["note", "count", "city"], "city").unwrap();
    assert_eq!(
        other.categories[0], "draft",
        "the first other column of the block"
    );
    assert_eq!(other.left_out, ["City"]);
}

/// `CFC-002`, J1.2: numbers alone are named by the first column of the grid, or numbered.
#[test]
fn cfc002_numbers_alone_are_named_by_the_first_column() {
    let found = chart(&[1, 3], &["amount", "count"], "city").unwrap();
    assert_eq!(found.categories, ["Aachen", "Berlin"]);
    assert!(found.left_out.is_empty());
    let found = chart(&ALL, &["amount"], "count").unwrap();
    for (at, name) in found.categories.iter().enumerate() {
        assert!(
            name.contains(&(at + 1).to_string()),
            "{:?}",
            found.categories
        );
    }
    assert_eq!(found.categories.len(), 6);
}

/// A table with this number of rows and of columns of numbers.
fn numbers(rows: usize, columns: usize) -> (Rows, Vec<ColumnSpec>) {
    let names: Vec<_> = (0..columns).map(|at| format!("c{at}")).collect();
    let specs = names
        .iter()
        .map(|one| column(one, one, 100.0, Some(Editor::Integer)));
    let source = Rows {
        columns: names.iter().map(|one| id(one)).collect(),
        all: (0..rows)
            .map(|at| (id(&format!("r{at}")), vec![int(1); columns]))
            .collect(),
        above: Vec::new(),
    };
    let specs = specs.collect();
    (source, specs)
}

/// `CFC-003`, J1.3: words alone, more than 1,000 rows and more than 8 series give a reason.
#[test]
fn cfc003_limits_give_a_reason() {
    assert_eq!((CHART_ROWS, CHART_SERIES), (1_000, 8));
    let words = chart(&ALL, &["city", "note"], "city");
    assert!(matches!(words, Err(ChartRefusal::NoNumbers)));
    let of = |rows: usize, columns: usize| {
        let (source, specs) = numbers(rows, columns);
        let all: Vec<_> = (0..rows).collect();
        let specs: Vec<_> = specs.iter().collect();
        cell_chart(&source, &all, &specs, None)
    };
    assert_eq!(of(1_000, 1).unwrap().categories.len(), 1_000);
    assert!(matches!(of(1_001, 1), Err(ChartRefusal::Rows)));
    assert_eq!(of(2, 8).unwrap().series.len(), 8);
    assert!(matches!(of(2, 9), Err(ChartRefusal::Series)));
}

/// `CFC-004`, J1.2: three numbers of one row are one series over the titles of their columns.
#[test]
fn cfc004_one_row_is_one_series() {
    let columns = [
        column("name", "Name", 100.0, Some(Editor::Text)),
        column("jan", "January", 100.0, Some(Editor::Integer)),
        column("feb", "February", 100.0, Some(Editor::Integer)),
        column("mar", "March", 100.0, Some(Editor::Integer)),
    ];
    let source = Rows::new(
        &["name", "jan", "feb", "mar"],
        vec![("r", vec![text("Ada"), int(3), int(1), int(2)])],
    );
    let found = cell_chart(
        &source,
        &[0],
        &[&columns[1], &columns[2], &columns[3]],
        Some(&columns[0]),
    );
    let found = found.unwrap();
    assert_eq!(found.categories, ["January", "February", "March"]);
    assert_eq!(found.series.len(), 1);
    assert_eq!(found.series[0].values, [3.0, 1.0, 2.0].map(Some));
}

fn open_block(listens: bool, from: (&str, &str), to: (&str, &str)) -> Window<Rows> {
    let mut app = App::new(
        DataGridState::new("grid", order_columns()).with_blocks(),
        orders(),
    );
    if listens {
        app.setup = |grid, _| grid.on_chart(|s: &mut App<Rows>, spec, _| s.charts.push(spec));
    }
    let mut window = open(app);
    let block = CellBlock {
        from: (id(from.0), id(from.1)),
        to: (id(to.0), id(to.1)),
    };
    window.host(|app| assert!(app.grid.select_block(&block)));
    window
}

fn made(window: &mut Window<Rows>) -> Vec<ChartSpec> {
    window.click("grid/block/chart");
    std::mem::take(&mut window.app().charts)
}

/// `CFC-010`, J1.1: the bar of a block gives the host a checked chart of bars with a title and
/// names of its axes.
#[test]
fn cfc010_the_host_gets_a_chart() {
    let mut window = open_block(true, ("a", "city"), ("d", "count"));
    let charts = made(&mut window);
    assert_eq!(charts.len(), 1);
    let spec = &charts[0];
    spec.check().unwrap();
    assert!(!spec.title().is_empty());
    assert!(!spec.x().title.is_empty() && !spec.y().title.is_empty());
    let series = spec.all_series();
    assert_eq!(series.len(), 2);
    assert!(series.iter().all(|one| matches!(one.mark, Mark::Bars)));
    let names: Vec<_> = series.iter().map(|one| one.title.as_str()).collect();
    assert_eq!(names, ["Amount", "Count"]);
    // c has no amount: a place without a value, or none at all, but not zero.
    let values =
        |at: usize| -> Vec<_> { series[at].samples.iter().filter_map(|one| one.y).collect() };
    assert_eq!(values(0), [10.0, 4.6, 5.0]);
    assert_eq!(values(1), [3.0, 1.0, 2.0, 5.0]);
    let places = |at: usize| -> Vec<_> {
        let all = series[at].samples.iter().filter(|one| one.y.is_some());
        all.map(|one| one.x).collect()
    };
    let all = places(1);
    assert_eq!(places(0), [all[0], all[1], all[3]], "each above its name");
    let AxisKind::Categories(names) = &spec.x().kind else {
        panic!("the rows are named");
    };
    assert_eq!(names[..], ["Bonn", "Aachen", "Bonn", "Berlin"]);
}

/// `CFC-010`: a host that does not listen gets no such offer.
#[test]
fn cfc010_without_a_listener_there_is_no_offer() {
    let window = open_block(false, ("a", "city"), ("d", "count"));
    assert!(window.is_there("grid/block/down"), "the bar is there");
    assert!(!window.is_there("grid/block/chart"));
}

/// `CFC-003`, J1.3: words alone show the reason in place of a chart.
#[test]
fn cfc003_a_refusal_is_shown() {
    let mut window = open_block(true, ("a", "city"), ("d", "note"));
    let reason = window.texts().chart_no_numbers;
    assert!(window.told(&reason).is_none());
    assert!(made(&mut window).is_empty());
    assert!(window.told(&reason).is_some());
}

/// `CFC-003`, J1.3: more than 1,000 rows show the reason.
#[test]
fn cfc003_too_many_rows_are_refused() {
    let (source, specs) = numbers(1_001, 1);
    let mut app = App::new(DataGridState::new("grid", specs).with_blocks(), source);
    app.setup = |grid, _| grid.on_chart(|s: &mut App<Rows>, spec, _| s.charts.push(spec));
    let mut window = open(app);
    let block = CellBlock {
        from: (id("r0"), id("c0")),
        to: (id("r1000"), id("c0")),
    };
    window.host(|app| assert!(app.grid.select_block(&block)));
    let reason = window.texts().chart_rows;
    assert!(made(&mut window).is_empty());
    assert!(window.told(&reason).is_some());
}
