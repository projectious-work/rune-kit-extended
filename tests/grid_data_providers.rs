//! Grid data providers (`grid-data-providers@v1`) without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "data-grid")]

use std::path::Path;

use rune_kit_extended::model::base::{Id, RequestId};
use rune_kit_extended::model::grid::{
    Block, BlockRequest, Capabilities, CellChange, CellValue, ColumnSpec, Condition,
    ConditionGroup, Editor, Filter, FilterSpec, RemoteLimits, RemoteRequests, RemoteRow,
    RemoteRows, RowSource,
};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::grid::{
    ColumnManager, DataGrid, DataGridEvent, DataGridState, FilterBar, LoadFailures,
};
use serde_json::Value;

/// A host whose server answers when the test says so.
struct App {
    rows: RemoteRows,
    grid: DataGridState,
    /// The requests that are on their way.
    waiting: Vec<BlockRequest>,
    cancelled: Vec<RequestId>,
    /// What the user edited.
    edits: Vec<Vec<CellChange>>,
    dark: bool,
}

impl App {
    fn carry_out(&mut self, asked: RemoteRequests) {
        self.stop(&asked.cancel);
        self.waiting.extend(asked.load);
    }

    fn stop(&mut self, ids: &[RequestId]) {
        self.waiting.retain(|r| !ids.contains(&r.request_id));
        self.cancelled.extend_from_slice(ids);
    }

    fn event(&mut self, event: DataGridEvent) {
        match event {
            DataGridEvent::RowsNeeded { first, count, .. } => {
                let asked = self.rows.need(first, count);
                self.carry_out(asked);
            }
            DataGridEvent::ConfigChanged(config) => {
                let cancelled = self.rows.arrange(&config);
                self.stop(&cancelled);
                self.grid.reload(&self.rows).unwrap();
            }
            DataGridEvent::Edited(changes) => {
                self.rows.hold(&changes).unwrap();
                self.edits.push(changes);
            }
            _ => {}
        }
    }
}

fn grid_of(app: &App) -> El {
    DataGrid::new(
        "Orders",
        |a: &App| &a.grid,
        |a: &mut App| &mut a.grid,
        |a: &App| &a.rows,
    )
    .pending(app.rows.pending())
    .on_event(|a: &mut App, event, _| a.event(event))
    .build(app, &Kit::neutral(app.dark))
}

/// The grid in a page: the filter bar above, the failures and the columns below.
fn page(app: &App, _: &mut Cx<App>) -> El {
    let kit = Kit::neutral(app.dark);
    let bar = FilterBar::new(
        |a: &App| &a.grid,
        |a: &mut App| &mut a.grid,
        |a: &App| &a.rows,
    )
    .on_event(|a: &mut App, event, _| a.event(event));
    let columns = ColumnManager::new(
        |a: &App| &a.grid,
        |a: &mut App| &mut a.grid,
        |a: &App| &a.rows,
    )
    .on_event(|a: &mut App, event, _| a.event(event));
    let failures =
        LoadFailures::new("grid", app.rows.failures()).on_retry(|a: &mut App, first, _| {
            let asked = a.rows.retry(first);
            a.carry_out(asked);
            a.grid.reload(&a.rows).unwrap();
        });
    col()
        .size(800.0, 600.0)
        .fill(kit.c.bg_base)
        .child(bar.build(app, &kit))
        .child(grid_of(app))
        .children(failures.build(&kit))
        .child(columns.build(app, &kit))
}

const SIZE: (u32, u32) = (800, 600);

fn app_with(can: Capabilities) -> App {
    let columns = vec![column("city", "City"), column("note", "Note")];
    let limits = RemoteLimits {
        block: 50,
        blocks: 6,
        ..RemoteLimits::default()
    };
    let ids = columns.iter().map(|c| c.id.clone()).collect();
    let rows = RemoteRows::new(ids, can, limits);
    let mut grid = DataGridState::new("grid", columns).provided_with(rows.capabilities());
    grid.refresh(&rows).unwrap();
    App {
        rows,
        grid,
        waiting: Vec::new(),
        cancelled: Vec::new(),
        edits: Vec::new(),
        dark: false,
    }
}

fn column(id: &str, title: &str) -> ColumnSpec {
    ColumnSpec {
        id: Id::new(id),
        title: title.into(),
        width: 240.0,
        editor: Some(Editor::Text),
        aggregate: None,
    }
}

fn run(app: App) -> Runtime<App> {
    let mut rt = Runtime::new(app, page, (800.0, 600.0), Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

fn settle(rt: &mut Runtime<App>) {
    rt.invalidate();
    for _ in 0..6 {
        rt.frame(1.0 / 60.0);
    }
}

fn press(rt: &mut Runtime<App>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    settle(rt);
}

fn click(rt: &mut Runtime<App>, key: &str) {
    rt.click(key);
    settle(rt);
}

/// The block of a server with `total` rows; in another order when the query sorts.
fn serve(request: &BlockRequest, total: usize) -> Block {
    let count = total.saturating_sub(request.first).min(request.count);
    let down = request.query.sort.first().is_some_and(|s| s.descending);
    let rows = (request.first..request.first + count).map(|at| {
        let number = if down { total - 1 - at } else { at };
        let city = CellValue::Text(format!("city {number}"));
        RemoteRow {
            id: Id::new(format!("{number}")),
            values: vec![city, CellValue::Text("x".into())],
        }
    });
    Block {
        rows: rows.collect(),
        total: Some(total),
    }
}

/// Answers every request that waits, the latest first, until none is left.
fn answer(rt: &mut Runtime<App>, total: usize) {
    for _ in 0..20 {
        if rt.state.waiting.is_empty() {
            return;
        }
        while let Some(request) = rt.state.waiting.pop() {
            let block = serve(&request, total);
            let done = rt.state.rows.answer(request.request_id, block).unwrap();
            rt.state.stop(&done.cancel);
        }
        let App { grid, rows, .. } = &mut rt.state;
        grid.reload(rows).unwrap();
        settle(rt);
    }
    panic!("the grid asks without end");
}

fn asked(rt: &Runtime<App>) -> Vec<usize> {
    let mut all: Vec<usize> = rt.state.waiting.iter().map(|r| r.first).collect();
    all.sort_unstable();
    all
}

fn nodes(rt: &mut Runtime<App>, role: &str) -> Vec<String> {
    fn walk(value: &Value, role: &str, out: &mut Vec<String>) {
        match value {
            Value::Object(map) => {
                if map.get("role").is_some_and(|r| r == role) {
                    let name = map.get("name").and_then(Value::as_str);
                    out.push(name.unwrap_or_default().to_owned());
                }
                map.values().for_each(|v| walk(v, role, out));
            }
            Value::Array(all) => all.iter().for_each(|v| walk(v, role, out)),
            _ => {}
        }
    }
    let tree: Value = serde_json::from_str(&rt.accessibility_json().to_string()).unwrap();
    let mut out = Vec::new();
    walk(&tree, role, &mut out);
    out
}

fn shows(rt: &mut Runtime<App>, cell: &str) -> bool {
    nodes(rt, "grid-cell").iter().any(|n| n == cell)
}

#[test]
fn j1_rows_are_read_in_blocks_in_any_order() {
    let mut rt = run(app_with(Capabilities::ALL));
    assert_eq!(asked(&rt), [0, 50], "the rows in view and the next block");
    assert!(shows(&mut rt, "Loading"));
    let first = rt.state.waiting[0].clone();
    answer(&mut rt, 300);
    assert!(shows(&mut rt, "city 0"));
    let late = rt.state.rows.answer(first.request_id, serve(&first, 300));
    assert_eq!(
        late.unwrap().applied,
        rune_kit_extended::model::base::Applied::Stale
    );
    // To the end and back, far enough to drop blocks.
    for distance in [-4_000.0, -20_000.0, 20_000.0] {
        rt.wheel(400.0, 200.0, distance);
        for _ in 0..60 {
            settle(&mut rt);
        }
        answer(&mut rt, 2_000);
        assert!(!shows(&mut rt, "Loading"), "after {distance}");
        assert!(rt.state.rows.loaded_rows() <= 6 * 50);
    }
}

#[test]
fn j1_a_table_of_unknown_length_grows_as_it_is_read() {
    let mut rt = run(app_with(Capabilities::ALL));
    for _ in 0..6 {
        while let Some(request) = rt.state.waiting.pop() {
            let mut block = serve(&request, 130);
            block.total = None;
            let done = rt.state.rows.answer(request.request_id, block).unwrap();
            rt.state.stop(&done.cancel);
        }
        let App { grid, rows, .. } = &mut rt.state;
        grid.reload(rows).unwrap();
        rt.wheel(400.0, 200.0, -4_000.0);
        for _ in 0..60 {
            settle(&mut rt);
        }
    }
    assert_eq!(
        (rt.state.rows.total(), rt.state.rows.len()),
        (Some(130), 130)
    );
    assert!(shows(&mut rt, "city 129"));
}

#[test]
fn j2_selection_survives_a_sort_and_late_answers_are_stale() {
    let mut rt = run(app_with(Capabilities::ALL));
    answer(&mut rt, 100);
    click(&mut rt, "r/0/3/city");
    press(&mut rt, Key::Text(" ".into()));
    assert_eq!(rt.state.grid.selection(), [Id::new("3")]);
    // An answer of the old order is still on its way when the user sorts.
    let asked_before = rt.state.rows.need(0, 10);
    assert!(asked_before.load.is_empty());
    let _ = rt.state.rows.reset();
    let old = rt.state.rows.need(0, 10).load.remove(0);
    click(&mut rt, "grid/columns/column/city/sort");
    click(&mut rt, "grid/columns/column/city/sort");
    let late = rt.state.rows.answer(old.request_id, serve(&old, 100));
    assert_eq!(
        late.unwrap().applied,
        rune_kit_extended::model::base::Applied::Stale
    );
    assert!(rt.state.waiting.iter().all(|r| r.query.sort[0].descending));
    answer(&mut rt, 100);
    assert!(shows(&mut rt, "city 99"), "the new order");
    assert_eq!(rt.state.grid.selection(), [Id::new("3")], "not in view");
    rt.wheel(400.0, 200.0, -20_000.0);
    for _ in 0..60 {
        settle(&mut rt);
    }
    let rows = nodes(&mut rt, "grid-cell");
    assert!(rows.iter().any(|n| n == "city 3"), "{rows:?}");
}

/// `DGR-010`: the query names the condition; a server that cannot filter never gets one.
#[test]
fn dgr010_a_condition_goes_to_the_server_or_is_dropped() {
    let bonn = Filter::Is(vec![CellValue::Text("Bonn".into())]);
    let condition = ConditionGroup::any([Condition::Test(FilterSpec {
        column: Id::new("city"),
        filter: bonn,
    })]);
    for (can, sent) in [
        (Capabilities::ALL, condition.clone()),
        (Capabilities::default(), ConditionGroup::default()),
    ] {
        let mut app = app_with(can);
        let mut config = app.grid.config().clone();
        config.condition = condition.clone();
        app.grid.set_config(config).unwrap();
        assert_eq!(app.grid.config().condition, sent);
        app.rows.arrange(app.grid.config());
        let mut rt = run(app);
        settle(&mut rt);
        let asked = &rt.state.waiting;
        assert!(!asked.is_empty() && asked.iter().all(|r| r.query.condition == sent));
    }
}

#[test]
fn j2_only_what_the_server_can_do_is_offered() {
    let mut rt = run(app_with(Capabilities::default()));
    answer(&mut rt, 100);
    let buttons = nodes(&mut rt, "button");
    assert!(
        !buttons.iter().any(|n| n.starts_with("Sort")),
        "{buttons:?}"
    );
    assert!(rt.presented("grid/search").is_none());
    assert!(rt.presented("grid/clear").is_none());
    click(&mut rt, "city");
    assert!(rt.state.grid.config().sort.is_empty(), "no sortable header");
    let mut config = rt.state.grid.config().clone();
    config.search = "a".into();
    rt.state.grid.set_config(config).unwrap();
    assert!(rt.state.grid.config().search.is_empty());

    let mut rt = run(app_with(Capabilities::ALL));
    assert!(rt.presented("grid/search").is_some());
    assert!(
        nodes(&mut rt, "button")
            .iter()
            .any(|n| n.starts_with("Sort"))
    );
}

#[test]
fn j2_a_search_that_finds_nothing_shows_the_preset() {
    let mut rt = run(app_with(Capabilities::ALL));
    click(&mut rt, "grid/search");
    press(&mut rt, Key::Text("q".into()));
    answer(&mut rt, 0);
    let status = nodes(&mut rt, "status");
    assert!(status.iter().any(|n| n == "No results"), "{status:?}");
    press(&mut rt, Key::Backspace);
    answer(&mut rt, 0);
    let status = nodes(&mut rt, "status");
    assert!(status.iter().any(|n| n == "Nothing here yet"), "{status:?}");
}

#[test]
fn j3_a_failed_block_is_retried_alone_by_keyboard() {
    let mut rt = run(app_with(Capabilities::ALL));
    let next = rt.state.waiting.pop().unwrap();
    let _ = rt.state.rows.fail(next.request_id, "no answer");
    let first = rt.state.waiting.pop().unwrap();
    let _ = rt.state.rows.fail(first.request_id, "no answer");
    let App { grid, rows, .. } = &mut rt.state;
    grid.reload(rows).unwrap();
    settle(&mut rt);
    assert!(asked(&rt).is_empty(), "no retry without the user");
    assert!(shows(&mut rt, "Not loaded"));
    // `DGR-047`: a row says it once, not in each of its cells.
    let cells = nodes(&mut rt, "grid-cell");
    let named = cells.iter().filter(|n| *n == "Not loaded").count();
    assert!(named > 1 && named * 2 == cells.len(), "{cells:?}");
    let retry = "Try again: Rows 1 to 50 could not be loaded: no answer";
    assert!(nodes(&mut rt, "button").iter().any(|n| n == retry));
    for _ in 0..20 {
        press(&mut rt, Key::Tab);
        if rt.presented_focus_key() == Some("grid/failures/0/retry") {
            break;
        }
    }
    press(&mut rt, Key::Enter);
    assert_eq!(asked(&rt), [0]);
    assert_eq!(rt.presented_focus_key(), Some("grid"), "the button is gone");
    answer(&mut rt, 500);
    assert!(shows(&mut rt, "city 0"));
    assert_eq!(rt.state.rows.failures().len(), 1, "the other block");
}

#[test]
fn j4_an_edited_row_stays_until_the_server_answers() {
    let mut rt = run(app_with(Capabilities::ALL));
    answer(&mut rt, 2_000);
    click(&mut rt, "r/0/2/city");
    press(&mut rt, Key::Enter);
    press(&mut rt, Key::Text("Z".into()));
    press(&mut rt, Key::Enter);
    let changes = rt.state.edits[0].clone();
    assert_eq!(changes[0].after, CellValue::Text("Z".into()), "{changes:?}");
    assert_eq!(rt.state.rows.pending(), [Id::new("2")]);
    for _ in 0..12 {
        rt.wheel(400.0, 200.0, -2_000.0);
        for _ in 0..60 {
            settle(&mut rt);
        }
        answer(&mut rt, 2_000);
    }
    assert!(rt.state.rows.is_loaded(2), "held");
    assert!(!rt.state.rows.is_loaded(60), "dropped");
    // Back to the row before the server answers: it shows the old value and waits.
    rt.wheel(400.0, 200.0, 100_000.0);
    for _ in 0..60 {
        settle(&mut rt);
    }
    answer(&mut rt, 2_000);
    assert!(shows(&mut rt, "city 2"), "the host's value only");
    let cancelled = rt.state.rows.accept(&changes);
    rt.state.stop(&cancelled);
    let App { grid, rows, .. } = &mut rt.state;
    grid.reload(rows).unwrap();
    assert!(rows.pending().is_empty());
    settle(&mut rt);
    assert!(shows(&mut rt, "Z"), "written into the cached row");
}

/// A source that counts how often a row is looked at.
struct Counted(RemoteRows, std::cell::Cell<usize>);

impl Counted {
    fn read(&self) -> &RemoteRows {
        self.1.set(self.1.get() + 1);
        &self.0
    }
}

impl RowSource for Counted {
    fn len(&self) -> usize {
        self.0.len()
    }
    fn id(&self, row: usize) -> &Id {
        self.read().id(row)
    }
    fn value(&self, row: usize, column: &Id) -> CellValue {
        self.read().value(row, column)
    }
    fn is_loaded(&self, row: usize) -> bool {
        self.read().is_loaded(row)
    }
    fn loaded_positions(&self) -> Vec<usize> {
        self.0.loaded_positions()
    }
}

#[test]
fn gdp053_an_answer_costs_what_is_loaded_not_what_the_table_has() {
    let cost = |total: usize| {
        let limits = RemoteLimits {
            rows: total,
            ..RemoteLimits::default()
        };
        let columns = vec![column("city", "City"), column("note", "Note")];
        let ids = columns.iter().map(|c| c.id.clone()).collect();
        let mut rows = RemoteRows::new(ids, Capabilities::ALL, limits);
        for request in &rows.need(0, 20).load {
            let _ = rows
                .answer(request.request_id, serve(request, total))
                .unwrap();
        }
        let source = Counted(rows, 0.into());
        let mut grid = DataGridState::new("grid", columns).provided();
        grid.reload(&source).unwrap();
        assert_eq!(grid.plan().count, total);
        source.1.get()
    };
    let small = cost(1_000);
    assert_eq!(small, cost(1_000_000));
    // Two blocks of 100 rows, each looked at a few times.
    assert!(small <= 3 * 200, "{small}");
}

#[test]
fn gdp023_a_row_with_an_open_editor_is_not_dropped() {
    let mut rt = run(app_with(Capabilities::ALL));
    answer(&mut rt, 2_000);
    click(&mut rt, "r/0/2/city");
    press(&mut rt, Key::Enter);
    press(&mut rt, Key::Text("Z".into()));
    for _ in 0..12 {
        rt.wheel(400.0, 200.0, -2_000.0);
        for _ in 0..60 {
            settle(&mut rt);
        }
        answer(&mut rt, 2_000);
    }
    assert!(rt.state.rows.is_loaded(2), "the editor is open");
    assert!(!rt.state.rows.is_loaded(60));
    rt.wheel(400.0, 200.0, 100_000.0);
    for _ in 0..60 {
        settle(&mut rt);
    }
    answer(&mut rt, 2_000);
    click(&mut rt, "grid/editor");
    press(&mut rt, Key::Enter);
    let change = &rt.state.edits[0][0];
    assert_eq!(
        change.after,
        CellValue::Text("Z".into()),
        "nothing typed is lost"
    );
}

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
fn save(name: &str, rt: &mut Runtime<App>) {
    for _ in 0..40 {
        rt.frame(1.0 / 60.0);
    }
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/grid-data-providers");
    std::fs::create_dir_all(&folder).unwrap();
    let pixels = picture(rt);
    let png = rune_kit_extended::rune::image::encode_png_rgba8(SIZE.0, SIZE.1, &pixels);
    std::fs::write(folder.join(name), png.unwrap()).unwrap();
}

#[test]
fn the_provider_is_drawn_in_light_and_dark() {
    for dark in [false, true] {
        let mode = if dark { "dark" } else { "light" };
        let mut rt = run(App {
            dark,
            ..app_with(Capabilities::ALL)
        });
        save(&format!("{mode}-loading.png"), &mut rt);
        let next = rt.state.waiting.pop().unwrap();
        let first = rt.state.waiting.pop().unwrap();
        let mut block = serve(&first, 500);
        block.rows.truncate(50);
        let _ = rt.state.rows.answer(first.request_id, block).unwrap();
        let _ = rt
            .state
            .rows
            .fail(next.request_id, "the server did not answer");
        let App { grid, rows, .. } = &mut rt.state;
        grid.reload(rows).unwrap();
        settle(&mut rt);
        // The end of the first block and the start of the failed one.
        rt.wheel(400.0, 200.0, -1_080.0);
        for _ in 0..60 {
            settle(&mut rt);
        }
        save(&format!("{mode}-failed.png"), &mut rt);
    }
}
