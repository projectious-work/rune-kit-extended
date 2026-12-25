//! Grid analysis (`grid-analysis@v1`) without a window: the journeys of the feature.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "data-grid")]

use std::path::Path;

use rune_kit_extended::model::base::{Applied, Id};
use rune_kit_extended::model::grid::{
    Aggregate, Blocked, CellValue, ColumnSpec, Decimal, Direction, EditHistory, Editor, Filter,
    FilterSpec, GroupPath, RowSource, SortSpec, ViewConfig,
};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::grid::{ColumnManager, DataGrid, DataGridEvent, DataGridState};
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
        let at = column.as_str()[1..].parse::<usize>().ok();
        at.and_then(|at| self.0[row].1.get(at).cloned())
            .unwrap_or(CellValue::Missing)
    }
}

/// A host that applies what the grid proposes and keeps the history.
struct App {
    rows: Rows,
    grid: DataGridState,
    history: EditHistory,
    blocked: Option<Blocked>,
    events: Vec<DataGridEvent>,
    totals: bool,
    dark: bool,
    size: (f32, f32),
}

impl App {
    fn apply(&mut self, changes: &[rune_kit_extended::model::grid::CellChange]) {
        for change in changes {
            let column: usize = change.column.as_str()[1..].parse().unwrap();
            let row = self.rows.0.iter_mut().find(|r| r.0 == change.row).unwrap();
            row.1[column] = change.after.clone();
        }
        self.grid.refresh(&self.rows).unwrap();
    }

    fn step(&mut self, direction: Direction) {
        let proposed = match direction {
            Direction::Undo => self.history.undo(&self.rows),
            Direction::Redo => self.history.redo(&self.rows),
        };
        match proposed {
            Ok(proposal) => {
                assert_eq!(self.history.accept(&proposal), Applied::Accepted);
                self.apply(&proposal.changes);
            }
            Err(blocked) => self.blocked = Some(blocked),
        }
    }
}

fn grid(app: &App, kit: &Kit) -> El {
    DataGrid::new(
        "Orders",
        |a: &App| &a.grid,
        |a: &mut App| &mut a.grid,
        |a: &App| &a.rows,
    )
    .totals(app.totals)
    .on_event(|a: &mut App, event, _| {
        match &event {
            DataGridEvent::Edited(changes) => {
                a.apply(changes);
                a.history.accepted(changes.clone());
            }
            DataGridEvent::Undo => a.step(Direction::Undo),
            DataGridEvent::Redo => a.step(Direction::Redo),
            _ => {}
        }
        a.events.push(event);
    })
    .build(app, kit)
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    grid(app, &Kit::neutral(app.dark))
}

/// The column manager beside the grid.
fn managed(app: &App, _: &mut Cx<App>) -> El {
    let kit = Kit::neutral(app.dark);
    let manager = ColumnManager::new(
        |a: &App| &a.grid,
        |a: &mut App| &mut a.grid,
        |a: &App| &a.rows,
    )
    .on_event(|a: &mut App, event, _| a.events.push(event))
    .build(app, &kit);
    rune_kit_extended::rune::col()
        .grow(1.0)
        .self_stretch()
        .min_h(0.0)
        .fill(kit.c.bg_base)
        .gap(8.0)
        .padding(8.0)
        .child(manager)
        .child(grid(app, &kit))
}

fn text(value: &str) -> CellValue {
    CellValue::Text(value.into())
}

fn money(value: &str) -> CellValue {
    CellValue::Decimal(Decimal::parse(value).unwrap())
}

fn column(at: usize, title: &str, editor: Editor, aggregate: Option<Aggregate>) -> ColumnSpec {
    ColumnSpec {
        id: Id::new(format!("c{at}")),
        title: title.into(),
        width: 160.0,
        editor: Some(editor),
        aggregate,
    }
}

fn app() -> App {
    let rows = [
        ("a", "Berlin", "10.00", "new"),
        ("b", "Aachen", "2.50", "paid"),
        ("c", "Bonn", "7", "new"),
        ("d", "Bonn", "0.1", "paid"),
    ];
    let rows = rows.map(|(id, city, amount, state)| {
        (Id::new(id), vec![text(city), money(amount), text(state)])
    });
    let columns = vec![
        column(0, "City", Editor::Text, None),
        column(1, "Amount", Editor::Decimal, Some(Aggregate::Sum)),
        column(2, "State", Editor::Text, Some(Aggregate::Count)),
    ];
    let rows = Rows(rows.into());
    let mut grid = DataGridState::new("grid", columns);
    grid.refresh(&rows).unwrap();
    App {
        rows,
        grid,
        history: EditHistory::default(),
        blocked: None,
        events: Vec::new(),
        totals: true,
        dark: false,
        size: (800.0, 400.0),
    }
}

fn grouped(by: &[&str]) -> App {
    let mut app = app();
    group(&mut app, by);
    app
}

fn group(app: &mut App, by: &[&str]) {
    let config = ViewConfig {
        group: by.iter().map(|id| Id::new(*id)).collect(),
        ..ViewConfig::default()
    };
    app.grid.set_config(config).unwrap();
    app.grid.refresh(&app.rows).unwrap();
}

fn run_view(app: App, view: fn(&App, &mut Cx<App>) -> El) -> Runtime<App> {
    let size = app.size;
    let mut rt = Runtime::new(app, view, size, Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

fn run(app: App) -> Runtime<App> {
    run_view(app, view)
}

fn settle(rt: &mut Runtime<App>) {
    rt.invalidate();
    for _ in 0..4 {
        rt.frame(1.0 / 60.0);
    }
}

fn rest(rt: &mut Runtime<App>) {
    for _ in 0..40 {
        rt.frame(1.0 / 60.0);
    }
}

fn click(rt: &mut Runtime<App>, key: &str) {
    rt.click(key);
    settle(rt);
}

fn press_with(rt: &mut Runtime<App>, key: Key, mods: Mods) {
    rt.key(KeyEvent { key, mods });
    settle(rt);
}

fn press(rt: &mut Runtime<App>, key: Key) {
    press_with(rt, key, Mods::default());
}

fn events(rt: &mut Runtime<App>) -> Vec<DataGridEvent> {
    std::mem::take(&mut rt.state.events)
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

/// Whether some element of the tree has this name or value.
fn says(rt: &mut Runtime<App>, wanted: &str) -> bool {
    format!("{:?}", nodes(rt)).contains(&format!("\"{wanted}\""))
}

fn path(values: &[(&str, &str)]) -> GroupPath {
    GroupPath::new(values.iter().map(|(id, v)| (Id::new(*id), text(v))))
}

/// The key of the line of a group, found by the name of its label.
fn group_row(rt: &Runtime<App>, at: usize) -> String {
    let keys = (1..50).map(|n| format!("g/{n}"));
    let mut shown: Vec<(f32, String)> = keys
        .filter_map(|key| Some((rt.presented(&key)?.0[1], key)))
        .collect();
    shown.sort_by(|a, b| a.0.total_cmp(&b.0));
    shown.swap_remove(at).1
}

fn cells(rt: &mut Runtime<App>) -> Vec<String> {
    let all = nodes(rt);
    let all = all.iter().filter(|n| n["role"] == "grid-cell");
    all.map(|n| n["name"].as_str().unwrap_or_default().to_owned())
        .collect()
}

fn shows(rt: &mut Runtime<App>, cell: &str) -> bool {
    cells(rt).iter().any(|c| c == cell)
}

#[test]
fn gra002_to_gra004_the_chevron_folds_and_the_numbers_stay() {
    let mut rt = run(grouped(&["c0"]));
    click(&mut rt, "r/0/c");
    events(&mut rt);
    // Aachen, Berlin, Bonn.
    let bonn = group_row(&rt, 2);
    click(&mut rt, &format!("{bonn}/c0/chevron"));
    assert_eq!(
        events(&mut rt),
        [DataGridEvent::CollapsedChanged(vec![path(&[(
            "c0", "Bonn"
        )])])]
    );
    assert!(rt.find("r/0/c").is_none() && rt.find("r/0/d").is_none());
    assert!(shows(&mut rt, "Bonn (2)") && shows(&mut rt, "7.1"));
    assert_eq!(rt.state.grid.plan().count, 4);
    assert!(says(&mut rt, "Amount, sum: 19.60"));
    let kept: Vec<_> = rt.state.grid.selection();
    assert_eq!(kept, [Id::new("c")], "a folded row stays selected");
    assert!(rt.state.grid.cursor().is_none());
    let csv = rt.state.grid.export(
        &rt.state.rows,
        rune_kit_extended::model::grid::Delimiter::Csv,
        rune_kit_extended::model::grid::WriteOptions::default(),
    );
    assert_eq!(csv.lines().count(), 5, "{csv}");
    click(&mut rt, &format!("{bonn}/c0/chevron"));
    assert!(rt.find("r/0/c").is_some());
    assert_eq!(events(&mut rt), [DataGridEvent::CollapsedChanged(vec![])]);
}

#[test]
fn gra001_and_gra002_a_group_stays_folded_when_the_table_changes() {
    let mut rt = run(grouped(&["c0", "c2"]));
    let App { grid, rows, .. } = &mut rt.state;
    grid.set_collapsed([path(&[("c0", "Bonn")])]);
    grid.refresh(rows).unwrap();
    settle(&mut rt);
    assert!(!shows(&mut rt, "new (1)") || rt.find("r/0/c").is_none());
    let App { grid, rows, .. } = &mut rt.state;
    let mut config = grid.config().clone();
    config.sort = vec![SortSpec {
        column: Id::new("c0"),
        descending: true,
    }];
    config.filters = vec![FilterSpec {
        column: Id::new("c0"),
        filter: Filter::Contains("o".into()),
    }];
    grid.set_config(config).unwrap();
    rows.0.push((Id::new("e"), vec![text("Bonn"), money("1")]));
    grid.refresh(rows).unwrap();
    settle(&mut rt);
    assert!(shows(&mut rt, "Bonn (3)"));
    for row in ["r/0/c", "r/0/d", "r/0/e"] {
        assert!(rt.find(row).is_none(), "{row}");
    }
    assert_eq!(rt.state.grid.collapsed(), [path(&[("c0", "Bonn")])]);
}

#[test]
fn gra003_left_right_and_enter_fold_and_open_a_group() {
    let mut rt = run(grouped(&["c0"]));
    let bonn = group_row(&rt, 2);
    click(&mut rt, &format!("{bonn}/c0"));
    events(&mut rt);
    let folded = |rt: &Runtime<App>| rt.state.grid.collapsed().len();
    press(&mut rt, Key::Left);
    assert_eq!(folded(&rt), 1);
    press(&mut rt, Key::Right);
    assert_eq!(folded(&rt), 0);
    press(&mut rt, Key::Enter);
    assert_eq!(folded(&rt), 1);
    press(&mut rt, Key::Enter);
    assert_eq!(folded(&rt), 0);
    let changes = events(&mut rt);
    assert_eq!(changes.len(), 4, "{changes:?}");
    // Right on an open group goes into it, where the arrows move between cells again.
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Right);
    let (row, column) = rt.state.grid.cursor().unwrap();
    assert_eq!((row.as_str(), column.as_str()), ("c", "c1"));
    let all = nodes(&mut rt);
    let grid = all.iter().find(|n| n["name"] == "Orders").unwrap();
    assert_eq!(grid["role"], "grid");
}

#[test]
fn gra005_a_paste_fills_shown_rows_only() {
    let mut rt = run(grouped(&["c0"]));
    let berlin = group_row(&rt, 1);
    click(&mut rt, &format!("{berlin}/c0/chevron"));
    click(&mut rt, "r/0/b");
    press(&mut rt, Key::Right);
    events(&mut rt);
    rt.paste("1\n2\n");
    settle(&mut rt);
    let rows: Vec<String> = match &events(&mut rt)[..] {
        [DataGridEvent::Edited(all)] => all.iter().map(|c| c.row.to_string()).collect(),
        other => panic!("{other:?}"),
    };
    assert_eq!(rows, ["b", "c"], "a is folded away");
}

#[test]
fn gra010_the_column_manager_groups_in_levels() {
    let mut app = app();
    app.size = (900.0, 700.0);
    let mut rt = run_view(app, managed);
    let group = |rt: &Runtime<App>| {
        let group = &rt.state.grid.config().group;
        group.iter().map(ToString::to_string).collect::<Vec<_>>()
    };
    click(&mut rt, "grid/columns/groups/c0/add");
    // The focus is on the button that takes it back, so the keyboard goes on from there.
    press(&mut rt, Key::Enter);
    assert!(group(&rt).is_empty());
    press(&mut rt, Key::Enter);
    assert_eq!(group(&rt), ["c0"]);
    click(&mut rt, "grid/columns/groups/c2/add");
    assert_eq!(group(&rt), ["c0", "c2"]);
    assert!(shows(&mut rt, "Bonn (2)") && shows(&mut rt, "new (1)"));
    click(&mut rt, "grid/columns/groups/c2/outer");
    assert_eq!(group(&rt), ["c2", "c0"]);
    assert!(shows(&mut rt, "new (2)"));
    click(&mut rt, "grid/columns/groups/c2/inner");
    assert_eq!(group(&rt), ["c0", "c2"]);
    click(&mut rt, "grid/columns/groups/c0/remove");
    assert_eq!(group(&rt), ["c2"]);
    let all = events(&mut rt);
    assert_eq!(all.len(), 7, "one event for each step: {all:?}");
    assert!(
        all.iter()
            .all(|e| matches!(e, DataGridEvent::ConfigChanged(_)))
    );
    for name in ["Group by City", "Stop grouping by State"] {
        assert!(says(&mut rt, name), "{name}");
    }
}

#[test]
fn gra011_a_provider_has_no_groups_and_no_totals() {
    let mut app = app();
    app.size = (900.0, 700.0);
    let columns = app.grid.columns().to_vec();
    app.grid = DataGridState::new("grid", columns).provided();
    app.grid.refresh(&app.rows).unwrap();
    let rt = run_view(app, managed);
    assert!(rt.find("grid/columns/groups").is_none());
    assert!(rt.find("grid/totals").is_none());
}

#[test]
fn gra020_and_gra021_the_totals_stay_below_the_table() {
    let mut app = app();
    for n in 0..100 {
        app.rows
            .0
            .push((Id::new(format!("x{n}")), vec![text("Ulm"), money("1")]));
    }
    app.grid.refresh(&app.rows).unwrap();
    let mut rt = run(app);
    assert!(says(&mut rt, "Totals of 104 rows"));
    assert!(says(&mut rt, "Amount, sum: 119.60"));
    assert!(says(&mut rt, "State, count: 4"));
    let before = rt.presented("grid/totals").unwrap().0;
    assert!(before[1] + before[3] <= 400.0, "{before:?}");
    rt.wheel(400.0, 200.0, -2_000.0);
    rest(&mut rt);
    assert_eq!(rt.presented("grid/totals").unwrap().0, before);
    let App { grid, rows, .. } = &mut rt.state;
    let mut config = grid.config().clone();
    config.search = "Bonn".into();
    grid.set_config(config).unwrap();
    grid.refresh(rows).unwrap();
    settle(&mut rt);
    assert!(says(&mut rt, "Amount, sum: 7.1"));
    rt.state.totals = false;
    settle(&mut rt);
    assert!(rt.find("grid/totals").is_none());
}

#[test]
fn gra035_the_keys_undo_and_redo_through_the_host() {
    let mut rt = run(app());
    let amount = |rt: &Runtime<App>| rt.state.rows.value(0, &Id::new("c1")).to_string();
    let command = Mods {
        cmd: true,
        ..Mods::default()
    };
    let shift = Mods {
        cmd: true,
        shift: true,
        ..Mods::default()
    };
    click(&mut rt, "r/0/a/c0");
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Enter);
    for c in "3.25".chars() {
        press(&mut rt, Key::Text(c.to_string()));
    }
    // While the editor is open the key belongs to the text.
    events(&mut rt);
    press_with(&mut rt, Key::Command('z'), command);
    assert!(events(&mut rt).is_empty());
    press(&mut rt, Key::Escape);
    press(&mut rt, Key::Enter);
    for c in "3.25".chars() {
        press(&mut rt, Key::Text(c.to_string()));
    }
    press(&mut rt, Key::Enter);
    assert_eq!(amount(&rt), "3.25");
    events(&mut rt);
    press_with(&mut rt, Key::Command('z'), command);
    assert_eq!(events(&mut rt), [DataGridEvent::Undo]);
    assert_eq!(amount(&rt), "10.00");
    press_with(&mut rt, Key::Command('z'), shift);
    assert_eq!(events(&mut rt), [DataGridEvent::Redo]);
    assert_eq!(amount(&rt), "3.25");
    press_with(&mut rt, Key::Command('z'), command);
    press_with(&mut rt, Key::Command('y'), command);
    assert_eq!(amount(&rt), "3.25");
    // Somebody else changes the cell: nothing is undone.
    rt.state.rows.0[0].1[1] = money("99");
    press_with(&mut rt, Key::Command('z'), command);
    assert_eq!(amount(&rt), "99");
    assert!(matches!(&rt.state.blocked, Some(Blocked::Changed(all)) if all.len() == 1));
    assert_eq!(rt.state.history.undo_len(), 1);
}

const SIZE: (u32, u32) = (800, 560);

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
fn save(folder: &Path, name: &str, bytes: &[u8]) {
    std::fs::create_dir_all(folder).unwrap();
    std::fs::write(folder.join(name), bytes).unwrap();
}

#[test]
fn the_analysis_is_drawn_in_light_and_dark() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/grid-analysis");
    for dark in [false, true] {
        let mut app = grouped(&["c0", "c2"]);
        app.dark = dark;
        app.size = (800.0, 560.0);
        app.grid.set_collapsed([path(&[("c0", "Berlin")])]);
        app.grid.refresh(&app.rows).unwrap();
        let mut rt = run_view(app, managed);
        let aachen = group_row(&rt, 0);
        click(&mut rt, &aachen);
        rest(&mut rt);
        let pixels = picture(&mut rt);
        let png = rune_kit_extended::rune::image::encode_png_rgba8(SIZE.0, SIZE.1, &pixels);
        let name = if dark { "dark.png" } else { "light.png" };
        save(&folder, name, &png.unwrap());
    }
}
