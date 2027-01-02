//! `narrow-layouts@v1`, tables: cards of a grid, `NAR-001` to `NAR-007`, and shared rows of a pivot,
//! `NAR-008`.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::grid::{
    Aggregate, CellValue, ColumnSpec, ColumnView, Editor, Filter, PivotAggregate, ViewConfig,
};
use rune_kit_extended::rune::{El, ElementInfo, Key, Mods};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::grid::{DataGridEvent, DataGridState};
use rune_kit_extended::view::messages::MobileMessages;
use rune_kit_extended::view::tokens::Design;

use crate::fixture::{
    App, Rows, Window, arranged, change, chosen, column, edits, filter, id, ids, int, middle, open,
    says, sort, store, text,
};
use crate::pivot_window::{PivotApp, PivotWindow, by, open_pivot, sales};

const NARROW: f32 = 390.0;
const WIDE: f32 = 900.0;
const NAMES: [&str; 5] = ["Ada", "Bea", "Cem", "Dora", "Emil"];

/// Five people with a town and hours; the note of each is hidden.
fn people() -> Rows {
    let towns = ["Bonn", "Aachen", "Bonn", "Aachen", "Bonn"];
    let hours = [30, 10, 50, 20, 40];
    Rows {
        columns: ids(&["name", "town", "hours", "note"]),
        all: NAMES
            .iter()
            .zip(towns)
            .zip(hours)
            .enumerate()
            .map(|(at, ((name, town), hours))| {
                let cells = vec![text(name), text(town), int(hours), text("private")];
                (id(&format!("p{at}")), cells)
            })
            .collect(),
        above: Vec::new(),
    }
}

fn columns(edited: bool) -> Vec<ColumnSpec> {
    let mut hours = column("hours", "Hours", 150.0, edited.then_some(Editor::Integer));
    hours.aggregate = Some(Aggregate::Sum);
    vec![
        column("name", "Name", 200.0, None),
        column("town", "Town", 150.0, edited.then_some(Editor::Text)),
        hours,
        column("note", "Remark", 150.0, None),
    ]
}

/// The arrangement that hides the remark.
fn hidden(state: &DataGridState) -> ViewConfig {
    let views = state.views().into_iter().map(|one| ColumnView {
        visible: one.id.as_str() != "note",
        ..one
    });
    ViewConfig {
        columns: views.collect(),
        ..ViewConfig::default()
    }
}

fn app_of(state: DataGridState, rows: Rows, width: f32) -> App<Rows> {
    let mut app = App::new(state, rows);
    app.setup = |grid, _| grid.cards(true);
    app.react = store;
    app.size = (width, 1_200.0);
    app
}

fn people_app(edited: bool, width: f32) -> App<Rows> {
    let mut state = DataGridState::new("grid", columns(edited));
    state.set_config(hidden(&state)).unwrap();
    app_of(state, people(), width)
}

fn open_people(width: f32) -> Window<Rows> {
    open(people_app(true, width))
}

fn with_text(window: &Window<Rows>, words: &str) -> Vec<[f32; 4]> {
    let all = window.elements().into_iter();
    let all = all.filter(|one| one.text.as_deref() == Some(words) && one.visible[3] > 0.0);
    let mut all: Vec<_> = all.map(|one| one.rect).collect();
    all.sort_by(|a, b| a[1].total_cmp(&b[1]));
    all
}

/// The title of a card.
fn title(window: &Window<Rows>, name: &str) -> [f32; 4] {
    let all = with_text(window, name);
    assert_eq!(all.len(), 1, "{name}");
    all[0]
}

/// The first text with these words below the title of a card.
fn below(window: &Window<Rows>, name: &str, words: &str) -> [f32; 4] {
    let top = title(window, name)[1];
    let all = with_text(window, words);
    let found = all.into_iter().find(|one| one[1] > top);
    found.unwrap_or_else(|| panic!("no {words} below {name}"))
}

/// Each card has the titles of its columns; a table has them once.
fn is_cards(window: &Window<Rows>) -> bool {
    with_text(window, "Town").len() > 1
}

fn names_in_order(window: &Window<Rows>) -> Vec<&'static str> {
    let mut all: Vec<_> = NAMES
        .iter()
        .filter_map(|name| Some((with_text(window, name).first()?[1], *name)))
        .collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    all.into_iter().map(|(_, name)| name).collect()
}

/// `NAR-001`, J1.1: cards stand below each other, with the first column as title and the other shown
/// ones on a line each.
#[test]
fn nar001_rows_are_cards() {
    let window = open_people(NARROW);
    assert!(is_cards(&window));
    assert_eq!(names_in_order(&window), NAMES);
    assert!(
        NAMES
            .iter()
            .all(|name| (title(&window, name)[0] - title(&window, "Ada")[0]).abs() < 0.5)
    );
    for (name, town, hours) in [
        ("Ada", "Bonn", "30"),
        ("Bea", "Aachen", "10"),
        ("Cem", "Bonn", "50"),
    ] {
        for (label, value) in [("Town", town), ("Hours", hours)] {
            let (label, value) = (below(&window, name, label), below(&window, name, value));
            assert!(
                (middle(label).1 - middle(value).1).abs() < 6.0,
                "{name}: one line"
            );
            assert!(value[0] > label[0], "the title stands first");
        }
        let (town, hours) = (below(&window, name, "Town"), below(&window, name, "Hours"));
        assert!(hours[1] >= town[1] + town[3] - 1.0, "{name}: a line each");
    }
    assert!(!window.reads("private") && !window.reads("Remark"));
}

/// `NAR-001`, catalog *values*: narrow is less than 640 points that the grid itself gets, and only
/// with `cards(true)`.
#[test]
fn nar001_narrow_is_less_than_the_first_breakpoint() {
    assert!(is_cards(&open_people(639.0)));
    assert!(!is_cards(&open_people(640.0)));
    let mut app = people_app(true, NARROW);
    app.setup = |grid, _| grid.cards(false);
    assert!(!is_cards(&open(app)));
}

fn resize(window: &mut Window<Rows>, width: f32) {
    window.host(|app| app.size.0 = width);
}

/// `NAR-002`, J1.1 and J1.2: turning to the table and back keeps selection, order, filters, groups
/// and folding, and sends nothing.
#[test]
fn nar002_the_change_keeps_everything() {
    let mut window = open_people(NARROW);
    window.press_at(middle(title(&window, "Cem")));
    let mut config = window.app().grid.config().clone();
    config.sort = vec![sort("hours", true)];
    config.group = vec![id("town")];
    config.filters = vec![filter("hours", Filter::AtLeast(int(20)))];
    window.arrange(config.clone());
    let aachen = rune_kit_extended::model::grid::GroupPath::new([(id("town"), text("Aachen"))]);
    window.host(|app| app.grid.set_collapsed([aachen.clone()]));
    window.events();
    for width in [WIDE, NARROW] {
        resize(&mut window, width);
        assert_eq!(is_cards(&window), width < 640.0);
        assert_eq!(window.selection(), ["p2"]);
        assert!(window.app().grid.config().same_as(&config, &columns(true)));
        assert_eq!(window.app().grid.collapsed(), std::slice::from_ref(&aachen));
        assert_eq!(
            names_in_order(&window),
            ["Cem", "Emil", "Ada"],
            "Dora is folded away"
        );
        assert!(window.events().is_empty());
    }
}

/// `NAR-002`: an unfinished edit goes on in the other layout.
#[test]
fn nar002_an_unfinished_edit_goes_on() {
    let mut window = open_people(NARROW);
    window.press_twice_at(middle(below(&window, "Ada", "30")));
    window.replace("77");
    window.events();
    for width in [WIDE, NARROW] {
        resize(&mut window, width);
        let editor = window
            .elements()
            .into_iter()
            .find(|one| one.caret.is_some() && one.text.as_deref() == Some("77"));
        assert!(editor.is_some(), "at {width}");
        assert!(window.events().is_empty());
    }
    if window.editor().is_none() {
        window.press_at(middle(with_text(&window, "77")[0]));
    }
    window.key(Key::Enter);
    let all = edits(&window.events());
    assert_eq!(all, [vec![change("p0", "hours", int(30), int(77))]]);
}

/// `NAR-003`, J1.2: a tap selects a card, and two taps on a value edit it, with the events of the
/// table.
#[test]
fn nar003_cards_are_selected_and_edited() {
    let mut window = open_people(NARROW);
    window.press_at(middle(title(&window, "Bea")));
    assert_eq!(chosen(&window.events()), [["p1"]]);
    window.press_twice_at(middle(below(&window, "Cem", "50")));
    assert_eq!(
        window.editor().and_then(|one| one.text).as_deref(),
        Some("50")
    );
    window.replace("55");
    window.key(Key::Enter);
    let all = edits(&window.events());
    assert_eq!(all, [vec![change("p2", "hours", int(50), int(55))]]);
    below(&window, "Cem", "55");
}

/// `NAR-003`, J1.3: the arrow keys go through the values of a card and to the next card, and Enter
/// edits.
#[test]
fn nar003_keys_go_through_the_cards() {
    let mut window = open_people(NARROW);
    window.press_at(middle(title(&window, "Ada")));
    window.key_with(Key::Home, Mods::CMD);
    let mut seen = vec![window.cursor().unwrap()];
    for key in [
        Key::Right,
        Key::Right,
        Key::Left,
        Key::Left,
        Key::Down,
        Key::Down,
        Key::Down,
        Key::Down,
    ] {
        window.key(key);
        seen.push(window.cursor().unwrap());
    }
    for place in [("p0", "town"), ("p0", "hours")] {
        assert!(
            seen.contains(&(place.0.into(), place.1.into())),
            "{place:?} in {seen:?}"
        );
    }
    assert!(seen.iter().any(|one| one.0 == "p1"), "{seen:?}");
    window.press_at(middle(below(&window, "Ada", "30")));
    assert_eq!(window.cursor(), Some(("p0".into(), "hours".into())));
    window.key(Key::Enter);
    assert!(window.editor().is_some());
    window.replace("31");
    window.key(Key::Enter);
    assert_eq!(edits(&window.events()).len(), 1);
}

fn buttons(window: &Window<Rows>, template: &str) -> Vec<ElementInfo> {
    let all = window.elements().into_iter();
    let mut all: Vec<_> = all
        .filter(|one| one.role == "button")
        .filter(|one| {
            one.accessible_name
                .as_deref()
                .is_some_and(|name| says(template, name))
        })
        .collect();
    all.sort_by(|a, b| a.rect[1].total_cmp(&b.rect[1]));
    all
}

/// The distance of the lines of a card.
fn step(window: &Window<Rows>, name: &str) -> f32 {
    middle(below(window, name, "Hours")).1 - middle(below(window, name, "Town")).1
}

/// `NAR-003`, J1.2: with touch controls a card is dense until *Edit*; then one tap on a value opens
/// its editor, until *Done*.
#[test]
fn nar003_edit_opens_the_fields_of_a_card() {
    let open_touch = |edited: bool| {
        let mut app = people_app(edited, NARROW);
        app.touch = true;
        open(app)
    };
    let plain = open_touch(false);
    let mut window = open_touch(true);
    let texts = window.texts();
    assert!(
        buttons(&plain, &texts.card_edit).is_empty(),
        "nothing can be changed"
    );
    assert_eq!(buttons(&window, &texts.card_edit).len(), NAMES.len());
    assert!(
        (step(&window, "Ada") - step(&plain, "Ada")).abs() < 0.5,
        "as close as without editors"
    );
    let edit = buttons(&window, &texts.card_edit).swap_remove(0);
    window.press_at(middle(edit.rect));
    let touch = window.kit().ext::<Design>().size.touch;
    assert!(
        step(&window, "Ada") >= touch - 0.5,
        "each value is a target"
    );
    assert!(
        (step(&window, "Bea") - step(&plain, "Bea")).abs() < 0.5,
        "the others stay dense"
    );
    window.press_at(middle(below(&window, "Ada", "30")));
    assert!(window.editor().is_some(), "one tap");
    window.replace("35");
    window.key(Key::Enter);
    assert_eq!(edits(&window.events()).len(), 1);
    let done = buttons(&window, &texts.card_done);
    assert_eq!(done.len(), 1);
    window.press_at(middle(done[0].rect));
    assert!((step(&window, "Ada") - step(&plain, "Ada")).abs() < 0.5);
    assert!(buttons(&window, &texts.card_done).is_empty());
}

fn mobile(window: &Window<Rows>) -> MobileMessages {
    window.kit().ext::<MobileMessages>().into_owned()
}

fn order_button(window: &Window<Rows>) -> ElementInfo {
    let words = mobile(window);
    let all = window.elements().into_iter();
    let found = all.into_iter().find(|one| {
        let name = one.accessible_name.as_deref().unwrap_or("");
        matches!(one.role, "button" | "combobox")
            && (says(&words.cards_sort, name) || says(&words.cards_sorted, name))
    });
    found.expect("a control for the order")
}

/// `NAR-004`, J1.4: a control above the cards names the first sorted column, offers the columns and
/// changes the order of the table.
#[test]
fn nar004_the_order_is_chosen_above_the_cards() {
    let mut window = open_people(NARROW);
    let button = order_button(&window);
    assert!(button.rect[1] < title(&window, "Ada")[1], "above the cards");
    let before: Vec<_> = window.elements().into_iter().map(|one| one.path).collect();
    window.press_at(middle(button.rect));
    let new: Vec<_> = window
        .elements()
        .into_iter()
        .filter(|one| !before.contains(&one.path))
        .collect();
    let offer = |title: &str| {
        new.iter().find(|one| {
            let said = one.text.as_deref().or(one.accessible_name.as_deref());
            said.is_some_and(|said| said.contains(title))
        })
    };
    assert!(offer("Name").is_some() && offer("Town").is_some());
    window.events();
    window.press_at(middle(offer("Hours").expect("the hours").rect));
    assert_eq!(arranged(&window.events()), 1);
    let sorted = window.app().grid.config().sort.clone();
    assert_eq!((sorted.len(), &sorted[0].column), (1, &id("hours")));
    let mut expected = ["Bea", "Dora", "Ada", "Emil", "Cem"];
    if sorted[0].descending {
        expected.reverse();
    }
    assert_eq!(names_in_order(&window), expected);
    let button = order_button(&window);
    let said = format!(
        "{:?} {}",
        button.accessible_name,
        window.words_in(button.rect)
    );
    assert!(said.contains("Hours"), "{said}");
}

/// `NAR-005`, J1.5: a group shows its title, number and sum above its cards and folds.
#[test]
fn nar005_groups_stand_above_their_cards() {
    let mut window = open_people(NARROW);
    let mut config = window.app().grid.config().clone();
    config.group = vec![id("town")];
    window.arrange(config);
    window.events();
    // Aachen: Bea 10 and Dora 20; Bonn: Ada 30, Cem 50 and Emil 40.
    for (town, count, sum, first) in [("Aachen", "2", "30", "Bea"), ("Bonn", "3", "120", "Ada")] {
        let group = window.group(town);
        let words = window.words_in(group.rect);
        assert!(words.contains(count) && words.contains(sum), "{words}");
        assert!(group.rect[1] < title(&window, first)[1]);
    }
    let sign = window.chevron_in(window.group("Aachen").rect);
    window.press_at(middle(sign.rect));
    let events = window.events();
    let folds = events
        .iter()
        .filter(|one| matches!(one, DataGridEvent::CollapsedChanged(_)));
    assert_eq!(folds.count(), 1);
    assert_eq!(names_in_order(&window), ["Ada", "Cem", "Emil"]);
}

/// `NAR-006`, J1.5: each card has a box, and the one above ticks all.
#[test]
fn nar006_cards_have_boxes() {
    let mut state = DataGridState::new("grid", columns(true)).with_boxes();
    state.set_config(hidden(&state)).unwrap();
    let mut window = open(app_of(state, people(), NARROW));
    window.click("grid/tick/p1");
    window.click("grid/tick/p3");
    assert_eq!(window.selection(), ["p1", "p3"]);
    let places =
        ["p1", "p3"].map(|row| crate::support::rect(&window.rt, &format!("grid/tick/{row}"))[1]);
    assert!(places[0] < title(&window, "Cem")[1] && places[1] > title(&window, "Cem")[1]);
    window.click("grid/tick-all");
    assert_eq!(window.selection().len(), 5);
}

/// `NAR-007`, J1.6: a row below a row stands below its card, moved in for each level up to the
/// fourth.
#[test]
fn nar007_levels_are_moved_in() {
    let rows = Rows {
        columns: ids(&["name", "town"]),
        all: (0..6)
            .map(|at| {
                (
                    id(&format!("t{at}")),
                    vec![text(&format!("Level {at}")), text("Bonn")],
                )
            })
            .collect(),
        above: (0..6_usize)
            .map(|at| at.checked_sub(1).map(|above| id(&format!("t{above}"))))
            .collect(),
    };
    let columns = vec![
        column("name", "Name", 200.0, None),
        column("town", "Town", 150.0, None),
    ];
    let mut window = open(app_of(
        DataGridState::new("grid", columns).tree(),
        rows,
        NARROW,
    ));
    let places: Vec<_> = (0..6)
        .map(|at| title(&window, &format!("Level {at}")))
        .collect();
    assert!(places.windows(2).all(|pair| pair[0][1] < pair[1][1]));
    let moved: Vec<_> = places
        .windows(2)
        .map(|pair| pair[1][0] - pair[0][0])
        .collect();
    // Four levels show by their place: three steps in. The literal reading of `deepest` counts the
    // outermost level as the first or as none, so the fourth step is not asked for.
    assert!(moved[..3].iter().all(|one| *one > 2.0), "{moved:?}");
    assert!(moved[4].abs() < 0.5, "{moved:?}");
    window.host(|app| app.grid.set_closed_rows([id("t1")]));
    assert!(with_text(&window, "Level 1").len() == 1 && with_text(&window, "Level 2").is_empty());
}

fn story<R: 'static>(_: &App<R>, _: &Id, _: &Kit) -> El {
    rune_kit_extended::rune::text("This is a long remark about one person. ".repeat(5))
}

/// `NAR-007`, J1.6: details stand inside their card, and their text wraps.
#[test]
fn nar007_details_stand_in_their_card() {
    let mut app = people_app(true, NARROW);
    app.setup = |grid, _| grid.cards(true).details(story);
    let mut window = open(app);
    let sign = window.elements().into_iter().filter(|one| {
        one.key
            .as_deref()
            .is_some_and(|key| key.contains("chevron"))
    });
    let first = sign.min_by(|a, b| a.rect[1].total_cmp(&b.rect[1]));
    window.press_at(middle(first.expect("a sign").rect));
    let events = window.events();
    assert!(
        events
            .iter()
            .any(|one| matches!(one, DataGridEvent::DetailsChanged(rows) if *rows == ids(&["p0"])))
    );
    let all = window.elements();
    let details = all.iter().find(|one| {
        one.text
            .as_deref()
            .is_some_and(|text| text.starts_with("This is a long remark"))
    });
    let [left, top, width, height] = details.expect("the details").rect;
    assert!(top > title(&window, "Ada")[1] && top + height < title(&window, "Bea")[1]);
    assert!(
        left >= 0.0 && left + width <= NARROW && height > 40.0,
        "it wraps: {width} {height}"
    );
}

/// `narrow-layouts@v1`, quality: of 10,000 rows only the cards near the visible part are built.
#[test]
fn nar001_only_visible_cards_are_built() {
    let mut app = people_app(true, NARROW);
    app.rows.all = (0..10_000)
        .map(|at| {
            let cells = vec![
                text(&format!("N{at}")),
                text("Bonn"),
                int(1),
                CellValue::Missing,
            ];
            (id(&format!("n{at}")), cells)
        })
        .collect();
    app.refresh();
    let window = open(app);
    let all = window.elements();
    let built = all
        .iter()
        .filter(|one| one.text.as_deref() == Some("Town"))
        .count();
    // A card has three lines and is higher than 40 points: at most 30 stand in 1,200 points.
    assert!((5..=60).contains(&built), "{built}");
}

/// `NAR-030`: with touch controls each control of the cards has a name and is large enough.
#[test]
fn nar030_controls_of_cards_are_named_and_large() {
    let mut state = DataGridState::new("grid", columns(true)).with_boxes();
    state.set_config(hidden(&state)).unwrap();
    let mut app = app_of(state, people(), NARROW);
    app.touch = true;
    let window = open(app);
    let touch = window.kit().ext::<Design>().size.touch;
    let all = window.elements().into_iter();
    let all: Vec<_> = all
        .filter(|one| matches!(one.role, "button" | "checkbox" | "combobox"))
        .collect();
    // A box and an edit button for each card, the box above and the order.
    assert!(all.len() >= 2 * NAMES.len() + 2, "{}", all.len());
    for one in all {
        let name = one.accessible_name.unwrap_or_default();
        assert!(!name.is_empty(), "{}", one.path);
        let [_, _, width, height] = one.rect;
        assert!(
            width >= touch - 0.01 && height >= touch - 0.01,
            "{name}: {width} {height}"
        );
    }
}

fn shared(on: bool, width: f32) -> PivotWindow {
    let layout = by(&["region", "product"], &["year"], &[PivotAggregate::Sum]);
    let mut app = PivotApp::new(layout, sales());
    app.shared = on;
    app.size = (width, 500.0);
    open_pivot(app)
}

/// Where the first text with these words stands.
fn stands(window: &PivotWindow, words: &str) -> [f32; 4] {
    let all = window.elements().into_iter();
    let all = all.filter(|one| one.text.as_deref() == Some(words));
    let found = all.min_by(|a, b| a.rect[1].total_cmp(&b.rect[1]));
    found.unwrap_or_else(|| panic!("no {words}")).rect
}

/// `NAR-008`, J1.7: in a narrow pivot the row fields share a column that names them all, each level
/// further in; elsewhere each has its own.
#[test]
fn nar008_row_fields_share_a_column() {
    let window = shared(true, 360.0);
    let all = window.elements();
    let names_both = all.iter().any(|one| {
        let said = [&one.text, &one.accessible_name];
        said.iter().any(|one| {
            one.as_deref()
                .is_some_and(|said| said.contains("Region") && said.contains("Product"))
        })
    });
    assert!(names_both, "one title names both fields");
    let within = stands(&window, "Pen")[0] - stands(&window, "North")[0];
    assert!(within > 2.0, "{within}");
    for (on, width) in [(true, WIDE), (false, 360.0)] {
        let window = shared(on, width);
        let apart = stands(&window, "Pen")[0] - stands(&window, "North")[0];
        assert!(
            apart > within + 20.0,
            "a column of its own: {apart} {within}"
        );
    }
}

/// `NAR-008`, J1.7: cursor, folding and events are those of the wide table.
#[test]
fn nar008_events_are_those_of_the_wide_table() {
    let play = |mut window: PivotWindow| {
        let cell = window
            .named("gridcell", &["North", "2024", "14.60"])
            .remove(0);
        window.press(&cell);
        for key in [
            Key::Down,
            Key::Down,
            Key::Up,
            Key::Right,
            Key::Left,
            Key::Enter,
        ] {
            window.key(key);
        }
        let north = window.header("rowheader", "North");
        window.press(&north);
        window.key(Key::Enter);
        let events = window.events();
        assert!(events.len() >= 8, "{}", events.len());
        (format!("{events:?}"), window.cursor())
    };
    assert_eq!(play(shared(true, 360.0)), play(shared(true, WIDE)));
}

/// `NAR-030`: *Edit*, *Done* and the order of the cards work by keyboard.
#[test]
fn nar030_cards_are_used_by_keyboard() {
    let mut app = people_app(true, NARROW);
    app.touch = true;
    let mut window = open(app);
    let texts = window.texts();
    let edit = buttons(&window, &texts.card_edit).swap_remove(0);
    window.reach(&edit);
    window.key(Key::Enter);
    let done = buttons(&window, &texts.card_done);
    assert_eq!(done.len(), 1);
    window.reach(&done[0]);
    window.key(Key::Enter);
    assert!(buttons(&window, &texts.card_done).is_empty());
    window.events();
    for steps in 1..=4 {
        let button = order_button(&window);
        window.reach(&button);
        window.key(Key::Enter);
        for _ in 0..steps {
            window.key(Key::Down);
        }
        window.key(Key::Enter);
        if !window.app().grid.config().sort.is_empty() {
            break;
        }
    }
    assert_eq!(window.app().grid.config().sort.len(), 1);
    assert_eq!(arranged(&window.events()), 1);
}
