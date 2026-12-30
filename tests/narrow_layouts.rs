//! Narrow layouts (`narrow-layouts@v1`) without a window: a grid as cards.

// Helpers of a test are test code too; not every test file uses all helpers for phones.
#![allow(clippy::unwrap_used, dead_code)]
#![cfg(feature = "data-grid")]

#[path = "support/phone.rs"]
mod phone;

use phone::{names, nodes, press, rect, save, settle, tap, with_text};
use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::grid::{
    Aggregate, CellValue, ColumnSpec, Editor, RowSource, SortSpec, ViewConfig,
};
use rune_kit_extended::rune::{Cx, El, Env, Key, Runtime, col, text};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::grid::{DataGrid, DataGridEvent, DataGridState};

const PHONE: (f32, f32) = (390.0, 700.0);
const DESK: (f32, f32) = (900.0, 500.0);

struct Rows(Vec<(Id, [CellValue; 5])>, Vec<Option<Id>>);

impl RowSource for Rows {
    fn len(&self) -> usize {
        self.0.len()
    }
    fn id(&self, row: usize) -> &Id {
        &self.0[row].0
    }
    fn parent(&self, row: usize) -> Option<&Id> {
        self.1.get(row)?.as_ref()
    }
    fn value(&self, row: usize, column: &Id) -> CellValue {
        let at = COLUMNS.iter().position(|(id, ..)| *id == column.as_str());
        self.0[row].1[at.unwrap()].clone()
    }
}

const COLUMNS: [(&str, &str, Option<Editor>); 5] = [
    ("customer", "Customer", Some(Editor::Text)),
    ("status", "Status", None),
    ("city", "City", Some(Editor::Text)),
    ("items", "Items", Some(Editor::Integer)),
    ("note", "Note", None),
];

struct App {
    rows: Rows,
    grid: DataGridState,
    events: Vec<DataGridEvent>,
    dark: bool,
    cards: bool,
    details: bool,
    /// The width that the grid gets, where it is not that of the window.
    width: Option<f32>,
}

fn view(app: &App, cx: &mut Cx<App>) -> El {
    let kit = Kit::neutral(app.dark).with_touch_controls(cx.touch_controls());
    let grid = DataGrid::new(
        "Orders",
        |a: &App| &a.grid,
        |a: &mut App| &mut a.grid,
        |a: &App| &a.rows,
    )
    .cards(app.cards)
    .on_event(|a: &mut App, event, _| a.events.push(event));
    let grid = if app.details {
        grid.details(|_: &App, id: &Id, kit: &Kit| {
            let words =
                format!("The way of {id}: packed, handed over and on the road since Monday");
            text(words).font(kit.ty.small).color(kit.c.text_base).wrap()
        })
    } else {
        grid
    };
    let grid = grid.build(app, &kit);
    match app.width {
        Some(width) => col().w(width).h_full().child(grid),
        None => grid,
    }
}

fn app(count: usize) -> App {
    let names = ["Alpine Tools", "Birch & Co", "Cedar Works", "Delta Marine"];
    let cities = ["Bern", "Oslo", "Porto"];
    let states = ["Open", "Shipped"];
    let rows = (0..count).map(|n| {
        let text = |t: &str| CellValue::Text(t.into());
        let note = if n % 3 == 0 {
            "Leave the parcel with the neighbour on the second floor"
        } else {
            "None"
        };
        let cells = [
            text(&format!("{} {}", names[n % 4], n + 1)),
            text(states[n % 2]),
            text(cities[n % 3]),
            CellValue::Integer(n as i64 * 7 % 50),
            text(note),
        ];
        (Id::new(format!("r{n}")), cells)
    });
    let rows = Rows(rows.collect(), Vec::new());
    let columns = COLUMNS.into_iter().map(|(id, title, editor)| ColumnSpec {
        id: Id::new(id),
        title: title.into(),
        width: 150.0,
        editor,
        aggregate: (id == "items").then_some(Aggregate::Sum),
    });
    let mut grid = DataGridState::new("grid", columns.collect());
    grid.refresh(&rows).unwrap();
    App {
        rows,
        grid,
        events: Vec::new(),
        dark: false,
        cards: true,
        details: false,
        width: None,
    }
}

fn run(app: App, size: (f32, f32), touch: bool) -> Runtime<App> {
    let mut rt = Runtime::new(app, view, size, Env::new(false, 2.0));
    rt.set_touch_controls(touch);
    with_text(&mut rt);
    settle(&mut rt);
    settle(&mut rt);
    rt
}

fn card(rt: &Runtime<App>, row: &str) -> [f32; 4] {
    let key = rt.elements().into_iter().find(|e| {
        let end = e.path.rsplit('/').next().unwrap_or_default();
        end.contains(row)
    });
    key.unwrap_or_else(|| panic!("no card {row}")).rect
}

fn events(rt: &mut Runtime<App>) -> Vec<DataGridEvent> {
    std::mem::take(&mut rt.state.events)
}

/// How many titles of columns the table shows.
fn headers(rt: &Runtime<App>) -> usize {
    let title = |id: &str| format!("/header/{id}");
    let all = rt.elements();
    let shown = |id: &str| all.iter().any(|e| e.path.ends_with(&title(id)));
    COLUMNS.iter().filter(|(id, ..)| shown(id)).count()
}

// --- J1: a table on a phone ---

#[test]
fn nar001_nar002_a_narrow_grid_shows_cards_and_a_wide_one_the_table() {
    let rt = run(app(12), PHONE, true);
    let rows = names(&rt, "row");
    let second = "Birch & Co 2, Status: Shipped, City: Oslo, Items: 7, Note: None";
    assert!(rows.iter().any(|r| r == second), "{rows:#?}");
    // All of a card is in the window.
    for e in rt.elements() {
        assert!(
            e.rect[0] + e.rect[2] <= PHONE.0 + 0.5,
            "{} {:?}",
            e.path,
            e.rect
        );
    }

    let rt = run(app(12), DESK, false);
    assert!(rt.find("grid/cards/sort").is_none());
    assert_eq!(headers(&rt), COLUMNS.len());

    let off = App {
        cards: false,
        ..app(12)
    };
    let rt = run(off, PHONE, true);
    assert!(rt.find("grid/cards/sort").is_none(), "only where asked for");
}

#[test]
fn nar001_a_long_grid_builds_only_the_cards_near_the_window() {
    let built = |count| names(&run(app(count), PHONE, true), "row").len();
    let (few, many) = (built(100), built(10_000));
    assert!((2..40).contains(&many), "{many}");
    assert_eq!(few, many);
}

#[test]
fn nar003_a_tap_selects_two_edit_and_the_table_keeps_the_selection() {
    let narrow = Some(PHONE.0);
    let start = App {
        width: narrow,
        ..app(12)
    };
    // The width that the grid gets decides, not that of the window.
    let mut rt = run(start, DESK, true);
    let place = card(&rt, "r1");
    tap(&mut rt, place, 0.0);
    let chosen = vec![Id::new("r1")];
    assert_eq!(
        events(&mut rt),
        [DataGridEvent::SelectionChanged(chosen.clone())]
    );

    rt.state.width = None;
    settle(&mut rt);
    settle(&mut rt);
    assert_eq!(headers(&rt), COLUMNS.len());
    assert_eq!(rt.state.grid.selection(), chosen);
    assert_eq!(events(&mut rt), []);
}

#[test]
fn nar003_a_card_stays_dense_until_its_button_opens_the_values() {
    let mut rt = run(app(12), PHONE, true);
    let high = |rt: &Runtime<App>| card(rt, "r0")[3];
    let button = "grid/edit/r0";
    let dense = high(&rt);
    assert!(
        dense < PHONE.1 / 2.0,
        "two cards fit on the screen: {dense}"
    );
    assert!(rect(&rt, button)[3] >= 44.0 && rect(&rt, button)[2] >= 44.0);
    assert!(rt.find("grid/edit/r0/city").is_none());
    assert!(names(&rt, "button").contains(&"Edit Alpine Tools 1".to_owned()));

    let place = rect(&rt, button);
    tap(&mut rt, place, 0.0);
    assert!(high(&rt) > dense);
    assert_eq!(events(&mut rt), [], "nothing is selected by it");
    assert!(names(&rt, "button").contains(&"Done with Alpine Tools 1".to_owned()));
    save(&mut rt, PHONE, "narrow-layouts", "card-open");
    let city = rect(&rt, "grid/edit/r0/city");
    assert!(city[3] >= 44.0, "{city:?}");
    let items = rect(&rt, "grid/edit/r0/items");
    assert!(
        city[1] + city[3] <= items[1] + 0.5,
        "no target over another"
    );
    assert!(rt.find("grid/edit/r0/customer").is_some(), "the title too");
    assert!(rt.find("grid/edit/r0/status").is_none(), "has no editor");

    tap(&mut rt, city, 1.0);
    assert_eq!(rt.state.grid.selection(), [Id::new("r0")]);
    press(&mut rt, Key::End);
    press(&mut rt, Key::Backspace);
    press(&mut rt, Key::Enter);
    let edited = events(&mut rt).into_iter().find_map(|event| match event {
        DataGridEvent::Edited(changes) => Some(changes),
        _ => None,
    });
    let edited = edited.expect("one tap opens the editor");
    assert_eq!(edited[0].column, Id::new("city"));
    assert_eq!(edited[0].after, CellValue::Text("Ber".into()));

    let place = rect(&rt, button);
    tap(&mut rt, place, 2.0);
    assert_eq!(high(&rt), dense);

    let desk = App {
        width: Some(PHONE.0),
        ..app(12)
    };
    let rt = run(desk, DESK, false);
    assert!(rt.find(button).is_none(), "a pointer needs no button");
}

#[test]
fn nar003_an_entry_that_cannot_be_read_stays_when_another_value_is_tapped() {
    for (typed, reads) in [("x", false), ("5", true)] {
        let mut rt = run(app(12), PHONE, true);
        for (time, key) in [(0.0, "grid/edit/r0"), (1.0, "grid/edit/r0/items")] {
            let place = rect(&rt, key);
            tap(&mut rt, place, time);
        }
        press(&mut rt, Key::Text(typed.into()));
        events(&mut rt);
        let place = rect(&rt, "grid/edit/r0/city");
        tap(&mut rt, place, 2.0);
        let column = if reads { "city" } else { "items" };
        let cursor = rt.state.grid.cursor().unwrap();
        assert_eq!(cursor, (Id::new("r0"), Id::new(column)));
        assert!(rt.find("grid/editor").is_some());
        let says = "This is no valid value for the column";
        let shown = rt.elements();
        let says = shown.iter().any(|e| e.text.as_deref() == Some(says));
        assert_eq!(says, !reads);
        let edits = events(&mut rt);
        let edits = edits
            .iter()
            .filter(|e| matches!(e, DataGridEvent::Edited(_)));
        assert_eq!(edits.count(), usize::from(reads));
    }
}

#[test]
fn nar006_the_box_of_a_card_names_the_row_as_the_card_does() {
    let mut start = app(1);
    start.rows.0[0].1[0] = CellValue::Boolean(true);
    start.grid = start.grid.with_boxes();
    start.grid.refresh(&start.rows).unwrap();
    let rt = run(start, PHONE, true);
    let boxes = names(&rt, "check-box");
    assert!(boxes.iter().any(|name| name.contains("Yes")), "{boxes:?}");
    assert!(
        names(&rt, "row")
            .iter()
            .any(|name| name.starts_with("Yes,"))
    );
}

#[test]
fn nar003_the_keys_go_from_value_to_value_and_edit() {
    let mut rt = run(app(12), PHONE, false);
    rt.state.grid.select_row(&Id::new("r1"));
    press(&mut rt, Key::Tab);
    press(&mut rt, Key::Tab);
    assert!(rt.has_focus());
    press(&mut rt, Key::Down);
    assert_eq!(rt.state.grid.selection(), [Id::new("r2")]);
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Right);
    let column = rt.state.grid.cursor().unwrap().1;
    assert_eq!(column, Id::new("city"));
    press(&mut rt, Key::Enter);
    let [left, _, width, _] = rect(&rt, "grid/editor");
    assert!(left > 0.0 && left + width <= PHONE.0);
    press(&mut rt, Key::Text("X".into()));
    press(&mut rt, Key::Enter);
    let edits = events(&mut rt).into_iter();
    let edits: Vec<_> = edits
        .filter_map(|e| match e {
            DataGridEvent::Edited(changes) => Some(changes),
            _ => None,
        })
        .collect();
    assert_eq!(edits.len(), 1);
    assert_eq!(edits[0][0].column, Id::new("city"));
}

#[test]
fn nar004_the_order_is_chosen_above_the_cards() {
    let mut rt = run(app(12), PHONE, true);
    let mut buttons = names(&rt, "button");
    buttons.retain(|name| !name.starts_with("Edit "));
    assert_eq!(buttons, ["Sort"]);
    let at = rect(&rt, "grid/cards/sort");
    assert!(at[3] >= 44.0);
    tap(&mut rt, at, 0.0);
    let at = rect(&rt, "grid/cards/sort/items");
    assert!(at[3] >= 44.0);
    tap(&mut rt, at, 1.0);
    let all = events(&mut rt);
    let [DataGridEvent::ConfigChanged(config)] = &all[..] else {
        panic!("{all:?}");
    };
    let order = SortSpec {
        column: Id::new("items"),
        descending: false,
    };
    assert_eq!(config.sort, [order]);
    let buttons = names(&rt, "button");
    assert_eq!(buttons[0], "Sorted by Items");
    assert!(buttons.contains(&"Sort by Items: ascending, place 1".to_owned()));
}

#[test]
fn nar005_groups_fold_in_cards_too() {
    let mut start = app(12);
    let config = ViewConfig {
        group: vec![Id::new("status")],
        ..ViewConfig::default()
    };
    start.grid.set_config(config).unwrap();
    start.grid.refresh(&start.rows).unwrap();
    let mut rt = run(start, PHONE, true);
    let rows = names(&rt, "row");
    let group = rows.iter().find(|r| r.starts_with("Open (6)"));
    assert!(group.unwrap().contains("Items: "), "{rows:#?}");
    save(&mut rt, PHONE, "narrow-layouts", "cards-grouped");
    let at = nodes(&rt, "row").len();
    press(&mut rt, Key::Tab);
    press(&mut rt, Key::Tab);
    assert!(rt.has_focus());
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Left);
    assert!(matches!(
        events(&mut rt).last(),
        Some(DataGridEvent::CollapsedChanged(all)) if all.len() == 1
    ));
    assert_ne!(nodes(&rt, "row").len(), 0);
    assert!(at > 0);
}

#[test]
fn nar006_boxes_select_several_cards() {
    let mut start = app(6);
    start.grid = start.grid.with_boxes();
    let mut rt = run(start, PHONE, true);
    for (nth, row) in ["r0", "r1"].into_iter().enumerate() {
        let at = rect(&rt, &format!("grid/tick/{row}"));
        tap(&mut rt, at, 1.0 + nth as f64);
    }
    let ids = ["r0", "r1"].map(Id::new).to_vec();
    assert_eq!(rt.state.grid.selection(), ids);
    save(&mut rt, PHONE, "narrow-layouts", "cards-boxes");
    let at = rect(&rt, "grid/tick-all");
    tap(&mut rt, at, 5.0);
    assert_eq!(rt.state.grid.selection().len(), 6);
}

#[test]
fn nar007_rows_below_rows_and_details_open_in_cards() {
    let mut start = app(6);
    start.rows.1 = (0..6)
        .map(|n| (n % 3 != 0).then(|| Id::new(format!("r{}", n / 3 * 3))))
        .collect();
    start.grid = start.grid.tree();
    start.details = true;
    start.grid.set_opened_details([Id::new("r1")]);
    start.grid.refresh(&start.rows).unwrap();
    let mut rt = run(start, PHONE, true);
    // The row that belongs to another stands further to the right.
    let left = |rt: &Runtime<App>, words: &str| {
        let all = rt.elements();
        let found = all.iter().find(|e| e.text.as_deref() == Some(words));
        found.unwrap_or_else(|| panic!("no {words}")).rect[0]
    };
    assert!(left(&rt, "Birch & Co 2") > left(&rt, "Alpine Tools 1"));
    let rows = names(&rt, "row");
    assert!(rows.iter().any(|r| r.contains("Birch & Co 2")), "{rows:#?}");
    let [left, _, width, height] = rect(&rt, "grid/details/r1");
    assert!(
        left + width <= PHONE.0 && height > 32.0,
        "{left} {width} {height}"
    );
    save(&mut rt, PHONE, "narrow-layouts", "cards-tree");
}

#[test]
fn nar001_pictures_in_light_and_dark() {
    for (dark, look) in [(false, "light"), (true, "dark")] {
        let mut rt = run(App { dark, ..app(12) }, PHONE, true);
        let at = rect(&rt, "grid/cards/sort");
        tap(&mut rt, at, 0.0);
        rt.state.grid.select_row(&Id::new("r1"));
        settle(&mut rt);
        save(&mut rt, PHONE, "narrow-layouts", &format!("cards-{look}"));
    }
}
