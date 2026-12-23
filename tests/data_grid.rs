//! The data grid (`data-grid@v1`) without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "data-grid")]

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::grid::{
    Aggregate, CellValue, ColumnSpec, Decimal, Editor, Filter, FilterSpec, RowSource, SortSpec,
    ViewConfig,
};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::grid::{
    ColumnManager, DataGrid, DataGridEvent, DataGridState, FilterBar,
};
use serde_json::Value;

struct Rows(Vec<(Id, Vec<CellValue>)>);

impl RowSource for Rows {
    fn len(&self) -> usize {
        self.0.len()
    }
    fn id(&self, row: usize) -> &Id {
        &self.0[row].0
    }
    fn value(&self, row: usize, column: &Id) -> CellValue {
        let at = column
            .as_str()
            .strip_prefix('c')
            .and_then(|n| n.parse::<usize>().ok());
        let cells = &self.0[row].1;
        at.and_then(|at| cells.get(at).cloned())
            .unwrap_or(CellValue::Missing)
    }
}

struct App {
    rows: Rows,
    grid: DataGridState,
    accept: bool,
    pending: Vec<Id>,
    events: Vec<DataGridEvent>,
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    DataGrid::new(
        "Orders",
        |a: &App| &a.grid,
        |a: &mut App| &mut a.grid,
        |a: &App| &a.rows,
    )
    .pending(app.pending.clone())
    .on_event(|a: &mut App, event, _| {
        if let (true, DataGridEvent::Edited(changes)) = (a.accept, &event) {
            for change in changes {
                let column: usize = change.column.as_str()[1..].parse().unwrap();
                let row = a.rows.0.iter_mut().find(|r| r.0 == change.row).unwrap();
                row.1[column] = change.after.clone();
            }
            a.grid.refresh(&a.rows).unwrap();
        }
        a.events.push(event);
    })
    .build(app, &Kit::neutral(false))
}

fn text(value: &str) -> CellValue {
    CellValue::Text(value.into())
}

fn money(value: &str) -> CellValue {
    CellValue::Decimal(Decimal::parse(value).unwrap())
}

fn column(at: usize, title: &str, editor: Option<Editor>) -> ColumnSpec {
    let aggregate = (editor == Some(Editor::Decimal)).then_some(Aggregate::Sum);
    ColumnSpec {
        id: Id::new(format!("c{at}")),
        title: title.into(),
        width: 140.0,
        editor,
        aggregate,
    }
}

fn app() -> App {
    let rows = [
        ("a", "Berlin", "10.00"),
        ("b", "Aachen", "2.50"),
        ("c", "Bonn", "7"),
        ("d", "Bonn", "0.1"),
    ];
    let rows =
        rows.map(|(id, city, amount)| (Id::new(id), vec![text(city), money(amount), text("x")]));
    let columns = vec![
        column(0, "City", Some(Editor::Text)),
        column(1, "Amount", Some(Editor::Decimal)),
        column(2, "Note", None),
    ];
    let rows = Rows(rows.into());
    let mut grid = DataGridState::new("grid", columns);
    grid.refresh(&rows).unwrap();
    App {
        rows,
        grid,
        accept: true,
        pending: Vec::new(),
        events: Vec::new(),
    }
}

fn run(app: App) -> Runtime<App> {
    let mut rt = Runtime::new(app, view, (800.0, 400.0), Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

fn settle(rt: &mut Runtime<App>) {
    rt.invalidate();
    for _ in 0..4 {
        rt.frame(1.0 / 60.0);
    }
}

fn click(rt: &mut Runtime<App>, key: &str) {
    rt.click(key);
    settle(rt);
}

fn press(rt: &mut Runtime<App>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    settle(rt);
}

fn write(rt: &mut Runtime<App>, text: &str) {
    for c in text.chars() {
        press(rt, Key::Text(c.to_string()));
    }
}

fn paste(rt: &mut Runtime<App>, text: &str) {
    rt.paste(text);
    settle(rt);
}

fn events(rt: &mut Runtime<App>) -> Vec<DataGridEvent> {
    std::mem::take(&mut rt.state.events)
}

/// The proposed changes, as `row.column before>after`.
fn changes(rt: &mut Runtime<App>) -> Vec<Vec<String>> {
    let edited = events(rt).into_iter().filter_map(|e| match e {
        DataGridEvent::Edited(all) => Some(all),
        _ => None,
    });
    let line = |c: &rune_kit_extended::model::grid::CellChange| {
        format!("{}.{} {}>{}", c.row, c.column, c.before, c.after)
    };
    edited.map(|all| all.iter().map(line).collect()).collect()
}

fn ids(all: &[Id]) -> Vec<&str> {
    all.iter().map(Id::as_str).collect()
}

fn nodes(rt: &mut Runtime<App>) -> Vec<Value> {
    fn walk(value: &Value, out: &mut Vec<Value>) {
        match value {
            Value::Object(map) => {
                if map.contains_key("role") {
                    out.push(value.clone());
                }
                map.values().for_each(|v| walk(v, out));
            }
            Value::Array(all) => all.iter().for_each(|v| walk(v, out)),
            _ => {}
        }
    }
    let tree: Value = serde_json::from_str(&rt.accessibility_json().to_string()).unwrap();
    let mut out = Vec::new();
    walk(&tree, &mut out);
    out
}

fn names(rt: &mut Runtime<App>, role: &str) -> Vec<String> {
    let all = nodes(rt);
    let all = all.iter().filter(|n| n["role"] == role);
    all.map(|n| n["name"].as_str().unwrap_or_default().to_owned())
        .collect()
}

#[test]
fn dgr031_selection_follows_the_row() {
    let mut rt = run(app());
    click(&mut rt, "r/0/c");
    assert_eq!(ids(&rt.state.grid.selection()), ["c"]);
    let App { grid, rows, .. } = &mut rt.state;
    let sort = vec![SortSpec {
        column: Id::new("c1"),
        descending: true,
    }];
    let filters = vec![FilterSpec {
        column: Id::new("c0"),
        filter: Filter::Contains("e".into()),
    }];
    grid.set_config(ViewConfig {
        sort,
        filters,
        ..ViewConfig::default()
    })
    .unwrap();
    grid.refresh(rows).unwrap();
    assert_eq!(
        ids(&grid.selection()),
        ["c"],
        "a filtered row stays selected"
    );
    let gone = rows.0.remove(2);
    grid.refresh(rows).unwrap();
    assert!(grid.selection().is_empty() && grid.cursor().is_none());
    rows.0.push(gone);
    grid.set_config(ViewConfig::default()).unwrap();
    grid.refresh(rows).unwrap();
    assert!(
        grid.selection().is_empty(),
        "a row that comes back is not selected"
    );
    settle(&mut rt);
    click(&mut rt, "r/1/c");
    assert_eq!(ids(&rt.state.grid.selection()), ["c"]);
}

#[test]
fn dgr033_an_edit_is_one_proposal_and_the_host_decides() {
    for accept in [true, false] {
        let mut rt = run(App { accept, ..app() });
        click(&mut rt, "r/0/a");
        press(&mut rt, Key::Right);
        press(&mut rt, Key::Enter);
        // The whole value is selected, so typing replaces it.
        write(&mut rt, "3.25");
        press(&mut rt, Key::Enter);
        assert_eq!(changes(&mut rt), [["a.c1 10.00>3.25"]], "accept {accept}");
        let shown = rt.state.rows.value(0, &Id::new("c1")).to_string();
        assert_eq!(shown, if accept { "3.25" } else { "10.00" });
        let cells = names(&mut rt, "grid-cell");
        assert!(cells.contains(&shown), "{shown} in {cells:?}");
    }
}

#[test]
fn dgr033_unreadable_text_and_escape_propose_nothing() {
    let mut rt = run(app());
    click(&mut rt, "r/0/a");
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Enter);
    write(&mut rt, "abc");
    press(&mut rt, Key::Enter);
    assert!(changes(&mut rt).is_empty());
    assert!(rt.find("grid/notice").is_some(), "the error is shown");
    assert!(rt.find("grid/editor").is_some(), "the editor stays open");
    press(&mut rt, Key::Escape);
    assert!(rt.find("grid/editor").is_none() && rt.find("grid/notice").is_none());
    // The same value again, and a column without an editor.
    press(&mut rt, Key::Enter);
    press(&mut rt, Key::Enter);
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Enter);
    assert!(rt.find("grid/editor").is_none());
    assert!(changes(&mut rt).is_empty());
}

#[test]
fn dgr033_and_dgr034_a_paste_fits_as_a_whole_or_not_at_all() {
    let mut rt = run(app());
    click(&mut rt, "r/0/b");
    paste(&mut rt, "Ulm\t1\nHof\t2\n");
    let one = [
        "b.c0 Aachen>Ulm",
        "b.c1 2.50>1",
        "c.c0 Bonn>Hof",
        "c.c1 7>2",
    ];
    assert_eq!(changes(&mut rt), [one]);
    for bad in ["a\t1\tx", "a\nb\nc\nd", "a\tabc"] {
        paste(&mut rt, bad);
        assert!(changes(&mut rt).is_empty(), "{bad:?}");
        assert!(rt.find("grid/notice").is_some(), "{bad:?}");
    }
    paste(&mut rt, "Ulm");
    assert!(
        rt.find("grid/notice").is_none(),
        "a paste that fits clears the message"
    );
}

#[test]
fn dgr035_pending_rows_show_a_sign() {
    let mut rt = run(App {
        pending: vec![Id::new("b")],
        ..app()
    });
    let signs = names(&mut rt, "image").len() + names(&mut rt, "img").len();
    assert_eq!(signs, 1);
}

#[test]
fn dgr039_roles_counts_and_groups() {
    let mut host = app();
    host.grid
        .set_config(ViewConfig {
            group: vec![Id::new("c0")],
            ..ViewConfig::default()
        })
        .unwrap();
    host.grid.refresh(&host.rows).unwrap();
    let mut rt = run(host);
    let all = nodes(&mut rt);
    let grid = all.iter().find(|n| n["role"] == "grid").unwrap();
    assert_eq!(grid["name"], "Orders");
    let text = format!("{all:?}");
    for name in ["Bonn: 2 rows", "7.1", "City", "Amount"] {
        assert!(text.contains(&format!("\"{name}\"")), "{name}");
    }
}

#[test]
fn dgr038_no_rows_and_no_results_have_their_presets() {
    let mut rt = run(app());
    let App { grid, rows, .. } = &mut rt.state;
    grid.set_config(ViewConfig {
        search: "zzz".into(),
        ..ViewConfig::default()
    })
    .unwrap();
    grid.refresh(rows).unwrap();
    settle(&mut rt);
    assert_eq!(names(&mut rt, "status")[0], "No results");
    let App { grid, rows, .. } = &mut rt.state;
    rows.0.clear();
    grid.refresh(rows).unwrap();
    settle(&mut rt);
    assert_eq!(names(&mut rt, "status")[0], "Nothing here yet");
}

#[test]
fn dgr030_only_the_visible_part_is_built() {
    let built = |rows: usize, columns: usize| {
        let cells: Vec<_> = (0..columns).map(|c| text(&format!("v{c}"))).collect();
        let rows = Rows(
            (0..rows)
                .map(|r| (Id::new(format!("{r}")), cells.clone()))
                .collect(),
        );
        let columns = (0..columns)
            .map(|c| column(c, &format!("Column {c}"), None))
            .collect();
        let mut grid = DataGridState::new("grid", columns);
        grid.refresh(&rows).unwrap();
        let rt = run(App {
            rows,
            grid,
            ..app()
        });
        assert!(rt.find("r/0/5").is_some(), "rows are built");
        rt.elements().len()
    };
    let (small, large) = (built(1_000, 20), built(20_000, 100));
    assert!(small > 100, "{small}");
    assert!(large <= small + 10, "{large} elements instead of {small}");
}

fn controls(app: &App, _: &mut Cx<App>) -> El {
    fn get(a: &App) -> &DataGridState {
        &a.grid
    }
    fn get_mut(a: &mut App) -> &mut DataGridState {
        &mut a.grid
    }
    fn rows(a: &App) -> &Rows {
        &a.rows
    }
    let kit = Kit::neutral(false);
    let emit = |a: &mut App, event, _: &mut _| a.events.push(event);
    rune_kit_extended::rune::col().children([
        ColumnManager::new(get, get_mut, rows)
            .on_event(emit)
            .build(app, &kit),
        FilterBar::new(get, get_mut, rows)
            .values_of([Id::new("c0")])
            .on_event(emit)
            .build(app, &kit),
    ])
}

fn run_controls() -> Runtime<App> {
    let mut rt = Runtime::new(app(), controls, (900.0, 700.0), Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

fn shown(rt: &Runtime<App>) -> Vec<String> {
    let views = rt.state.grid.views().into_iter().filter(|v| v.visible);
    views.map(|v| v.id.to_string()).collect()
}

#[test]
fn the_column_manager_sorts_by_several_columns() {
    let mut rt = run_controls();
    click(&mut rt, "grid/columns/c0/sort");
    click(&mut rt, "grid/columns/c1/sort");
    // The second press by keyboard, on the button that has the focus.
    press(&mut rt, Key::Enter);
    let sort = |id: &str, descending| SortSpec {
        column: Id::new(id),
        descending,
    };
    assert_eq!(
        rt.state.grid.config().sort,
        [sort("c0", false), sort("c1", true)]
    );
    assert_eq!(events(&mut rt).len(), 3, "one event for each step");
    let names = names(&mut rt, "button");
    assert!(
        names.contains(&"Sort by Amount: descending, place 2".to_owned()),
        "{names:?}"
    );
    click(&mut rt, "grid/columns/c0/sort");
    click(&mut rt, "grid/columns/c0/sort");
    assert_eq!(rt.state.grid.config().sort, [sort("c1", true)]);
}

#[test]
fn the_column_manager_moves_freezes_and_hides() {
    let mut rt = run_controls();
    click(&mut rt, "grid/columns/c0/later");
    assert_eq!(shown(&rt), ["c1", "c0", "c2"]);
    click(&mut rt, "grid/columns/c2/freeze");
    assert_eq!(shown(&rt), ["c2", "c1", "c0"]);
    events(&mut rt);
    click(&mut rt, "grid/columns/c1/earlier");
    assert_eq!(
        shown(&rt),
        ["c2", "c1", "c0"],
        "no column moves before a frozen one"
    );
    assert!(events(&mut rt).is_empty());
    for id in ["c2", "c1", "c0"] {
        click(&mut rt, &format!("grid/columns/{id}/show"));
    }
    assert_eq!(shown(&rt), ["c0"], "the last column stays");
}

#[test]
fn the_filter_bar_searches_and_filters_by_value() {
    let mut rt = run_controls();
    // Aachen, Berlin, Bonn in the order of the values.
    let boxes = names(&mut rt, "check-box");
    assert!(boxes.contains(&"Bonn, 2 rows".to_owned()), "{boxes:?}");
    let at = boxes
        .iter()
        .filter(|n| n.ends_with("rows"))
        .position(|n| n.starts_with("Bonn"));
    click(&mut rt, &format!("grid/filter/c0/{}", at.unwrap()));
    assert_eq!(rt.state.grid.plan().rows.len(), 2);
    assert!(
        names(&mut rt, "check-box").contains(&"Berlin, 1 rows".to_owned()),
        "others stay"
    );
    click(&mut rt, "grid/search");
    write(&mut rt, "0.1");
    assert_eq!(rt.state.grid.config().search, "0.1");
    assert_eq!(rt.state.grid.plan().rows.len(), 1);
    click(&mut rt, "grid/clear");
    assert_eq!(*rt.state.grid.config(), ViewConfig::default());
    assert_eq!(rt.state.grid.plan().rows.len(), 4);
}
