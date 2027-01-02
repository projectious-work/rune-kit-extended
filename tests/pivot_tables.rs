//! The pivot (`pivot-tables@v3`) without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "data-grid")]

use std::collections::BTreeSet;
use std::path::Path;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::grid::{
    CellValue, ColumnSpec, Editor, Measure, PivotAggregate, PivotAxis, PivotField, PivotLayout,
    PivotLimits, RowSource,
};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, ScrollSpec, col, row};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::grid::{PivotEvent, PivotFields, PivotState, PivotView};
use serde_json::Value;

struct Rows(Vec<(Id, [CellValue; 4])>);

impl RowSource for Rows {
    fn len(&self) -> usize {
        self.0.len()
    }
    fn id(&self, row: usize) -> &Id {
        &self.0[row].0
    }
    fn value(&self, row: usize, column: &Id) -> CellValue {
        let at = ["region", "city", "year", "amount"]
            .iter()
            .position(|c| *c == column.as_str());
        at.map_or(CellValue::Missing, |at| self.0[row].1[at].clone())
    }
}

struct App {
    rows: Rows,
    pivot: PivotState,
    events: Vec<PivotEvent>,
    dark: bool,
}

fn text(value: &str) -> CellValue {
    CellValue::Text(value.into())
}

fn record(region: &str, city: &str, year: i64, amount: i64) -> [CellValue; 4] {
    [
        text(region),
        text(city),
        CellValue::Integer(year),
        CellValue::Integer(amount),
    ]
}

fn rows(records: Vec<[CellValue; 4]>) -> Rows {
    let records = records.into_iter().enumerate();
    Rows(
        records
            .map(|(at, r)| (Id::new(format!("o{at}")), r))
            .collect(),
    )
}

fn sales() -> Rows {
    rows(vec![
        record("North", "Bonn", 2025, 10),
        record("North", "Bonn", 2025, 20),
        record("North", "Kiel", 2026, 6),
        record("South", "Ulm", 2025, 30),
    ])
}

fn columns() -> Vec<ColumnSpec> {
    let column = |id: &str, title: &str, editor| ColumnSpec {
        id: Id::new(id),
        title: title.into(),
        width: 100.0,
        editor,
        aggregate: None,
    };
    vec![
        column("region", "Region", Some(Editor::Text)),
        column("city", "City", Some(Editor::Text)),
        column("year", "Year", None),
        column("amount", "Amount", Some(Editor::Integer)),
    ]
}

fn measure(column: &str, aggregate: PivotAggregate) -> Measure {
    Measure {
        column: Id::new(column),
        aggregate,
    }
}

fn layout() -> PivotLayout {
    PivotLayout {
        rows: vec![PivotField::new("region"), PivotField::new("city")],
        columns: vec![PivotField::new("year")],
        measures: vec![measure("amount", PivotAggregate::Sum)],
        ..PivotLayout::default()
    }
}

fn app_of(rows: Rows, layout: PivotLayout) -> App {
    let mut pivot = PivotState::new("sales", columns());
    pivot.set_layout(layout, &rows).unwrap();
    App {
        rows,
        pivot,
        events: Vec::new(),
        dark: false,
    }
}

fn app() -> App {
    app_of(sales(), layout())
}

fn view_of() -> PivotView<App, Rows> {
    PivotView::new(
        "Sales",
        |a: &App| &a.pivot,
        |a: &mut App| &mut a.pivot,
        |a: &App| &a.rows,
    )
    .on_event(|a: &mut App, event, _| a.events.push(event))
}

/// The pivot beside its field lists, nested in a page.
fn page(app: &App, _: &mut Cx<App>) -> El {
    let kit = Kit::neutral(app.dark);
    let fields = PivotFields::new(
        |a: &App| &a.pivot,
        |a: &mut App| &mut a.pivot,
        |a: &App| &a.rows,
    )
    .foldable(true)
    .on_event(|a: &mut App, event, _| a.events.push(event));
    let side = col()
        .key("side")
        .w(330.0)
        .self_stretch()
        .min_h(0.0)
        .scroll(ScrollSpec::default())
        .child(fields.build(app, &kit));
    row()
        .key("page")
        .fill(kit.c.bg_base)
        .grow(1.0)
        .self_stretch()
        .items_stretch()
        .child(side)
        .child(view_of().build(app, &kit))
}

const SIZE: (u32, u32) = (1000, 640);

fn settle(rt: &mut Runtime<App>) {
    rt.invalidate();
    for _ in 0..4 {
        rt.frame(1.0 / 60.0);
    }
}

fn run(app: App) -> Runtime<App> {
    #[allow(clippy::cast_precision_loss)]
    let size = (SIZE.0 as f32, SIZE.1 as f32);
    let mut rt = Runtime::new(app, page, size, Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

fn press_with(rt: &mut Runtime<App>, key: Key, mods: Mods) {
    rt.key(KeyEvent { key, mods });
    settle(rt);
}

fn press(rt: &mut Runtime<App>, key: Key) {
    press_with(rt, key, Mods::default());
}

fn click(rt: &mut Runtime<App>, key: &str) {
    rt.click(key);
    settle(rt);
}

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

/// The names of the nodes with this role.
fn names(rt: &mut Runtime<App>, role: &str) -> Vec<String> {
    let tree: Value = serde_json::from_str(&rt.accessibility_json().to_string()).unwrap();
    let mut nodes = Vec::new();
    walk(&tree, &mut nodes);
    let all = nodes.iter().filter(|n| n["role"] == role);
    all.map(|n| n["name"].as_str().unwrap_or_default().to_owned())
        .collect()
}

fn focused(rt: &Runtime<App>) -> String {
    let found = rt.elements().into_iter().find(|e| e.focused);
    found.and_then(|e| e.key).unwrap_or_default()
}

fn drills(app: &App) -> Vec<Vec<String>> {
    let rows = app.events.iter().filter_map(|e| match e {
        PivotEvent::Drill { rows, .. } => Some(rows.iter().map(ToString::to_string).collect()),
        _ => None,
    });
    rows.collect()
}

/// The layouts that were reported, and no other event.
fn taken(rt: &mut Runtime<App>) -> Vec<PivotEvent> {
    std::mem::take(&mut rt.state.events)
}

#[test]
fn j1_cells_are_named_by_their_headers() {
    let mut rt = run(app());
    let cells = names(&mut rt, "grid-cell");
    for wanted in [
        "North; 2025; Amount, sum: 30",
        "North, Bonn; Total; Amount, sum: 30",
        "North, Kiel; 2025; Amount, sum: empty",
        "Total; Total; Amount, sum: 66",
    ] {
        assert!(cells.iter().any(|c| c == wanted), "{wanted} in {cells:?}");
    }
    let rows = names(&mut rt, "row-header");
    assert_eq!(rows, ["North", "Bonn", "Kiel", "South", "Ulm", "Total"]);
    let columns = names(&mut rt, "column-header");
    for wanted in ["2025", "2026", "Total", "Amount, sum", "Region", "Year"] {
        assert!(
            columns.iter().any(|c| c == wanted),
            "{wanted} in {columns:?}"
        );
    }
}

#[test]
fn j2_fold_by_pointer_and_keyboard_and_move_the_cursor() {
    let mut rt = run(app());
    click(&mut rt, "sales/row/0");
    assert!(matches!(
        taken(&mut rt)[..],
        [PivotEvent::FoldChanged { .. }]
    ));
    let rows = names(&mut rt, "row-header");
    assert_eq!(rows, ["North, folded", "South", "Ulm", "Total"]);
    // Folding changes no number.
    assert!(
        names(&mut rt, "grid-cell")
            .iter()
            .any(|c| c == "North; 2025; Amount, sum: 30")
    );
    press(&mut rt, Key::Enter);
    assert!(matches!(
        taken(&mut rt)[..],
        [PivotEvent::FoldChanged { .. }]
    ));
    assert_eq!(names(&mut rt, "row-header").len(), 6);
    // Right goes from the open member to its values, and Down to the next line.
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Down);
    let events = taken(&mut rt);
    assert_eq!(events.len(), 2, "{events:?}");
    let target = rt.state.pivot.cursor().unwrap();
    assert_eq!(target.rows.len(), 2);
    assert_eq!(target.rows[1].1, text("Bonn"));
    assert_eq!(target.measure, Some(0));
    // Left returns to the header of the line, and on a member without members to its parent.
    press(&mut rt, Key::Left);
    press(&mut rt, Key::Left);
    assert_eq!(rt.state.pivot.cursor().unwrap().rows.len(), 1);
    press(&mut rt, Key::Left);
    assert_eq!(names(&mut rt, "row-header")[0], "North, folded");
    press(&mut rt, Key::Right);
    assert_eq!(names(&mut rt, "row-header")[0], "North");
    // At the first line Left of the parent has nowhere to go and reports nothing.
    taken(&mut rt);
    press(&mut rt, Key::Home);
    press_with(
        &mut rt,
        Key::Home,
        Mods {
            ctrl: true,
            ..Mods::default()
        },
    );
    taken(&mut rt);
    press(&mut rt, Key::Up);
    assert!(matches!(taken(&mut rt)[..], [PivotEvent::CursorChanged(_)]));
    assert_eq!(
        rt.state.pivot.cursor().unwrap().columns[0].1,
        CellValue::Integer(2025)
    );
    press(&mut rt, Key::Up);
    assert!(taken(&mut rt).is_empty(), "no level above");
}

/// The pivot alone, whose row fields share a column where the view is narrow.
fn shared(size: (f32, f32), on: bool) -> Runtime<App> {
    fn on_view(app: &App, _: &mut Cx<App>) -> El {
        view_of().shared_rows(true).build(app, &Kit::neutral(false))
    }
    fn off_view(app: &App, _: &mut Cx<App>) -> El {
        view_of().build(app, &Kit::neutral(false))
    }
    let view = if on { on_view } else { off_view };
    let mut rt = Runtime::new(app(), view, size, Env::new(false, 1.0));
    settle(&mut rt);
    settle(&mut rt);
    rt
}

#[test]
fn nar008_the_row_fields_share_a_column_in_a_narrow_view_of_a_host_that_asks() {
    let across = |rt: &Runtime<App>, key: &str| {
        let [x, _, width, _] = rt.presented(key).unwrap().0;
        (x, width)
    };
    let mut rt = shared((360.0, 600.0), true);
    let titles = names(&mut rt, "column-header");
    assert!(titles.contains(&"Region / City".to_owned()), "{titles:?}");
    let (outer, whole) = across(&rt, "sales/row/0");
    let (inner, less) = across(&rt, "sales/row/1");
    assert!(whole < 180.0, "{whole}");
    assert!(inner > outer && inner - outer < whole / 2.0, "{inner}");
    assert!((inner + less - outer - whole).abs() < 0.5);

    // Cursor, folding and events are those of the wide table.
    let steps = |rt: &mut Runtime<App>| {
        click(rt, "sales/row/0");
        for key in [Key::Enter, Key::Right, Key::Down, Key::Right, Key::Right] {
            press(rt, key);
        }
        taken(rt)
    };
    let events = steps(&mut rt);
    let mut wide = shared((900.0, 600.0), true);
    assert_eq!(events, steps(&mut wide));
    // The value under the cursor stands beside the headers and inside of the view.
    let (first, _) = across(&rt, "sales/row/0");
    let focus = rt.state.pivot.cursor().unwrap();
    assert_eq!(focus.rows.len(), 2);
    assert!((first - outer).abs() < 0.5, "the headers stay in place");

    // Wide, or without the wish of the host, each field has its column.
    for mut rt in [wide, shared((360.0, 600.0), false)] {
        let titles = names(&mut rt, "column-header");
        assert!(titles.contains(&"City".to_owned()), "{titles:?}");
        let (outer, _) = across(&rt, "sales/row/0");
        let (inner, _) = across(&rt, "sales/row/1");
        assert!(inner - outer > 100.0, "{inner}");
    }
}

#[test]
fn j3_drill_into_a_total_and_a_value() {
    let mut rt = run(app());
    click(&mut rt, "sales/cell/0/0");
    press(&mut rt, Key::Enter);
    assert_eq!(drills(&rt.state), [["o0", "o1"]]);
    rt.state.events.clear();
    // North, Kiel has no row in 2025.
    click(&mut rt, "sales/cell/2/0");
    press(&mut rt, Key::Enter);
    assert!(drills(&rt.state).is_empty());
    // A header without members gives the rows of its total.
    click(&mut rt, "sales/row/4");
    press(&mut rt, Key::Enter);
    assert_eq!(drills(&rt.state), [["o3"]]);
    rt.state.events.clear();
    // Enough time passes that the next press is not part of a double press.
    for _ in 0..60 {
        rt.frame(1.0 / 60.0);
    }
    click(&mut rt, "sales/cell/5/2");
    click(&mut rt, "sales/cell/5/2");
    assert_eq!(drills(&rt.state), [["o0", "o1", "o2", "o3"]]);
}

/// Opens the menu of a line and takes one of its choices.
fn choose(rt: &mut Runtime<App>, menu: &str, choice: &str) {
    click(rt, menu);
    glide(rt);
    click(rt, &format!("{menu}/{choice}"));
    glide(rt);
}

/// Menus open and lists glide to their new places.
fn glide(rt: &mut Runtime<App>) {
    for _ in 0..20 {
        settle(rt);
    }
}

fn layout_of(rt: &mut Runtime<App>) -> PivotLayout {
    match taken(rt).as_slice() {
        [PivotEvent::LayoutChanged(layout)] => layout.clone(),
        other => panic!("one layout change, not {other:?}"),
    }
}

#[test]
fn j4_fields_move_by_menu_and_change() {
    let mut rt = run(app());
    choose(&mut rt, "sales/fields/field/city/more", "across");
    let l = layout_of(&mut rt);
    assert_eq!(l.rows.len(), 1);
    assert_eq!(l.columns[1].column, Id::new("city"));
    choose(&mut rt, "sales/fields/field/city/more", "across");
    assert_eq!(layout_of(&mut rt).rows[1].column, Id::new("city"));
    choose(&mut rt, "sales/fields/field/city/more", "earlier");
    assert_eq!(layout_of(&mut rt).rows[0].column, Id::new("city"));
    // At the first place there is no way further up.
    choose(&mut rt, "sales/fields/field/city/more", "earlier");
    assert!(taken(&mut rt).is_empty());
    press(&mut rt, Key::Escape);
    glide(&mut rt);
    choose(&mut rt, "sales/fields/field/amount/add", "values");
    let l = layout_of(&mut rt);
    assert_eq!(l.measures[1], measure("amount", PivotAggregate::Count));
    choose(&mut rt, "sales/fields/field/city/order", "descending");
    assert!(layout_of(&mut rt).rows[0].order.descending);
    choose(&mut rt, "sales/fields/field/city/order", "0/ascending");
    assert_eq!(layout_of(&mut rt).rows[0].order.measure, Some(0));
    choose(&mut rt, "sales/fields/value/1/more", "remove");
    assert_eq!(layout_of(&mut rt).measures.len(), 1);
    choose(&mut rt, "sales/fields/field/year/more", "remove");
    assert!(layout_of(&mut rt).columns.is_empty());
    choose(&mut rt, "sales/fields/field/year/add", "columns");
    assert_eq!(layout_of(&mut rt).columns[0].column, Id::new("year"));
    let buttons = names(&mut rt, "button");
    for wanted in [
        "Options of City",
        "Options of Amount, sum",
        "Add Amount",
        "Change the summary of Amount, now sum",
        "Change the order of City, now by Amount, sum, ascending",
    ] {
        assert!(
            buttons.iter().any(|b| b == wanted),
            "{wanted} in {buttons:?}"
        );
    }
}

#[test]
fn pvt035_every_function_is_offered_by_name() {
    let mut rt = run(app());
    click(&mut rt, "sales/fields/value/0/aggregate");
    glide(&mut rt);
    let offered = names(&mut rt, "menu-item-radio");
    assert_eq!(
        offered,
        [
            "Sum",
            "Count",
            "Average",
            "Smallest",
            "Largest",
            "Different values"
        ]
    );
    click(&mut rt, "sales/fields/value/0/aggregate/mean");
    glide(&mut rt);
    let l = layout_of(&mut rt);
    assert_eq!(l.measures, [measure("amount", PivotAggregate::Mean)]);
    // A function that the same column shows already cannot be chosen a second time.
    choose(&mut rt, "sales/fields/field/amount/add", "values");
    assert_eq!(
        layout_of(&mut rt).measures[1].aggregate,
        PivotAggregate::Sum
    );
    choose(&mut rt, "sales/fields/value/1/aggregate", "mean");
    assert!(taken(&mut rt).is_empty());
}

#[test]
fn pvt036_the_menu_of_a_field_works_by_keyboard_and_gives_the_focus_back() {
    let mut rt = run(app());
    let button = "sales/fields/field/city/more";
    click(&mut rt, button);
    glide(&mut rt);
    press(&mut rt, Key::Escape);
    glide(&mut rt);
    assert_eq!(focused(&rt), button);
    press(&mut rt, Key::Enter);
    glide(&mut rt);
    let offered = names(&mut rt, "menu-item");
    assert_eq!(
        offered,
        [
            "Move City earlier",
            "Move City later",
            "Move City to columns",
            "Remove City"
        ]
    );
    // Up from the first choice is the last one: the field leaves the rows.
    press(&mut rt, Key::End);
    press(&mut rt, Key::Enter);
    glide(&mut rt);
    assert_eq!(layout_of(&mut rt).rows.len(), 1);
    // The focus went with the field to the list of those that are not used.
    assert_eq!(focused(&rt), "sales/fields/field/city/add");
}

#[test]
fn pvt037_the_lists_fold_away_behind_a_button() {
    let mut rt = run(app());
    click(&mut rt, "sales/fields/fold");
    glide(&mut rt);
    assert_eq!(taken(&mut rt), [PivotEvent::FieldsShown(false)]);
    assert!(!rt.state.pivot.fields_shown());
    assert!(rt.find("sales/fields/rows").is_none());
    // The focus stays, so the same key opens them again.
    press(&mut rt, Key::Enter);
    glide(&mut rt);
    assert_eq!(taken(&mut rt), [PivotEvent::FieldsShown(true)]);
    assert!(rt.find("sales/fields/rows").is_some());
}

#[test]
fn pvt038_the_function_stands_below_the_name() {
    let mut rt = run(app());
    let titles = names(&mut rt, "column-header");
    assert!(titles.iter().any(|t| t == "Amount, sum"), "{titles:?}");
    let shown = |key: &str| {
        let found = rt.element_details(key).unwrap();
        found.displayed_text().unwrap().to_owned()
    };
    assert_eq!(shown("sales/measure/0/name"), "Amount");
    assert_eq!(shown("sales/measure/0/function"), "Sum");
    let place = |key: &str| rt.presented(key).unwrap().0;
    let (name, function) = (
        place("sales/measure/0/name"),
        place("sales/measure/0/function"),
    );
    assert!(function[1] >= name[1] + name[3], "{function:?} {name:?}");
    assert!(function[3] < name[3], "the function is not smaller");
}

fn centre(rt: &Runtime<App>, key: &str) -> (f32, f32) {
    rt.find(key).unwrap_or_else(|| panic!("{key} is not shown"))
}

/// The middle of the lower edge of an element, inside it.
#[allow(clippy::cast_possible_truncation)]
fn foot(rt: &mut Runtime<App>, key: &str) -> (f32, f32) {
    let tree: Value = serde_json::from_str(&rt.accessibility_json().to_string()).unwrap();
    let mut nodes = Vec::new();
    walk(&tree, &mut nodes);
    let found = nodes.iter().find(|n| n["key"] == key).unwrap();
    let [x, y, width, height] = [0, 1, 2, 3].map(|at| found["bounds"][at].as_f64().unwrap() as f32);
    (x + width / 2.0, y + height - 2.0)
}

fn carry(rt: &mut Runtime<App>, from: &str, to: (f32, f32)) {
    let from = centre(rt, from);
    rt.pointer_down(from.0, from.1);
    for step in 1..=8_u8 {
        let share = f32::from(step) / 8.0;
        rt.pointer_move(
            from.0 + (to.0 - from.0) * share,
            from.1 + (to.1 - from.1) * share,
        );
        rt.frame(1.0 / 60.0);
    }
}

fn drag(rt: &mut Runtime<App>, from: &str, to: (f32, f32)) {
    carry(rt, from, to);
    rt.pointer_up(to.0, to.1);
    glide(rt);
}

#[test]
fn pvt039_while_a_field_is_carried_the_lists_show_where_it_goes() {
    let mut rt = run(app());
    let year = centre(&rt, "sales/fields/field/year/handle");
    let before = picture(&mut rt);
    // The upper half of a field: the gap above it.
    let upper = (year.0, year.1 - 8.0);
    carry(&mut rt, "sales/fields/field/city/handle", upper);
    glide(&mut rt);
    // The field floats with the pointer, held where it was taken.
    let floating = rt.app_drag_preview_rect().unwrap();
    let grip = floating[1] + floating[3] / 2.0;
    assert!((grip - upper.1).abs() < 1.0, "{floating:?} at {upper:?}");
    assert_ne!(picture(&mut rt), before, "nothing shows the target");
    save(&mut rt, "carried");
    // Nothing moved away below the pointer.
    assert_eq!(centre(&rt, "sales/fields/field/year/handle"), year);
    // Escape puts it back, and nothing stays marked.
    press(&mut rt, Key::Escape);
    rt.pointer_up(upper.0, upper.1);
    glide(&mut rt);
    assert!(taken(&mut rt).is_empty());
    assert_eq!(rt.state.pivot.layout(), &layout());
    // The lower half: the gap below it.
    let lower = (year.0, year.1 + 8.0);
    drag(&mut rt, "sales/fields/field/city/handle", lower);
    let columns = layout_of(&mut rt).columns;
    let columns: Vec<_> = columns.iter().map(|f| f.column.as_str()).collect();
    assert_eq!(columns, ["year", "city"]);
}

#[test]
fn pvt039_a_field_moves_down_in_its_own_list() {
    let mut rt = run(app());
    let city = centre(&rt, "sales/fields/field/city/handle");
    drag(
        &mut rt,
        "sales/fields/field/region/handle",
        (city.0, city.1 + 8.0),
    );
    let rows = layout_of(&mut rt).rows;
    let rows: Vec<_> = rows.iter().map(|f| f.column.as_str()).collect();
    assert_eq!(rows, ["city", "region"]);
    // The gap above the next field is where it stands already.
    let region = centre(&rt, "sales/fields/field/region/handle");
    let upper = (region.0, region.1 - 8.0);
    drag(&mut rt, "sales/fields/field/city/handle", upper);
    assert!(taken(&mut rt).is_empty());
}

#[test]
fn j4_fields_move_by_dragging() {
    let mut rt = run(app());
    // Below the last field of the list, onto the list itself: at its end.
    let columns = foot(&mut rt, "sales/fields/columns");
    drag(&mut rt, "sales/fields/field/city/handle", columns);
    let events = taken(&mut rt);
    let [PivotEvent::LayoutChanged(l)] = events.as_slice() else {
        panic!("one layout change, not {events:?}");
    };
    assert_eq!(l.columns[1].column, Id::new("city"));
    // Onto the upper half of a field: before it.
    let year = centre(&rt, "sales/fields/field/year/handle");
    let year = (year.0, year.1 - 8.0);
    drag(&mut rt, "sales/fields/field/city/handle", year);
    let events = taken(&mut rt);
    let [PivotEvent::LayoutChanged(l)] = events.as_slice() else {
        panic!("one layout change, not {events:?}");
    };
    assert_eq!(l.columns[0].column, Id::new("city"));
    // Dropped where it stands: nothing.
    let same = centre(&rt, "sales/fields/field/city/handle");
    drag(
        &mut rt,
        "sales/fields/field/city/handle",
        (same.0 + 9.0, same.1),
    );
    assert!(taken(&mut rt).is_empty());
}

#[test]
fn j4_a_change_above_a_limit_changes_nothing_and_says_why() {
    let rows = sales();
    let mut pivot = PivotState::new("sales", columns()).limits(PivotLimits {
        column_headers: 3,
        ..PivotLimits::default()
    });
    pivot.set_layout(layout(), &rows).unwrap();
    let mut rt = run(App {
        rows,
        pivot,
        events: Vec::new(),
        dark: false,
    });
    choose(&mut rt, "sales/fields/field/city/more", "across");
    assert!(taken(&mut rt).is_empty());
    assert_eq!(rt.state.pivot.layout(), &layout());
    let alerts = names(&mut rt, "alert");
    assert_eq!(
        alerts,
        ["The pivot would be too large. Nothing was changed."]
    );
}

#[test]
fn j5_copy_with_headers_and_neutralized_formulas() {
    let rows = rows(vec![record("=1+1", "Bonn", 2025, 4)]);
    let mut l = layout();
    l.rows.pop();
    let mut rt = run(app_of(rows, l));
    click(&mut rt, "sales/cell/0/0");
    press_with(
        &mut rt,
        Key::Command('c'),
        Mods {
            ctrl: true,
            ..Mods::default()
        },
    );
    let copied = rt.take_copy_request().unwrap();
    assert_eq!(
        copied.content().text(),
        "\t2025\tTotal\r\n\tAmount, sum\tAmount, sum\r\n'=1+1\t4\t4\r\nTotal\t4\t4\r\n"
    );
}

/// Many members on both axes.
fn large() -> App {
    let records = (0..20_000_i64).map(|at| {
        record(
            &format!("Region {}", at % 7),
            &format!("City {}", at % 900),
            2000 + at % 60,
            at % 97,
        )
    });
    app_of(rows(records.collect()), layout())
}

#[test]
fn pvt020_headers_stay_and_only_near_cells_are_built() {
    let mut rt = run(large());
    let built = names(&mut rt, "grid-cell").len();
    assert!(built > 40 && built < 600, "{built} cells");
    let top = centre(&rt, "sales/measure/0");
    let side = centre(&rt, "sales/row/0");
    click(&mut rt, "sales/cell/0/0");
    press_with(
        &mut rt,
        Key::End,
        Mods {
            ctrl: true,
            ..Mods::default()
        },
    );
    // The view glides to the corner.
    for _ in 0..15 {
        settle(&mut rt);
    }
    let lines = rt.state.pivot.pivot().count();
    assert_eq!(lines, 20_000);
    let cells = names(&mut rt, "grid-cell");
    assert!(cells.len() < 600, "{} cells", cells.len());
    assert!(
        cells.iter().any(|c| c.starts_with("Total; Total;")),
        "the last corner is built"
    );
    let headers = names(&mut rt, "row-header");
    assert!(headers.iter().any(|h| h == "Total"), "{headers:?}");
    let shown = names(&mut rt, "column-header");
    assert!(shown.iter().any(|h| h == "Total"), "{shown:?}");
    // The headers did not leave with the values.
    let measure = (0..61)
        .rev()
        .find_map(|at| rt.find(&format!("sales/measure/{at}")))
        .unwrap();
    assert!((measure.1 - top.1).abs() < 1.0, "{measure:?} {top:?}");
    assert!(names(&mut rt, "row-header").len() < 40);
    let last = rt
        .state
        .pivot
        .pivot()
        .lines(PivotAxis::Rows, &BTreeSet::new());
    let total = centre(&rt, &format!("sales/row/{}", last.len() - 1));
    assert!((total.0 - side.0).abs() < 30.0, "{total:?} {side:?}");
}

#[test]
fn pvt028_what_stands_in_place_of_an_empty_table() {
    let mut l = layout();
    l.measures.clear();
    let mut rt = run(app_of(sales(), l));
    // Beside the live region of the runtime, which has no name.
    let mut said = names(&mut rt, "status");
    said.retain(|name| !name.is_empty());
    assert_eq!(said, ["Add a field to the values to see numbers"]);
    assert!(names(&mut rt, "grid").is_empty());
}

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

#[allow(clippy::disallowed_methods)]
fn save(rt: &mut Runtime<App>, name: &str) {
    for _ in 0..60 {
        rt.frame(1.0 / 60.0);
    }
    let pixels = picture(rt);
    let folder = Path::new("target/gallery/pivot-tables");
    std::fs::create_dir_all(folder).unwrap();
    let bytes = rune_kit_extended::rune::image::encode_png_rgba8(SIZE.0, SIZE.1, &pixels).unwrap();
    std::fs::write(folder.join(name), bytes).unwrap();
}

#[test]
fn pictures_in_light_and_dark() {
    for (dark, name) in [(false, "light"), (true, "dark")] {
        let mut app = app();
        app.dark = dark;
        let mut rt = run(app);
        click(&mut rt, "sales/cell/1/0");
        save(&mut rt, &format!("{name}.png"));
        let mut app = large();
        app.dark = dark;
        let mut rt = run(app);
        // Far to the right and down, then back a little, so that both headers cover values.
        let at = centre(&rt, "sales/cell/0/0");
        click(&mut rt, "sales/cell/0/0");
        for _ in 0..30 {
            press(&mut rt, Key::Right);
        }
        rt.wheel(at.0, at.1, -333.0);
        settle(&mut rt);
        save(&mut rt, &format!("{name}-scrolled.png"));
    }
}

#[cfg(feature = "serde")]
#[test]
fn pvt034_a_stored_layout_reads_back_and_names_another_version() {
    use rune_kit_extended::model::grid::{CellValue, Filter, FilterSpec};
    let mut arranged = layout();
    arranged.filters = vec![FilterSpec {
        column: Id::new("region"),
        filter: Filter::Is(vec![CellValue::Text("North".into())]),
    }];
    let stored = serde_json::to_string(&arranged).unwrap();
    let filters = r#""filters":[["region",{"is":[{"text":"North"}]}]]"#;
    assert!(stored.contains(filters), "{stored}");
    let read: PivotLayout = serde_json::from_str(&stored).unwrap();
    assert_eq!(serde_json::to_string(&read).unwrap(), stored);
    let newer = r#"{"schema_version":7,"anything":true}"#;
    let refused = serde_json::from_str::<PivotLayout>(newer).unwrap_err();
    assert!(refused.to_string().contains("unsupported_version 7"));
}

#[test]
fn pvt039_a_value_goes_to_the_shown_gap_where_its_column_stands_already() {
    let mut l = layout();
    l.rows = ["amount", "city", "region"].map(PivotField::new).into();
    l.columns.clear();
    let mut rt = run(app_of(sales(), l));
    let city = centre(&rt, "sales/fields/field/city/handle");
    let below = (city.0, city.1 + 8.0);
    drag(&mut rt, "sales/fields/value/0/handle", below);
    let rows = layout_of(&mut rt).rows;
    let rows: Vec<_> = rows.iter().map(|f| f.column.as_str()).collect();
    assert_eq!(rows, ["city", "amount", "region"]);
}

#[test]
fn pvt039_a_value_that_the_host_removes_during_the_drag_moves_no_other() {
    let mut l = layout();
    l.measures.push(measure("amount", PivotAggregate::Mean));
    let mut rt = run(app_of(sales(), l));
    let year = centre(&rt, "sales/fields/field/year/handle");
    carry(&mut rt, "sales/fields/value/0/handle", year);
    let mut other = rt.state.pivot.layout().clone();
    other.measures.remove(0);
    let app = &mut rt.state;
    app.pivot.set_layout(other.clone(), &app.rows).unwrap();
    glide(&mut rt);
    let year = centre(&rt, "sales/fields/field/year/handle");
    rt.pointer_move(year.0, year.1);
    rt.pointer_up(year.0, year.1);
    glide(&mut rt);
    assert!(taken(&mut rt).is_empty());
    assert_eq!(rt.state.pivot.layout(), &other);
}

#[test]
fn pvt023_the_cell_with_the_cursor_is_whole() {
    let many = (0..80).map(|i| record(&format!("R{i:02}"), "X", 2025, i));
    let mut l = layout();
    l.rows = vec![PivotField::new("region")];
    let mut rt = run(app_of(rows(many.collect()), l));
    click(&mut rt, "sales/cell/0/0");
    for _ in 0..40 {
        press(&mut rt, Key::Down);
    }
    glide(&mut rt);
    let cell = rt.presented("sales/cell/40/0").unwrap().0;
    #[allow(clippy::cast_precision_loss)]
    let foot = SIZE.1 as f32;
    assert!(cell[1] + cell[3] <= foot + 0.5, "cut off: {cell:?}");
}

#[test]
fn tcw021_a_column_of_values_keeps_its_width_while_others_come() {
    let mut rt = run(app());
    let place = |rt: &Runtime<App>, key: &str| {
        let all = rt.elements();
        let found = all.iter().find(|e| e.key.as_deref() == Some(key));
        found.unwrap_or_else(|| panic!("{key} is not there")).rect
    };
    let before = [0, 1, 2].map(|at| place(&rt, &format!("sales/measure/{at}")));
    let [x, y, w, h] = place(&rt, "sales/edge/value/1");
    let (x, y) = (x + w / 2.0 - 1.0, y + h / 2.0);
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_move(x + 40.0, y);
    rt.pointer_up(x + 40.0, y);
    settle(&mut rt);
    // 2026 is wider, 2025 as before, and the totals give way.
    let after = [0, 1, 2].map(|at| place(&rt, &format!("sales/measure/{at}")));
    assert_eq!(after[0], before[0]);
    assert!((after[1][2] - before[1][2] - 40.0).abs() < 1.5);
    assert!((after[2][0] - before[2][0] - 40.0).abs() < 1.5);
    // The values stand below their titles.
    assert!((place(&rt, "sales/cell/0/2")[0] - after[2][0]).abs() < 1.5);

    // An earlier year comes before it.
    let mut more = sales();
    let new = record("North", "Kiel", 2024, 5);
    more.0.push((Id::new("new"), new));
    rt.state.pivot.refresh(&more).unwrap();
    rt.state.rows = more;
    settle(&mut rt);
    glide(&mut rt);
    assert_eq!(place(&rt, "sales/measure/1")[2], before[1][2]);
    assert_eq!(place(&rt, "sales/measure/2")[2], after[1][2]);

    // Another measure has nothing to do with that width.
    let other = PivotLayout {
        measures: vec![measure("amount", PivotAggregate::Count)],
        ..layout()
    };
    let App { pivot, rows, .. } = &mut rt.state;
    pivot.set_layout(other, rows).unwrap();
    settle(&mut rt);
    glide(&mut rt);
    assert_eq!(place(&rt, "sales/measure/2")[2], before[2][2]);
}

/// The cursor names a header by the number of its column, so the header is called the same, also
/// beside a column with another width.
#[test]
fn tcw021_the_headers_of_columns_keep_their_names() {
    let mut rt = run(app());
    let named = |rt: &Runtime<App>| {
        let all = rt.elements();
        let keys = all.iter().filter_map(|e| e.key.as_deref());
        let keys = keys.filter(|k| k.starts_with("sales/column/0/"));
        keys.map(str::to_owned).collect::<Vec<_>>()
    };
    let before = named(&rt);
    assert!(before.iter().any(|k| k == "sales/column/0/1"), "{before:?}");
    let all = rt.elements();
    let edge = all
        .iter()
        .find(|e| e.key.as_deref() == Some("sales/edge/value/0"));
    let [x, y, w, h] = edge.unwrap().rect;
    let (x, y) = (x + w / 2.0 - 1.0, y + h / 2.0);
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_move(x + 40.0, y);
    rt.pointer_up(x + 40.0, y);
    settle(&mut rt);
    glide(&mut rt);
    assert_eq!(named(&rt), before);
}

#[test]
fn tcw015_wide_row_headers_leave_room_for_the_values() {
    let mut rt = run(app());
    let edges = |rt: &Runtime<App>| {
        let all = rt.elements();
        let sides = all.iter().filter(|e| {
            let key = e.key.as_deref().unwrap_or_default();
            key.starts_with("sales/edge/row/")
        });
        sides.map(|e| e.rect).collect::<Vec<_>>()
    };
    let [x, y, w, h] = *edges(&rt).last().expect("an edge");
    let (x, y) = (x + w / 2.0 - 1.0, y + h / 2.0);
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_move(x + 1_900.0, y);
    rt.pointer_up(x + 1_900.0, y);
    settle(&mut rt);
    glide(&mut rt);
    let all = rt.elements();
    let grid = all.iter().find(|e| e.key.as_deref() == Some("sales/grid"));
    let [left, _, wide, _] = grid.unwrap().rect;
    let now = edges(&rt).last().unwrap()[0];
    assert!(now > x + 100.0, "it got wider: {now}");
    assert!(now < left + wide - 60.0, "{now} of {wide}");
}

#[test]
fn tcw001_long_members_and_titles_stay_in_their_boxes() {
    let long = "The very long name of a region that nobody can read in one short column";
    let mut columns = columns();
    columns[3].title = long.into();
    let rows = rows(vec![record(long, "Bonn", 2025, 10)]);
    let mut pivot = PivotState::new("sales", columns);
    pivot.set_layout(layout(), &rows).unwrap();
    let mut rt = run(App {
        rows,
        pivot,
        events: Vec::new(),
        dark: false,
    });
    settle(&mut rt);
    let all = rt.elements();
    let mut found = 0;
    for e in all.iter().filter(|e| e.path.contains("sales%2Fgrid")) {
        let (true, Some(up)) = (e.text.is_some(), e.parent) else {
            continue;
        };
        let (own, place) = (e.rect, all[up].rect);
        assert!(
            own[0] >= place[0] && own[0] + own[2] <= place[0] + place[2] + 0.5,
            "{e:?}"
        );
        found += usize::from(e.text_cut);
    }
    assert!(found >= 2, "both names are shortened");
}
