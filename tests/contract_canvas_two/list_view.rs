//! Lists on the canvas, `CNV-240` to `CNV-259`: what shows and what a user does.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::canvas::{
    FieldKind, Layout, Object, RecordField, RecordSort, RecordValue, Records,
};
use rune_kit_extended::rune::{Key, Runtime};
use rune_kit_extended::view::canvas::CanvasState;
use rune_kit_extended::view::messages::CanvasRecordsMessages;

use crate::lists::{START, choice, choices, fill, list, names, on};
use crate::rig::{
    ALT, App, Setup, act, canvas, close, controls, double_at, drag, edit, enter, fits, hold, holds,
    id, middle, object_of, open, open_with, overlap, place, press_ground, shows, spot, spots,
    times,
};
use crate::support::{focused, nodes, press, press_with, settle, type_text};

pub const AREA: [f32; 4] = [100.0, 100.0, 900.0, 600.0];

pub fn words() -> CanvasRecordsMessages {
    CanvasRecordsMessages::default()
}

pub fn records(rt: &Runtime<App>) -> &Records {
    match object_of(canvas(rt), "l") {
        Object::Records(list) => list,
        other => panic!("{other:?}"),
    }
}

pub fn value(rt: &Runtime<App>, record: &Id, field: &str) -> Option<RecordValue> {
    let all = records(rt).record(record).unwrap();
    all.values.get(&id(field)).cloned()
}

/// A list with three records, one in each column, two of them with days.
fn three() -> (Records, Vec<Id>) {
    let mut list = list();
    let all = [("Alpha", "todo"), ("Bravo", "doing"), ("Gamma", "done")];
    let ids = fill(&mut list, &all);
    list.set_days(&ids[0], [START, START + 4]).unwrap();
    list.set_days(&ids[1], [START + 10, START + 14]).unwrap();
    (list, ids)
}

fn inside(list: Records, layout: Layout) -> Runtime<App> {
    let mut rt = open(on(list, layout, AREA));
    // The head of the list, where no record is.
    let at = place(&rt, [AREA[0] + AREA[2] / 2.0, AREA[1] + AREA[3] - 20.0]);
    double_at(&mut rt, at);
    rt
}

/// `CNV-240`: the same records as a table, as cards and as bars, light and dark and 340 points wide.
#[test]
fn cnv240_the_same_records_show_in_three_ways() {
    for dark in [false, true] {
        for layout in [Layout::Table, Layout::Columns, Layout::Timeline] {
            let (list, _) = three();
            let canvas = on(list, layout, [10.0, 10.0, 340.0, 600.0]);
            let setup = Setup {
                dark,
                ..Setup::default()
            };
            let mut rt = open_with(CanvasState::new(canvas), setup);
            for name in ["Alpha", "Bravo"] {
                assert!(shows(&mut rt, name), "{name} in {layout:?}");
            }
        }
    }
}

/// `CNV-243`: the list says how many of its records show.
#[test]
fn cnv243_the_list_says_how_many_show() {
    let (mut list, _) = three();
    list.filters = vec![rune_kit_extended::model::canvas::RecordFilter {
        field: id("name"),
        test: rune_kit_extended::model::canvas::FilterTest::Contains("amma".into()),
    }];
    let mut rt = open(on(list, Layout::Table, AREA));
    assert!(shows(&mut rt, "Gamma") && !shows(&mut rt, "Alpha"));
    let template = words().shown;
    let all = nodes(&mut rt);
    let said = all.iter().filter_map(|n| n["name"].as_str());
    let said: Vec<&str> = said.filter(|t| fits(&template, t)).collect();
    // One of three.
    assert!(
        said.iter().any(|t| t.contains('1') && t.contains('3')),
        "{said:?}"
    );
}

/// `CNV-253`: nothing lies on another, and each record that shows has its place.
#[test]
fn cnv253_each_record_has_its_own_place() {
    let mut list = list();
    let all: Vec<String> = (10..22).map(|n| format!("Rec{n}")).collect();
    let all: Vec<(&str, &str)> = all
        .iter()
        .zip(["todo", "doing", "done"].iter().cycle())
        .map(|(name, state)| (name.as_str(), *state))
        .collect();
    let ids = fill(&mut list, &all);
    for (own, day) in ids.iter().zip(0..) {
        list.set_days(own, [START + day, START + day + 3]).unwrap();
    }
    for layout in [Layout::Table, Layout::Columns, Layout::Timeline] {
        let rt = open(on(list.clone(), layout, [20.0, 20.0, 1_100.0, 860.0]));
        let places: Vec<[f32; 4]> = all.iter().map(|(name, _)| spot(&rt, name)).collect();
        for (n, one) in places.iter().enumerate() {
            for other in &places[n + 1..] {
                assert!(!overlap(*one, *other), "{layout:?}: {one:?} {other:?}");
            }
        }
    }
}

/// `CNV-245`, `CNV-254`: a dragged card floats at the pointer and goes into the column where it is let go.
#[test]
fn cnv254_a_card_goes_to_the_column_where_it_is_let_go() {
    let (list, ids) = three();
    let mut rt = inside(list, Layout::Columns);
    let (from, to) = (middle(spot(&rt, "Alpha")), middle(spot(&rt, "Gamma")));
    let before = canvas(&rt).clone();
    hold(&mut rt, from, to);
    // It floats: the card is at the pointer, while nothing has changed yet.
    let near = |r: &[f32; 4]| {
        let wide = [r[0] - 8.0, r[1] - 8.0, r[2] + 16.0, r[3] + 16.0];
        holds(wide, [to.0, to.1, 0.0, 0.0])
    };
    let floating = spots(&rt, "Alpha");
    assert!(floating.iter().any(near), "{floating:?} at {to:?}");
    assert_eq!(*canvas(&rt), before);
    rt.pointer_up(to.0, to.1);
    settle(&mut rt);
    assert_eq!(value(&rt, &ids[0], "state"), Some(choice("done")));
    assert_eq!(records(&rt).records().len(), 3);
    edit(&mut rt, |s| assert!(s.undo()));
    assert_eq!(*canvas(&rt), before);
    assert!(!rt.state.state.can_undo());
}

/// The width of a day and where the day `START` begins, from two bars that are ten days apart.
fn days(rt: &Runtime<App>) -> (f32, f32) {
    let (one, two) = (bar(rt, "Alpha"), bar(rt, "Bravo"));
    let day = (two[0] - one[0]) / 10.0;
    assert!(day > 0.5, "the bars stand by their days: {one:?} {two:?}");
    (day, one[0])
}

/// The bar of a record: of all places with its name the one that is as long as its days. The name of the
/// line stands at the same place for each record, so it cannot be that one.
fn bar(rt: &Runtime<App>, name: &str) -> [f32; 4] {
    let other = if name == "Alpha" { "Bravo" } else { "Alpha" };
    let others = spots(rt, other);
    let own = spots(rt, name);
    let free = own
        .into_iter()
        .filter(|r| others.iter().all(|o| !close(r[0], o[0], 1.0)));
    let wide = free.max_by(|a, b| a[2].total_cmp(&b[2]));
    wide.unwrap_or_else(|| panic!("no bar of {name}"))
}

/// `CNV-255`: a dragged bar moves both days by whole days.
#[test]
fn cnv255_a_dragged_bar_moves_both_days() {
    let (list, ids) = three();
    let mut rt = inside(list, Layout::Timeline);
    let (day, _) = days(&rt);
    let (x, y) = middle(bar(&rt, "Alpha"));
    drag(&mut rt, (x, y), (x + day * 3.2, y));
    assert_eq!(
        records(&rt).days_of(records(&rt).record(&ids[0]).unwrap()),
        Some([START + 3, START + 7])
    );
    edit(&mut rt, |s| assert!(s.undo()));
    assert_eq!(value(&rt, &ids[0], "from"), Some(RecordValue::Date(START)));
}

/// `CNV-255`: a dragged end moves that day alone, and not beyond the other.
#[test]
fn cnv255_a_dragged_end_moves_one_day() {
    let (list, ids) = three();
    let mut rt = inside(list, Layout::Timeline);
    let (day, _) = days(&rt);
    let [x, y, w, h] = bar(&rt, "Alpha");
    let end = (x + w - 2.0, y + h / 2.0);
    drag(&mut rt, end, (end.0 + day * 2.0, end.1));
    let both = |rt: &Runtime<App>| records(rt).days_of(records(rt).record(&ids[0]).unwrap());
    assert_eq!(both(&rt), Some([START, START + 6]));
    let [x, y, w, h] = bar(&rt, "Alpha");
    let end = (x + w - 2.0, y + h / 2.0);
    drag(&mut rt, end, (end.0 - day * 12.0, end.1));
    assert_eq!(both(&rt), Some([START, START]));
}

/// `CNV-256`: a drag across the line of a record without days gives it the days that it covered.
#[test]
fn cnv256_a_drag_across_an_empty_line_sets_the_days() {
    let (list, ids) = three();
    let mut rt = inside(list, Layout::Timeline);
    let (day, left) = days(&rt);
    let y = middle(spot(&rt, "Gamma")).1;
    // From the middle of the day START + 1 to the middle of START + 3.
    drag(&mut rt, (left + day * 1.5, y), (left + day * 3.5, y));
    let own = records(&rt).record(&ids[2]).unwrap();
    assert_eq!(records(&rt).days_of(own), Some([START + 1, START + 3]));
}

/// `CNV-257`: a line of a table goes between others, unless the list is sorted.
#[test]
fn cnv257_a_line_can_be_dragged_unless_the_list_is_sorted() {
    let (mut list, _) = three();
    let pull = |rt: &mut Runtime<App>| {
        let (from, to) = (spot(rt, "Alpha"), spot(rt, "Gamma"));
        // The line is held at its left end and let go below the last one.
        let x = from[0] + 4.0;
        let end = (x, to[1] + to[3] - 2.0);
        drag(rt, (x, from[1] + from[3] / 2.0), end);
    };
    let mut rt = inside(list.clone(), Layout::Table);
    pull(&mut rt);
    assert_eq!(names(records(&rt)), ["Bravo", "Gamma", "Alpha"]);
    list.sorts = vec![RecordSort {
        field: id("name"),
        falling: false,
    }];
    let mut rt = inside(list, Layout::Table);
    let before = canvas(&rt).clone();
    pull(&mut rt);
    assert_eq!(*canvas(&rt), before);
}

/// Chooses the first record of a table in its first field with the arrow keys.
fn to_first(rt: &mut Runtime<App>) {
    times(rt, &Key::Left, 9);
    times(rt, &Key::Up, 9);
}

/// `CNV-245`, `CNV-258`: with the keys alone a card goes to the next column, as one step to undo.
#[test]
fn cnv258_a_card_moves_with_the_keys() {
    let (list, ids) = three();
    let mut rt = inside(list, Layout::Columns);
    times(&mut rt, &Key::Left, 4);
    times(&mut rt, &Key::Up, 4);
    let before = canvas(&rt).clone();
    press_with(&mut rt, Key::Right, ALT);
    assert_eq!(value(&rt, &ids[0], "state"), Some(choice("doing")));
    edit(&mut rt, |s| assert!(s.undo()));
    assert_eq!(*canvas(&rt), before);
}

/// `CNV-258`: Enter writes, and a text that does not fit its field keeps the field open and says so.
#[test]
fn cnv258_a_wrong_text_keeps_the_field_open() {
    let fields = vec![RecordField::new("size", "Size", FieldKind::Number)];
    let mut list = Records::new("Sizes", fields).unwrap();
    let own = list.add("", None).unwrap();
    let mut rt = inside(list, Layout::Table);
    to_first(&mut rt);
    press(&mut rt, Key::Enter);
    type_text(&mut rt, "many");
    let field = focused(&rt);
    press(&mut rt, Key::Enter);
    assert_eq!(focused(&rt), field);
    let wrong = nodes(&mut rt).iter().any(|n| {
        let states = n["states"].as_array();
        states.is_some_and(|all| all.iter().any(|s| s == "invalid"))
    });
    assert!(wrong, "the field says that its text is wrong");
    assert_eq!(value(&rt, &own, "size"), None);
    times(&mut rt, &Key::Backspace, 4);
    type_text(&mut rt, "7");
    press(&mut rt, Key::Enter);
    assert_eq!(value(&rt, &own, "size"), Some(RecordValue::Number(7.0)));
}

/// `CNV-258`: Escape ends the writing before it leaves the list, and what was written stays when the user
/// goes elsewhere.
#[test]
fn cnv258_written_text_stays_when_the_user_leaves() {
    let fields = vec![RecordField::new("name", "Name", FieldKind::Text)];
    let mut list = Records::new("Names", fields).unwrap();
    let own = list.add("", None).unwrap();
    let mut rt = inside(list, Layout::Table);
    to_first(&mut rt);
    press(&mut rt, Key::Enter);
    type_text(&mut rt, "lost");
    press(&mut rt, Key::Escape);
    // Still in the list: Enter writes again.
    press(&mut rt, Key::Enter);
    times(&mut rt, &Key::Backspace, 6);
    type_text(&mut rt, "kept");
    press_ground(&mut rt);
    assert_eq!(
        value(&rt, &own, "name"),
        Some(RecordValue::Text("kept".into()))
    );
}

/// `CNV-259`: a list without fields offers to start with tasks.
#[test]
fn cnv259_an_empty_list_offers_a_start() {
    let list = Records::new("New", Vec::new()).unwrap();
    let mut rt = open(on(list, Layout::Table, AREA));
    enter(&mut rt, "l");
    act(&mut rt, &words().start);
    assert!(!records(&rt).fields().is_empty());
}

/// `CNV-259`: a layout without the field that it needs offers to add it.
#[test]
fn cnv259_a_layout_offers_the_field_that_it_needs() {
    let words = words();
    let fields = || vec![RecordField::new("name", "Name", FieldKind::Text)];
    for (layout, offer) in [
        (Layout::Columns, &words.add_state),
        (Layout::Timeline, &words.add_days),
    ] {
        let list = Records::new("New", fields()).unwrap();
        let mut rt = open(on(list, layout, AREA));
        enter(&mut rt, "l");
        act(&mut rt, offer);
        let now = records(&rt);
        match layout {
            Layout::Columns => assert!(now.column_field().is_some()),
            _ => assert!(now.span_fields()[0].is_some()),
        }
        assert!(controls(&rt, offer).is_empty());
    }
}

/// `CNV-259`: a list grows with its records.
#[test]
fn cnv259_a_list_grows_with_its_records() {
    let words = words();
    let fields = vec![
        RecordField::new("name", "Name", FieldKind::Text),
        RecordField::new("state", "State", choices()),
    ];
    let mut list = Records::new("Tasks", fields).unwrap();
    fill(&mut list, &[("One", "todo")]);
    let mut rt = open(on(list, Layout::Table, [40.0, 40.0, 600.0, 200.0]));
    enter(&mut rt, "l");
    for _ in 0..12 {
        act(&mut rt, &words.add);
        type_text(&mut rt, "More");
        press(&mut rt, Key::Enter);
    }
    assert!(records(&rt).records().len() >= 10);
    // Ten lines and the head do not fit into 200 points if each line is at least 20 points high.
    let height = canvas(&rt).get(&id("l")).unwrap().area[3];
    assert!(height > 200.0, "{height}");
}

/// `CNV-254`: while a card is dragged, its place in the column shows, so the card that follows makes room.
#[test]
fn cnv254_the_place_of_a_dragged_card_shows() {
    let (list, _) = three();
    let mut rt = inside(list, Layout::Columns);
    let [x, y, w, _] = spot(&rt, "Gamma");
    let from = middle(spot(&rt, "Alpha"));
    hold(&mut rt, from, (x + w / 2.0, y - 2.0));
    assert!(spot(&rt, "Gamma")[1] > y + 10.0, "a gap above the card");
    rt.pointer_up(x + w / 2.0, y - 2.0);
    settle(&mut rt);
    assert!(spot(&rt, "Alpha")[1] < spot(&rt, "Gamma")[1]);
}

/// `CNV-255`: the first day of a bar moves alone, and not beyond the last one.
#[test]
fn cnv255_a_dragged_beginning_moves_one_day() {
    let (list, ids) = three();
    let mut rt = inside(list, Layout::Timeline);
    let (day, _) = days(&rt);
    let both = |rt: &Runtime<App>| records(rt).days_of(records(rt).record(&ids[0]).unwrap());
    let [x, y, _, h] = bar(&rt, "Alpha");
    let begin = (x + 2.0, y + h / 2.0);
    drag(&mut rt, begin, (begin.0 + day * 2.0, begin.1));
    assert_eq!(both(&rt), Some([START + 2, START + 4]));
    let [x, y, _, h] = bar(&rt, "Alpha");
    let begin = (x + 2.0, y + h / 2.0);
    drag(&mut rt, begin, (begin.0 + day * 7.0, begin.1));
    assert_eq!(both(&rt), Some([START + 4, START + 4]));
}

/// `CNV-245`, `CNV-257`: a line goes into another section, whose value it takes.
#[test]
fn cnv257_a_line_goes_into_another_section() {
    let (mut list, ids) = three();
    list.sections = Some(id("state"));
    let mut rt = inside(list, Layout::Table);
    let before = canvas(&rt).clone();
    let (from, to) = (spot(&rt, "Alpha"), spot(&rt, "Gamma"));
    let x = from[0] + 4.0;
    let end = (x, to[1] + to[3] - 2.0);
    drag(&mut rt, (x, from[1] + from[3] / 2.0), end);
    assert_eq!(value(&rt, &ids[0], "state"), Some(choice("done")));
    assert_eq!(records(&rt).records().len(), 3);
    edit(&mut rt, |s| assert!(s.undo()));
    assert_eq!(*canvas(&rt), before);
}

/// `CNV-259`: a list that the user made smaller than its records need does not grow with a new one.
#[test]
fn cnv259_a_list_that_was_made_smaller_stays_so() {
    let mut list = list();
    let all: Vec<String> = (10..50).map(|n| format!("Rec{n}")).collect();
    let all: Vec<(&str, &str)> = all.iter().map(|name| (name.as_str(), "todo")).collect();
    fill(&mut list, &all);
    let mut rt = open(on(list, Layout::Table, [40.0, 40.0, 800.0, 800.0]));
    edit(&mut rt, |s| s.choose([id("l")]));
    let [x, y, w, h] = canvas(&rt).get(&id("l")).unwrap().area;
    let from = place(&rt, [x + w / 2.0, y + h]);
    let to = place(&rt, [x + w / 2.0, y + 300.0]);
    drag(&mut rt, from, to);
    let height = |rt: &Runtime<App>| canvas(rt).get(&id("l")).unwrap().area[3];
    // 40 lines need more than 300 points, if each is at least 8 points high.
    let small = height(&rt);
    assert!(close(small, 300.0, 12.0), "{small}");
    enter(&mut rt, "l");
    act(&mut rt, &words().add);
    type_text(&mut rt, "More");
    press(&mut rt, Key::Enter);
    assert!(records(&rt).records().len() > 40);
    assert!(close(height(&rt), small, 0.5), "{}", height(&rt));
}
