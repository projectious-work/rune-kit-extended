//! The data grid (`data-grid@v5`) without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "data-grid")]

use std::ops::Range;
use std::path::Path;

use rune_kit_extended::model::base::{Applied, Id, Loadable, RequestId};
use rune_kit_extended::model::grid::{
    Aggregate, CellValue, ColumnSpec, ColumnView, Decimal, Delimiter, Editor, Filter, FilterSpec,
    RowSource, SortSpec, ViewConfig, WriteOptions,
};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{
    ClipboardContent, Color, Cx, El, Env, Key, KeyEvent, Mods, Runtime, TextEdit, col,
};
use rune_kit_extended::rune_kit::{Button, Kit, KitExt, TextInput};
use rune_kit_extended::view::grid::{
    ColumnManager, DataGrid, DataGridEvent, DataGridState, FilterBar,
};
use rune_kit_extended::view::tokens::GridTokens;
use serde_json::Value;

/// The rows, and which part of them is there.
struct Rows(Vec<(Id, Vec<CellValue>)>, Range<usize>);

impl RowSource for Rows {
    fn len(&self) -> usize {
        self.0.len()
    }
    fn is_loaded(&self, row: usize) -> bool {
        self.1.contains(&row)
    }
    fn id(&self, row: usize) -> &Id {
        &self.0[row].0
    }
    fn value(&self, row: usize, column: &Id) -> CellValue {
        READS.set(READS.get() + 1);
        let at = column
            .as_str()
            .strip_prefix('c')
            .and_then(|n| n.parse::<usize>().ok());
        let cells = &self.0[row].1;
        at.and_then(|at| cells.get(at).cloned())
            .unwrap_or(CellValue::Missing)
    }
}

thread_local! {
    /// How often a value of the rows was asked for.
    static READS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

struct App {
    rows: Rows,
    grid: DataGridState,
    accept: bool,
    pending: Vec<Id>,
    data: Loadable<()>,
    dark: bool,
    /// Whether the host draws, writes and edits in its own way.
    own: bool,
    events: Vec<DataGridEvent>,
    /// The tokens of a theme, if it has its own.
    tokens: Option<GridTokens>,
    /// The field of the page, and what the grid said to each paste of the root.
    note: TextEdit,
    taken: Vec<bool>,
}

/// The grid as the host of this file sets it up.
fn orders(app: &App) -> DataGrid<App, Rows> {
    let grid = DataGrid::new(
        "Orders",
        |a: &App| &a.grid,
        |a: &mut App| &mut a.grid,
        |a: &App| &a.rows,
    )
    .pending(app.pending.clone())
    .data(app.data.clone())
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
    });
    if app.own {
        grid.editor(Id::new("c2"), |_, kit, edit| {
            Button::new("Done")
                .on_press(edit.commit(text("done")))
                .build(kit)
        })
        .render(|column, value, _| {
            (column.as_str() == "c2")
                .then(|| rune_kit_extended::rune::text(format!("<{value}>")).key("own"))
        })
        .format(|_, value| value.to_string().replace("10.00", "10,00"))
    } else {
        grid
    }
}

/// The grid as the root of the window.
fn view(app: &App, _: &mut Cx<App>) -> El {
    orders(app).build(app, &kit_of(app))
}

fn kit_of(app: &App) -> Kit {
    let kit = Kit::neutral(app.dark);
    match &app.tokens {
        Some(tokens) => kit.with_ext(tokens.clone()),
        None => kit,
    }
}

/// The grid as part of a page, as a host has it: below a field and above a button.
fn page(app: &App, _: &mut Cx<App>) -> El {
    let kit = kit_of(app);
    col()
        .size(800.0, 400.0)
        .on_paste(|a: &mut App, text, tx| {
            let taken = orders(a).take_paste(a, text, tx);
            a.taken.push(taken);
        })
        .child(
            TextInput::new(&app.note)
                .on_edit(|a: &mut App| &mut a.note)
                .build(&kit)
                .key("note"),
        )
        .child(orders(app).build(app, &kit))
        .child(Button::new("Elsewhere").build(&kit).key("elsewhere"))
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
    let rows = Rows(rows.into(), 0..usize::MAX);
    let mut grid = DataGridState::new("grid", columns);
    grid.refresh(&rows).unwrap();
    App {
        rows,
        grid,
        accept: true,
        pending: Vec::new(),
        data: Loadable::Ready(()),
        own: false,
        dark: false,
        events: Vec::new(),
        tokens: None,
        note: TextEdit::new(""),
        taken: Vec::new(),
    }
}

fn run(app: App) -> Runtime<App> {
    let mut rt = Runtime::new(app, view, (800.0, 400.0), Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

fn nested(app: App) -> Runtime<App> {
    let mut rt = Runtime::new(app, page, (800.0, 400.0), Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

fn settle(rt: &mut Runtime<App>) {
    rt.invalidate();
    for _ in 0..4 {
        rt.frame(1.0 / 60.0);
    }
}

/// Waits until the table has made room for a message.
fn rest(rt: &mut Runtime<App>) {
    for _ in 0..40 {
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
    click(&mut rt, "r/0/c/c0");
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
        click(&mut rt, "r/0/a/c0");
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
    click(&mut rt, "r/0/a/c0");
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Enter);
    write(&mut rt, "abc");
    press(&mut rt, Key::Enter);
    assert!(changes(&mut rt).is_empty());
    assert!(rt.find("grid/notice").is_some(), "the error is shown");
    rest(&mut rt);
    let [_, y, _, h] = rt.presented("grid/notice").unwrap().0;
    let top = rt.presented("grid").unwrap().0[1];
    assert!(
        h >= 24.0 && top >= y + h,
        "the error at {y} is {h} high, the table begins at {top}"
    );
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
    click(&mut rt, "r/0/b/c0");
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
    for name in ["Bonn (2)", "7.1", "City", "Amount"] {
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
            0..usize::MAX,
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
    let (small, large) = (built(1_000, 20), built(100_000, 100));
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
            .export(Delimiter::Csv)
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
    click(&mut rt, "grid/columns/column/c0/sort");
    click(&mut rt, "grid/columns/column/c1/sort");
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
    click(&mut rt, "grid/columns/column/c0/sort");
    click(&mut rt, "grid/columns/column/c0/sort");
    assert_eq!(rt.state.grid.config().sort, [sort("c1", true)]);
}

#[test]
fn the_column_manager_moves_freezes_and_hides() {
    let mut rt = run_controls();
    click(&mut rt, "grid/columns/column/c0/later");
    assert_eq!(shown(&rt), ["c1", "c0", "c2"]);
    click(&mut rt, "grid/columns/column/c2/freeze");
    assert_eq!(shown(&rt), ["c2", "c1", "c0"]);
    events(&mut rt);
    click(&mut rt, "grid/columns/column/c1/earlier");
    assert_eq!(
        shown(&rt),
        ["c2", "c1", "c0"],
        "no column moves before a frozen one"
    );
    assert!(events(&mut rt).is_empty());
    for id in ["c2", "c1", "c0"] {
        click(&mut rt, &format!("grid/columns/column/{id}/show"));
    }
    assert_eq!(shown(&rt), ["c0"], "the last column stays");
}

#[test]
fn the_filter_bar_searches_and_filters_by_value() {
    let mut rt = run_controls();
    // Aachen, Berlin, Bonn in the order of the values.
    let boxes = names(&mut rt, "check-box");
    assert!(boxes.contains(&"Bonn (2)".to_owned()), "{boxes:?}");
    let at = boxes
        .iter()
        .filter(|n| n.ends_with(')'))
        .position(|n| n.starts_with("Bonn"));
    click(&mut rt, &format!("grid/filter/c0/{}", at.unwrap()));
    assert_eq!(rt.state.grid.plan().rows.len(), 2);
    assert!(
        names(&mut rt, "check-box").contains(&"Berlin (1)".to_owned()),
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

#[test]
fn dgr036_the_host_draws_writes_and_edits_its_own_way() {
    let mut rt = run(App { own: true, ..app() });
    assert!(names(&mut rt, "grid-cell").contains(&"10,00".to_owned()));
    assert!(rt.find("own").is_some());
    click(&mut rt, "r/0/a/c0");
    press(&mut rt, Key::End);
    press(&mut rt, Key::Enter);
    click(&mut rt, "grid/editor");
    assert_eq!(changes(&mut rt), [["a.c2 x>done"]]);
    assert!(rt.find("grid/editor").is_none());
    press(&mut rt, Key::Enter);
    press(&mut rt, Key::Escape);
    assert!(rt.find("grid/editor").is_none() && changes(&mut rt).is_empty());
}

#[test]
fn dgr038_the_host_says_whether_the_data_is_there() {
    let mut rt = run(App {
        data: Loadable::Loading,
        ..app()
    });
    assert!(names(&mut rt, "status")[0].contains("Loading"));
    rt.state.data = Loadable::Failed("no network".into());
    settle(&mut rt);
    assert!(rt.find("grid").is_none());
    assert!(format!("{:?}", nodes(&mut rt)).contains("no network"));
}

#[test]
fn the_filter_bar_exports_what_is_shown() {
    let mut rt = run_controls();
    rt.state.rows.0[0].1[0] = text("=1+1");
    click(&mut rt, "grid/columns/column/c2/show");
    events(&mut rt);
    click(&mut rt, "grid/export");
    let text = "City,Amount\r\n'=1+1,10.00\r\nAachen,2.50\r\nBonn,7\r\nBonn,0.1\r\n".into();
    assert_eq!(events(&mut rt), [DataGridEvent::Export { text }]);
}

fn provider() -> Runtime<App> {
    let row = |r: usize| (Id::new(format!("{r}")), vec![text("v")]);
    let rows = Rows((0..5_000).map(row).collect(), 0..0);
    let mut grid = DataGridState::new("grid", vec![column(0, "City", None)]).provided();
    grid.refresh(&rows).unwrap();
    run(App {
        rows,
        grid,
        ..app()
    })
}

fn needed(id: u64, first: usize, count: usize) -> DataGridEvent {
    DataGridEvent::RowsNeeded {
        request_id: RequestId(id),
        first,
        count,
    }
}

#[test]
fn dgr037_and_dgr008_a_provider_is_asked_once_and_late_answers_are_stale() {
    let mut rt = provider();
    assert_eq!(
        events(&mut rt),
        [needed(1, 0, 100)],
        "one request for the whole view"
    );
    settle(&mut rt);
    assert!(events(&mut rt).is_empty());
    // Far away before the answer comes.
    rt.wheel(400.0, 200.0, -60_000.0);
    for _ in 0..60 {
        settle(&mut rt);
    }
    let all = events(&mut rt);
    let mut open = 1;
    for pair in all.chunks(2) {
        let [
            DataGridEvent::Cancelled { request_id },
            DataGridEvent::RowsNeeded {
                request_id: next, ..
            },
        ] = pair
        else {
            panic!("{all:?}");
        };
        assert_eq!(request_id.0, open);
        open = next.0;
    }
    assert!(open > 1, "scrolling asks for other rows");
    let App { grid, .. } = &mut rt.state;
    assert_eq!(grid.answer(RequestId(1)), Applied::Stale);
    let Some(DataGridEvent::RowsNeeded { first, count, .. }) = all.last() else {
        panic!()
    };
    assert_eq!(grid.answer(RequestId(open)), Applied::Accepted);
    assert_eq!(
        grid.answer(RequestId(open)),
        Applied::Stale,
        "an answer counts once"
    );
    rt.state.rows.1 = *first..first + count;
    let App { grid, rows, .. } = &mut rt.state;
    grid.refresh(rows).unwrap();
    settle(&mut rt);
    assert!(events(&mut rt).is_empty(), "every row in view is there");
    assert!(names(&mut rt, "grid-cell").iter().all(|n| n == "v"));
}

#[test]
fn dgr037_a_new_arrangement_asks_the_provider_again() {
    let mut rt = provider();
    events(&mut rt);
    click(&mut rt, "c0");
    let all = events(&mut rt);
    let [
        DataGridEvent::Cancelled { .. },
        DataGridEvent::ConfigChanged(config),
        again,
    ] = &all[..]
    else {
        panic!("{all:?}");
    };
    assert_eq!(config.sort.len(), 1);
    assert_eq!(*again, needed(2, 0, 100));
}

#[test]
fn dgr009_a_wrong_arrangement_leaves_the_state_unchanged() {
    let mut grid = app().grid;
    let view = |id: &str, width| ColumnView {
        id: Id::new(id),
        visible: true,
        width,
        frozen: false,
    };
    let columns = |columns| ViewConfig {
        columns,
        ..ViewConfig::default()
    };
    for (config, code) in [
        (
            ViewConfig {
                schema_version: 99,
                ..ViewConfig::default()
            },
            "unsupported_version",
        ),
        (columns(vec![view("c0", f32::INFINITY)]), "non_finite"),
        (
            columns(vec![view("c0", 9.0), view("c0", 9.0)]),
            "duplicate_id",
        ),
        (
            ViewConfig {
                group: vec![Id::new("zz")],
                ..ViewConfig::default()
            },
            "unknown_id",
        ),
        (
            ViewConfig {
                group: vec![Id::new("c0"), Id::new("c0")],
                ..ViewConfig::default()
            },
            "duplicate_id",
        ),
    ] {
        assert_eq!(grid.set_config(config).unwrap_err().code(), code);
        assert_eq!(*grid.config(), ViewConfig::default());
    }
}

#[cfg(feature = "serde")]
#[test]
fn dgr009_a_stored_arrangement_is_checked_before_it_is_used() {
    let newer = r#"{"schema_version":99,"anything":true}"#;
    let error = serde_json::from_str::<ViewConfig>(newer)
        .unwrap_err()
        .to_string();
    assert!(error.contains("unsupported_version 99"), "{error}");
    let stored = r#"{"schema_version":1,"sort":[{"column":"gone","descending":true}],"filters":[],
        "search":"","group":[],"columns":[]}"#;
    let mut grid = app().grid;
    let config: ViewConfig = serde_json::from_str(stored).unwrap();
    assert_eq!(grid.set_config(config).unwrap_err().code(), "unknown_id");
    assert_eq!(*grid.config(), ViewConfig::default());
}

/// A width may come from a file, so no finite width may stop the grid.
#[test]
fn dgr009_any_finite_width_can_be_drawn() {
    for width in [f32::MIN, -1.0, 0.0, f32::MAX] {
        let mut rt = run(app());
        let columns = ["c0", "c1", "c2"].map(|id| ColumnView {
            id: Id::new(id),
            visible: true,
            width,
            frozen: id == "c0",
        });
        let config = ViewConfig {
            columns: columns.to_vec(),
            ..ViewConfig::default()
        };
        rt.state.grid.set_config(config).unwrap();
        let used = rt.state.grid.config().columns.iter().map(|c| c.width);
        assert_eq!(
            used.collect::<Vec<_>>(),
            [width.clamp(24.0, 4000.0); 3],
            "a width outside the bounds becomes the nearest one inside"
        );
        rt.invalidate();
        settle(&mut rt);
        click(&mut rt, "r/0/c/c0");
        for _ in 0..3 {
            rt.key(KeyEvent {
                key: Key::Right,
                mods: Mods::default(),
            });
            settle(&mut rt);
        }
    }
}

const SIZE: (u32, u32) = (800, 400);

/// The picture as RGBA bytes.
fn picture(rt: &mut Runtime<App>) -> Vec<u8> {
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let scene = Scene::new(
        &rt.instances,
        &rt.text.atlas,
        &rt.images,
        SIZE,
        rt.clear_color(),
    )
    .srgb_blend(true)
    .fade_stops(rt.fade_stops())
    // Without these nothing that scrolls is clipped.
    .spatial_nodes(rt.spatial_nodes());
    let mut pixels = vec![0_u8; (SIZE.0 * SIZE.1 * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, SIZE.0, SIZE.1));
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    pixels
}

// The rule against file access protects the library; a test may write its pictures.
#[allow(clippy::disallowed_methods)]
fn save(folder: &Path, name: &str, bytes: &[u8]) {
    std::fs::create_dir_all(folder).unwrap();
    std::fs::write(folder.join(name), bytes).unwrap();
}

fn press_with(rt: &mut Runtime<App>, key: Key, mods: Mods) {
    rt.key(KeyEvent { key, mods });
    settle(rt);
}

#[test]
fn dgr039_the_keys_of_the_grid() {
    let mut rt = run(app());
    click(&mut rt, "r/0/b/c0");
    let cursor = |rt: &Runtime<App>| {
        let (row, column) = rt.state.grid.cursor().unwrap();
        format!("{row}.{column}")
    };
    let mut seen = vec![cursor(&rt)];
    for key in [
        Key::Right,
        Key::End,
        Key::Home,
        Key::Down,
        Key::Up,
        Key::PageDown,
        Key::PageUp,
    ] {
        press(&mut rt, key);
        seen.push(cursor(&rt));
    }
    assert_eq!(
        seen,
        [
            "b.c0", "b.c1", "b.c2", "b.c0", "c.c0", "b.c0", "d.c0", "a.c0"
        ]
    );
    let ctrl = Mods {
        ctrl: true,
        ..Mods::default()
    };
    press_with(&mut rt, Key::End, ctrl);
    assert_eq!(cursor(&rt), "d.c0");
    press_with(&mut rt, Key::Home, ctrl);
    assert_eq!(cursor(&rt), "a.c0");
    press_with(
        &mut rt,
        Key::Down,
        Mods {
            shift: true,
            ..Mods::default()
        },
    );
    assert_eq!(ids(&rt.state.grid.selection()), ["a", "b"]);
    press(&mut rt, Key::Text(" ".into()));
    assert_eq!(
        ids(&rt.state.grid.selection()),
        ["b"],
        "the row of the cursor"
    );
    press_with(&mut rt, Key::Command('c'), ctrl);
    let copied = rt.take_copy_request().unwrap();
    assert_eq!(copied.content().text().trim_end(), "Aachen\t2.50\tx");
}

/// The last selection that the grid reported since the last call.
fn reported(rt: &mut Runtime<App>) -> Option<Vec<String>> {
    let mut all = events(rt).into_iter().filter_map(|e| match e {
        DataGridEvent::SelectionChanged(rows) => {
            Some(ids(&rows).iter().map(ToString::to_string).collect())
        }
        _ => None,
    });
    all.next_back()
}

#[test]
fn dgr040_every_change_of_the_selection_is_reported() {
    let ctrl = Mods {
        ctrl: true,
        cmd: true,
        ..Mods::default()
    };
    let mut rt = run(app());
    click(&mut rt, "r/0/b/c0");
    assert_eq!(reported(&mut rt).unwrap(), ["b"]);

    press_with(&mut rt, Key::Command('a'), ctrl);
    let all = reported(&mut rt).unwrap();
    assert_eq!(all.len(), 4);
    assert_eq!(
        all,
        ids(&rt.state.grid.selection()),
        "what the table selected"
    );
    press_with(&mut rt, Key::Command('a'), ctrl);
    assert_eq!(reported(&mut rt), None, "nothing changed");

    press(&mut rt, Key::Escape);
    assert_eq!(reported(&mut rt).unwrap(), ["b"], "back to the cursor");
    press(&mut rt, Key::Text(" ".into()));
    assert_eq!(reported(&mut rt), None);

    // The selected row is filtered out: Escape lets it go and says so.
    let filter = FilterSpec {
        column: Id::new("c0"),
        filter: Filter::Contains("Bonn".into()),
    };
    let App { rows, grid, .. } = &mut rt.state;
    let config = ViewConfig {
        filters: vec![filter],
        ..ViewConfig::default()
    };
    grid.set_config(config).unwrap();
    grid.refresh(rows).unwrap();
    rt.invalidate();
    settle(&mut rt);
    press(&mut rt, Key::Escape);
    assert_eq!(reported(&mut rt).unwrap(), Vec::<String>::new());
    assert!(rt.state.grid.selection().is_empty());
}

#[test]
fn the_grid_is_drawn_in_light_and_dark() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/grid");
    for dark in [false, true] {
        let mut rt = run(App {
            dark,
            pending: vec![Id::new("c")],
            ..app()
        });
        let App { grid, rows, .. } = &mut rt.state;
        let sort = vec![SortSpec {
            column: Id::new("c1"),
            descending: true,
        }];
        grid.set_config(ViewConfig {
            sort,
            group: vec![Id::new("c0")],
            ..ViewConfig::default()
        })
        .unwrap();
        grid.refresh(rows).unwrap();
        settle(&mut rt);
        click(&mut rt, "r/0/d/c0");
        press(&mut rt, Key::End);
        for editing in [false, true] {
            if editing {
                press(&mut rt, Key::Left);
                press(&mut rt, Key::Enter);
                write(&mut rt, "abc");
                press(&mut rt, Key::Enter);
            }
            rest(&mut rt);
            let pixels = picture(&mut rt);
            let png = rune_kit_extended::rune::image::encode_png_rgba8(SIZE.0, SIZE.1, &pixels);
            save(
                &folder,
                &format!("{}-{editing}.png", if dark { "dark" } else { "light" }),
                &png.unwrap(),
            );
        }
    }
}

#[test]
fn dgr030_a_narrow_grid_leaves_its_neighbor_alone() {
    let beside = |app: &App, cx: &mut Cx<App>| {
        rune_kit_extended::rune::row().size(300.0, 300.0).children([
            view(app, cx),
            rune_kit_extended::rune::el()
                .key("beside")
                .w(120.0)
                .h(300.0),
        ])
    };
    let mut rt = Runtime::new(app(), beside, (300.0, 300.0), Env::new(false, 1.0));
    settle(&mut rt);
    let place = |key: &str| rt.presented(key).unwrap().0;
    let neighbor = place("beside");
    assert!(neighbor[0] + neighbor[2] <= 300.5, "{neighbor:?}");
    // Wider columns scroll inside the table, whose own box stays narrow.
    for key in ["grid/root", "grid"] {
        let part = place(key);
        assert!(part[2] > 100.0, "{key} {part:?}");
        assert!(
            part[0] + part[2] <= neighbor[0] + 0.5,
            "{key} {part:?} {neighbor:?}"
        );
    }
}

const CTRL: Mods = Mods {
    cmd: false,
    ctrl: true,
    shift: false,
    alt: false,
    logo: false,
};

/// Presses the paste keys and answers the read of the clipboard with this text; the number of
/// reads that were asked for.
fn paste_keys(rt: &mut Runtime<App>, text: &str) -> usize {
    press_with(rt, Key::Command('v'), CTRL);
    let reads = rt.take_clipboard_read_requests();
    for read in &reads {
        rt.complete_clipboard_read(read.id, ClipboardContent::new(text));
    }
    settle(rt);
    reads.len()
}

#[test]
fn dgr034_the_paste_keys_work_in_a_grid_inside_a_page() {
    let mut rt = nested(app());
    click(&mut rt, "r/0/b/c0");
    events(&mut rt);
    assert_eq!(paste_keys(&mut rt, "Ulm\t4"), 1);
    assert_eq!(changes(&mut rt), [["b.c0 Aachen>Ulm", "b.c1 2.50>4"]]);
}

#[test]
fn dgr034_a_paste_into_a_field_of_the_page_stays_there() {
    let mut rt = nested(app());
    click(&mut rt, "r/0/b/c0");
    click(&mut rt, "note");
    events(&mut rt);
    assert_eq!(paste_keys(&mut rt, "Ulm"), 0, "the grid reads nothing");
    paste(&mut rt, "Ulm");
    assert_eq!(rt.state.note.text, "Ulm");
    assert!(changes(&mut rt).is_empty());
    assert!(rt.state.taken.is_empty(), "the field has it");
}

#[test]
fn dgr034_the_host_hands_a_paste_of_its_root_to_the_grid() {
    let mut rt = nested(app());
    click(&mut rt, "r/0/b/c0");
    events(&mut rt);
    paste(&mut rt, "Ulm");
    assert_eq!(changes(&mut rt), [["b.c0 Aachen>Ulm"]]);
    click(&mut rt, "elsewhere");
    events(&mut rt);
    paste(&mut rt, "Kiel");
    assert!(changes(&mut rt).is_empty(), "the focus is not in the grid");
    assert_eq!(rt.state.taken, [true, false]);
}

/// Presses the pointer on the middle of an element, once or twice.
fn point(rt: &mut Runtime<App>, key: &str, times: u8) {
    let (x, y) = rt.find(key).unwrap_or_else(|| panic!("no element {key}"));
    for _ in 0..times {
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
    }
    settle(rt);
}

fn cursor(rt: &Runtime<App>) -> String {
    let (row, column) = rt.state.grid.cursor().unwrap();
    format!("{row}.{column}")
}

#[test]
fn dgr032_a_press_on_a_cell_puts_the_cursor_there() {
    let mut rt = nested(app());
    point(&mut rt, "r/0/b/c1", 1);
    assert_eq!(cursor(&rt), "b.c1");
    events(&mut rt);
    assert_eq!(paste_keys(&mut rt, "7"), 1);
    assert_eq!(changes(&mut rt), [["b.c1 2.50>7"]]);
    point(&mut rt, "r/0/d/c0", 1);
    assert_eq!(cursor(&rt), "d.c0");
}

#[test]
fn dgr033_a_double_press_opens_the_editor_of_that_cell() {
    let mut rt = nested(app());
    point(&mut rt, "r/0/c/c1", 2);
    write(&mut rt, "9");
    press(&mut rt, Key::Enter);
    assert_eq!(changes(&mut rt), [["c.c1 7>9"]]);
}

/// A grid of 100 columns that is wider than the window, inside a page.
fn wide(frozen: usize) -> Runtime<App> {
    let columns: Vec<ColumnSpec> = (0..100)
        .map(|at| column(at, &format!("C{at}"), Some(Editor::Text)))
        .collect();
    let row = |r: usize| (Id::new(format!("{r}")), vec![text("v"); 100]);
    let rows = Rows((0..20).map(row).collect(), 0..usize::MAX);
    let mut grid = DataGridState::new("grid", columns);
    let views = (0..frozen).map(|at| ColumnView {
        id: Id::new(format!("c{at}")),
        visible: true,
        width: 140.0,
        frozen: true,
    });
    grid.set_config(ViewConfig {
        columns: views.collect(),
        ..ViewConfig::default()
    })
    .unwrap();
    grid.refresh(&rows).unwrap();
    let mut rt = nested(App {
        rows,
        grid,
        ..app()
    });
    point(&mut rt, "r/0/0/c0", 1);
    rt
}

/// Whether the cell of the cursor, or the editor, is in view beside the frozen columns.
#[track_caller]
fn in_view(rt: &mut Runtime<App>, key: &str, frozen: f32) {
    rest(rt);
    let frame = rt.presented("grid/root").unwrap().0;
    let cell = rt
        .presented(key)
        .unwrap_or_else(|| panic!("{key} is not built"))
        .0;
    let (left, right) = (frame[0] + frozen, frame[0] + frame[2]);
    assert!(
        cell[0] >= left - 1.0 && cell[0] + cell[2] <= right + 1.0,
        "{key} at {} to {}, the room is {left} to {right}",
        cell[0],
        cell[0] + cell[2]
    );
}

#[test]
fn dgr039_the_cursor_stays_in_view_in_a_wide_grid() {
    let mut rt = wide(0);
    press(&mut rt, Key::End);
    in_view(&mut rt, "r/0/0/c99", 0.0);
    press(&mut rt, Key::Left);
    in_view(&mut rt, "r/0/0/c98", 0.0);
    press(&mut rt, Key::Home);
    in_view(&mut rt, "r/0/0/c0", 0.0);
    for at in 1..12 {
        press(&mut rt, Key::Right);
        in_view(&mut rt, &format!("r/0/0/c{at}"), 0.0);
    }
    press(&mut rt, Key::End);
    rest(&mut rt);
    press(&mut rt, Key::Enter);
    in_view(&mut rt, "grid/editor", 0.0);
}

#[test]
fn dgr039_the_cursor_stays_clear_of_frozen_columns() {
    let mut rt = wide(2);
    press(&mut rt, Key::End);
    in_view(&mut rt, "r/0/0/c99", 280.0);
    for at in (90..99).rev() {
        press(&mut rt, Key::Left);
        in_view(&mut rt, &format!("r/0/0/c{at}"), 280.0);
    }
    press(&mut rt, Key::Home);
    in_view(&mut rt, "r/0/0/c0", 0.0);
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Right);
    in_view(&mut rt, "r/0/0/c2", 280.0);
}

/// The open editor of `row` in the first or second column, with `entry` typed over its value.
fn editing(column: &str, entry: &str) -> Runtime<App> {
    let mut rt = nested(app());
    point(&mut rt, &format!("r/0/a/{column}"), 2);
    write(&mut rt, entry);
    events(&mut rt);
    rt
}

#[test]
fn dgr033_a_press_elsewhere_proposes_a_readable_entry() {
    for target in ["r/0/c/c0", "elsewhere"] {
        let mut rt = editing("c0", "Ulm");
        point(&mut rt, target, 1);
        assert_eq!(changes(&mut rt), [["a.c0 Berlin>Ulm"]], "{target}");
        assert!(rt.find("grid/editor").is_none(), "{target}");
    }
    // The grid has its keys again.
    let mut rt = editing("c0", "Ulm");
    point(&mut rt, "r/0/c/c0", 1);
    press(&mut rt, Key::Down);
    assert_eq!(cursor(&rt), "d.c0");
}

#[test]
fn dgr033_a_press_elsewhere_keeps_an_entry_that_cannot_be_read() {
    for target in ["r/0/c/c0", "elsewhere"] {
        let mut rt = editing("c1", "much");
        point(&mut rt, target, 1);
        assert!(changes(&mut rt).is_empty(), "{target}");
        assert!(rt.find("grid/editor").is_some(), "{target}");
        assert_eq!(names(&mut rt, "alert").len(), 1, "{target}");
        assert_eq!(cursor(&rt), "a.c1", "{target}");
    }
    // Escape still ends it, and Enter edits nothing else.
    let mut rt = editing("c1", "much");
    point(&mut rt, "r/0/c/c0", 1);
    press(&mut rt, Key::Escape);
    assert!(rt.find("grid/editor").is_none());
    assert!(changes(&mut rt).is_empty());
}

#[test]
fn dgr033_opening_and_closing_an_empty_text_proposes_nothing() {
    let mut app = app();
    app.rows.0[0].1[0] = text("");
    let mut rt = nested(app);
    point(&mut rt, "r/0/a/c0", 2);
    press(&mut rt, Key::Enter);
    assert!(rt.find("grid/editor").is_none());
    assert!(changes(&mut rt).is_empty());
}

/// The host stores another value while an editor is open, as a second user would cause it.
fn store(rt: &mut Runtime<App>, column: usize, value: CellValue) {
    let App { grid, rows, .. } = &mut rt.state;
    rows.0[0].1[column] = value;
    grid.refresh(rows).unwrap();
    settle(rt);
}

#[test]
fn dgr033_an_untouched_entry_never_reverts_a_newer_value() {
    for end in ["enter", "tab", "press"] {
        let mut rt = nested(app());
        point(&mut rt, "r/0/a/c1", 2);
        store(&mut rt, 1, money("7"));
        match end {
            "enter" => press(&mut rt, Key::Enter),
            "tab" => press(&mut rt, Key::Tab),
            _ => point(&mut rt, "r/0/c/c0", 1),
        }
        assert!(rt.find("grid/editor").is_none(), "{end}");
        assert!(changes(&mut rt).is_empty(), "{end}");
    }
}

#[test]
fn dgr033_a_typed_entry_carries_the_value_that_the_user_saw() {
    let mut rt = run(App {
        accept: false,
        ..app()
    });
    point(&mut rt, "r/0/a/c1", 2);
    write(&mut rt, "8");
    store(&mut rt, 1, money("7"));
    press(&mut rt, Key::Enter);
    assert_eq!(changes(&mut rt), [["a.c1 10.00>8"]]);
}

#[test]
fn dgr033_an_editor_of_the_host_carries_the_value_it_was_opened_on() {
    // The editor of this host always commits "done".
    for (opened, stored, proposed) in [
        ("x", "y", Some("a.c2 x>done")),
        ("x", "done", Some("a.c2 x>done")),
        ("done", "y", None),
    ] {
        let mut app = App {
            own: true,
            accept: false,
            ..app()
        };
        app.rows.0[0].1[2] = text(opened);
        let mut rt = run(app);
        click(&mut rt, "r/0/a/c0");
        press(&mut rt, Key::End);
        press(&mut rt, Key::Enter);
        store(&mut rt, 2, text(stored));
        click(&mut rt, "grid/editor");
        let expected: Vec<_> = proposed.map(|p| vec![p.to_owned()]).into_iter().collect();
        assert_eq!(changes(&mut rt), expected, "{opened} {stored}");
    }
}

#[test]
fn dgr033_a_paste_after_new_data_carries_the_present_value() {
    let mut rt = run(app());
    click(&mut rt, "r/0/a/c0");
    store(&mut rt, 0, text("Ulm"));
    paste(&mut rt, "Hof");
    assert_eq!(changes(&mut rt), [["a.c0 Ulm>Hof"]]);
}

fn filters(app: &App, _: &mut Cx<App>) -> El {
    let bar = FilterBar::new(
        |a: &App| &a.grid,
        |a: &mut App| &mut a.grid,
        |a: &App| &a.rows,
    )
    .values_of([Id::new("c0"), Id::new("c0/0")]);
    bar.build(app, &kit_of(app))
}

#[test]
fn filter_lists_of_columns_with_slashes_have_their_own_keys() {
    let mut app = app();
    let mut nested = column(1, "Nested", None);
    nested.id = Id::new("c0/0");
    app.grid = DataGridState::new("grid", vec![column(0, "City", None), nested]);
    app.grid.refresh(&app.rows).unwrap();
    let mut rt = Runtime::new(app, filters, (800.0, 600.0), Env::new(false, 1.0));
    settle(&mut rt);
    let mut seen = std::collections::BTreeSet::new();
    let keys = rt.elements().into_iter().filter_map(|e| e.key);
    let twice: Vec<_> = keys
        .filter(|k| k.starts_with("grid/filter") && !seen.insert(k.clone()))
        .collect();
    assert!(seen.iter().any(|k| k == "grid/filter/c0"), "{seen:?}");
    assert_eq!(twice, Vec::<String>::new());
}

fn width(rt: &Runtime<App>, column: &str) -> f32 {
    let views = rt.state.grid.views();
    views
        .iter()
        .find(|v| v.id.as_str() == column)
        .unwrap()
        .width
}

/// How wide a column is drawn.
fn drawn(rt: &Runtime<App>, column: &str) -> f32 {
    let path = format!("/header/{column}");
    let all = rt.elements();
    all.iter().find(|e| e.path.ends_with(&path)).unwrap().rect[2]
}

#[test]
fn dgr051_columns_share_the_width_until_one_is_changed() {
    let columns = ["c0", "c1", "c2"];
    let mut rt = nested(app());
    rest(&mut rt);
    let mut grid = rt.elements().into_iter();
    let grid = grid.rfind(|e| e.key.as_deref() == Some("grid/root"));
    let grid = grid.unwrap().rect[2];
    let all = |rt: &Runtime<App>| columns.map(|c| drawn(rt, c));
    let shared: f32 = all(&rt).iter().sum();
    assert!((grid - shared).abs() <= 3.0, "{shared} of {grid}");
    // The arrangement that a host stores knows nothing of it.
    assert!(columns.iter().all(|c| width(&rt, c) == 140.0));
    let before = all(&rt);
    let at = divider(&mut rt, "c0");
    drag(&mut rt, at, -40.0);
    rest(&mut rt);
    assert_eq!(all(&rt), [before[0] - 40.0, before[1], before[2]]);
    assert_eq!(columns.map(|c| width(&rt, c)), all(&rt));
}

/// The arrangements that the grid reported.
fn arranged(rt: &mut Runtime<App>) -> usize {
    events(rt)
        .iter()
        .filter(|e| matches!(e, DataGridEvent::ConfigChanged(_)))
        .count()
}

/// The middle of the divider at the end of a column.
fn divider(rt: &mut Runtime<App>, column: &str) -> (f32, f32) {
    rt.find(&format!("header/{column}/resize")).unwrap()
}

fn drag(rt: &mut Runtime<App>, from: (f32, f32), by: f32) {
    rt.pointer_down(from.0, from.1);
    settle(rt);
    for step in [0.5, 1.0] {
        rt.pointer_move(from.0 + by * step, from.1);
        settle(rt);
    }
    rt.pointer_up(from.0 + by, from.1);
    settle(rt);
}

#[test]
fn dgr032_a_column_is_resized_by_pointer_and_reset_is_reported() {
    let mut rt = nested(app());
    rest(&mut rt);
    let before = drawn(&rt, "c0");
    let at = divider(&mut rt, "c0");
    drag(&mut rt, at, 40.0);
    assert_eq!(width(&rt, "c0"), before + 40.0);
    assert_eq!(arranged(&mut rt), 1);
    let (x, y) = divider(&mut rt, "c0");
    for _ in 0..2 {
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
    }
    settle(&mut rt);
    assert_eq!(width(&rt, "c0"), 140.0);
    assert_eq!(arranged(&mut rt), 1);
}

#[test]
fn dgr032_a_column_is_resized_and_reset_by_keyboard() {
    let mut rt = nested(app());
    let at = divider(&mut rt, "c0");
    // A press gives the divider the focus.
    drag(&mut rt, at, 0.0);
    events(&mut rt);
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Tab);
    assert!(width(&rt, "c0") > 140.0, "{}", width(&rt, "c0"));
    assert_eq!(arranged(&mut rt), 1);
    let at = divider(&mut rt, "c0");
    drag(&mut rt, at, 0.0);
    events(&mut rt);
    press(&mut rt, Key::Enter);
    assert_eq!(width(&rt, "c0"), 140.0);
    assert_eq!(arranged(&mut rt), 1);
}

#[test]
fn dgr032_a_column_is_dragged_to_another_place() {
    let mut rt = nested(app());
    rest(&mut rt);
    let from = rt.find("header/c0/inner/title").unwrap();
    let by = drawn(&rt, "c0") * 1.4;
    drag(&mut rt, from, by);
    let order: Vec<String> = rt
        .state
        .grid
        .views()
        .iter()
        .map(|v| v.id.to_string())
        .collect();
    assert_eq!(order, ["c1", "c0", "c2"]);
    assert_eq!(arranged(&mut rt), 1);
}

#[test]
fn dgr040_the_same_selection_is_reported_once() {
    let mut rt = nested(app());
    point(&mut rt, "r/0/b/c0", 1);
    assert_eq!(reported(&mut rt).unwrap(), ["b"]);
    point(&mut rt, "r/0/b/c1", 1);
    assert_eq!(reported(&mut rt), None, "nothing changed");
    point(&mut rt, "r/0/c/c0", 1);
    assert_eq!(reported(&mut rt).unwrap(), ["c"]);
    // A row that the data lost and got again is news when it is selected again.
    let App { grid, rows, .. } = &mut rt.state;
    let gone = rows.0.remove(2);
    grid.refresh(rows).unwrap();
    rows.0.insert(2, gone);
    grid.refresh(rows).unwrap();
    settle(&mut rt);
    point(&mut rt, "r/1/c/c0", 1);
    assert_eq!(reported(&mut rt).unwrap(), ["c"]);
}

#[test]
fn dgr030_the_filter_bar_reads_the_rows_once() {
    let mut rt = run_controls();
    READS.set(0);
    for _ in 0..5 {
        settle(&mut rt);
    }
    assert_eq!(READS.get(), 0, "drawing again reads nothing");
    // New data is read, once.
    let App { grid, rows, .. } = &mut rt.state;
    rows.0[0].1[0] = text("Ulm");
    grid.refresh(rows).unwrap();
    settle(&mut rt);
    assert!(READS.get() > 0);
    assert!(
        names(&mut rt, "check-box")
            .iter()
            .any(|n| n.starts_with("Ulm"))
    );
    READS.set(0);
    settle(&mut rt);
    assert_eq!(READS.get(), 0);
}

#[test]
fn dgr007_an_export_reads_no_row_that_is_gone() {
    let titles = "City,Amount,Note\r\n";
    // The refresh fails: two rows have one identity.
    let mut rt = run_controls();
    let App { grid, rows, .. } = &mut rt.state;
    rows.0.truncate(2);
    rows.0[1].0 = Id::new("a");
    assert!(grid.refresh(rows).is_err());
    settle(&mut rt);
    click(&mut rt, "grid/export");
    let text = titles.to_owned();
    assert_eq!(events(&mut rt), [DataGridEvent::Export { text }]);
    // The host replaced its rows and did not refresh.
    let mut rt = run_controls();
    rt.state.rows.0.truncate(1);
    click(&mut rt, "grid/export");
    let text = format!("{titles}Berlin,10.00,x\r\n");
    assert_eq!(events(&mut rt), [DataGridEvent::Export { text }]);
}

fn raw(app: &App, _: &mut Cx<App>) -> El {
    let kit = Kit::neutral(false);
    FilterBar::new(
        |a: &App| &a.grid,
        |a: &mut App| &mut a.grid,
        |a: &App| &a.rows,
    )
    .export(Delimiter::Csv)
    .export_options(WriteOptions {
        neutralize_formulas: false,
    })
    .on_event(|a: &mut App, event, _| a.events.push(event))
    .build(app, &kit)
}

#[test]
fn dgr021_the_protection_of_an_export_can_be_turned_off() {
    let mut app = app();
    app.rows.0.truncate(1);
    app.rows.0[0].1[0] = text("=1+1");
    app.grid.refresh(&app.rows).unwrap();
    let mut rt = Runtime::new(app, raw, (800.0, 400.0), Env::new(false, 1.0));
    settle(&mut rt);
    click(&mut rt, "grid/export");
    let text = "City,Amount,Note\r\n=1+1,10.00,x\r\n".into();
    assert_eq!(events(&mut rt), [DataGridEvent::Export { text }]);
}

/// Whether any pixel of the element is pure red.
fn red(rt: &mut Runtime<App>, key: &str) -> bool {
    let [x, y, w, h] = rt.presented(key).unwrap().0.map(|v| v as usize);
    let pixels = picture(rt);
    (y..=y + h).any(|y| {
        (x..x + w).any(|x| {
            let at = (y * SIZE.0 as usize + x) * 4;
            pixels[at] > 240 && pixels[at + 1] < 15 && pixels[at + 2] < 15
        })
    })
}

#[test]
fn tcs005_the_tokens_of_a_theme_reach_the_table() {
    let red_color = Color {
        r: 1.0,
        g: 0.0,
        b: 0.0,
        a: 1.0,
    };
    let themed = |set: fn(&mut GridTokens, Color)| {
        let mut tokens = GridTokens::derive(&Kit::neutral(false));
        set(&mut tokens, red_color);
        let mut app = app();
        app.tokens = Some(tokens);
        let mut rt = nested(app);
        rest(&mut rt);
        rt
    };
    let mut rt = themed(|t, red| t.selection = red);
    assert!(!red(&mut rt, "r/0/b"));
    point(&mut rt, "r/0/b/c0", 1);
    rest(&mut rt);
    assert!(red(&mut rt, "r/0/b"), "selection");
    let mut rt = themed(|t, red| t.row_hover = red);
    let (x, y) = rt.find("r/0/c/c0").unwrap();
    rt.pointer_move(x, y);
    rest(&mut rt);
    assert!(red(&mut rt, "r/0/c"), "row_hover");
    let mut rt = themed(|t, red| t.line = red);
    assert!(red(&mut rt, "header/rule"), "line");
    let mut rt = themed(|t, red| t.header_text = red);
    assert!(red(&mut rt, "header/c0"), "header_text");
    let rt = themed(|t, _| t.row_height = 40.0);
    assert_eq!(rt.presented("r/0/a").unwrap().0[3], 40.0, "row_height");
}

#[test]
fn dgr042_the_host_selects_and_clears_without_an_event_and_escape_empties() {
    let mut rt = run(app());
    assert!(rt.state.grid.select_row(&Id::new("c")));
    assert!(!rt.state.grid.select_row(&Id::new("nobody")));
    settle(&mut rt);
    assert_eq!(ids(&rt.state.grid.selection()), ["c"]);
    assert_eq!(reported(&mut rt), None, "the host did it");

    click(&mut rt, "r/0/b/c0");
    assert_eq!(reported(&mut rt).unwrap(), ["b"]);
    rt.state.grid.clear_selection();
    settle(&mut rt);
    assert!(rt.state.grid.selection().is_empty());
    assert_eq!(reported(&mut rt), None);
    // The selection that the host emptied is not news when the user makes it again.
    press(&mut rt, Key::Text(" ".into()));
    assert_eq!(reported(&mut rt).unwrap(), ["b"]);

    press(&mut rt, Key::Escape);
    assert_eq!(reported(&mut rt).unwrap(), Vec::<String>::new());
    assert!(rt.state.grid.selection().is_empty());
    press(&mut rt, Key::Text(" ".into()));
    assert_eq!(reported(&mut rt).unwrap(), ["b"], "the cursor stayed");
}
