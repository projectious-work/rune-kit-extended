//! `pivot-tables@v3`, the field list: `PVT-030` to `PVT-039`, journey J4.

use rune_kit_extended::model::grid::{
    Filter, Measure, PivotAggregate, PivotField, PivotLayout, PivotLimits, PivotOrder,
};
use rune_kit_extended::rune::{ElementInfo, Key};
use rune_kit_extended::view::grid::{PivotEvent, PivotState};

use crate::fixture::{filter, has_state, id, middle, says, text};
use crate::picture::Picture;
use crate::pivot_window::{
    PivotApp, PivotWindow, by, layouts, measure, open_pivot, sale_columns, sales,
};
use crate::support::settle;

const SUM: [PivotAggregate; 1] = [PivotAggregate::Sum];

fn open_fields(layout: PivotLayout) -> PivotWindow {
    let mut app = PivotApp::new(layout, sales());
    app.fields = true;
    open_pivot(app)
}

fn names(fields: &[PivotField]) -> Vec<&str> {
    fields.iter().map(|one| one.column.as_str()).collect()
}

/// The one layout that a step reported; the state has it too.
fn one_layout(window: &mut PivotWindow) -> PivotLayout {
    let mut all = layouts(&window.events());
    assert_eq!(all.len(), 1);
    let layout = all.remove(0);
    assert!(layout == *window.app().pivot.layout());
    layout
}

fn inside(outer: &ElementInfo, inner: &ElementInfo) -> bool {
    let (x, y) = middle(inner.rect);
    let [left, top, width, height] = outer.rect;
    (left..=left + width).contains(&x) && (top..=top + height).contains(&y)
}

/// `PVT-030`: five lists: rows, columns, measures, the other columns and the filters.
#[test]
fn pvt030_every_column_stands_in_its_list() {
    let mut layout = by(&["region"], &["year"], &SUM);
    layout.filters = vec![filter("product", Filter::Is(vec![text("Pen")]))];
    let window = open_fields(layout);
    for (list, element) in [
        ("rows", "p/fields/field/region/more"),
        ("columns", "p/fields/field/year/more"),
        ("values", "p/fields/value/0/more"),
        ("unused", "p/fields/field/product/add"),
    ] {
        let list = window.at(&format!("p/fields/{list}"));
        assert!(inside(&list, &window.at(element)), "{element}");
    }
    let filters = window.at("p/fields/filters");
    let all = window.elements();
    let product = all.iter().filter(|one| inside(&filters, one));
    assert!(
        product
            .filter_map(|one| one.text.as_deref())
            .any(|one| one.contains("Product"))
    );
}

/// `PVT-031`, `PVT-033`, `PVT-035`, J4.1: a field goes to the columns and is moved within a list, a
/// measure is added, gets another function, orders a field and is removed: one event each.
#[test]
fn pvt031_menus_arrange_the_fields() {
    let mut window = open_fields(by(&["region", "product"], &[], &SUM));
    window.choose("p/fields/field/product/more", "across");
    let layout = one_layout(&mut window);
    assert_eq!(
        (names(&layout.rows), names(&layout.columns)),
        (vec!["region"], vec!["product"])
    );
    window.choose("p/fields/field/product/more", "across");
    window.events();
    window.choose("p/fields/field/product/more", "earlier");
    assert_eq!(names(&one_layout(&mut window).rows), ["product", "region"]);
    window.choose("p/fields/field/product/more", "later");
    assert_eq!(names(&one_layout(&mut window).rows), ["region", "product"]);
    window.choose("p/fields/field/year/add", "columns");
    assert_eq!(names(&one_layout(&mut window).columns), ["year"]);
    window.choose("p/fields/field/year/more", "remove");
    assert!(one_layout(&mut window).columns.is_empty());
    window.choose("p/fields/field/year/add", "values");
    let layout = one_layout(&mut window);
    assert_eq!(layout.measures.len(), 2);
    assert_eq!(layout.measures[1].column, id("year"));
    window.choose("p/fields/value/1/aggregate", "mean");
    let layout = one_layout(&mut window);
    assert!(layout.measures[1] == measure("year", PivotAggregate::Mean));
    window.choose("p/fields/field/region/order", "1/descending");
    let order = PivotOrder {
        measure: Some(1),
        descending: true,
    };
    assert!(one_layout(&mut window).rows[0].order == order);
    window.choose("p/fields/value/1/more", "remove");
    let layout = one_layout(&mut window);
    assert!(layout.measures == [measure("amount", PivotAggregate::Sum)]);
    let by_value = PivotOrder {
        measure: None,
        descending: layout.rows[0].order.descending,
    };
    assert!(
        layout.rows[0].order == by_value,
        "no order by a measure that is gone"
    );
}

/// `PVT-031`: a menu names each action in words; an action that is not possible now stays visible
/// and is disabled.
#[test]
fn pvt031_impossible_actions_stay_visible() {
    let mut window = open_fields(by(&["region", "product"], &[], &SUM));
    let words = window.texts();
    let button = window.at("p/fields/field/region/more");
    window.press(&button);
    for (choice, disabled) in [
        ("earlier", true),
        ("later", false),
        ("across", false),
        ("remove", false),
    ] {
        let found = window.choice(choice);
        assert_eq!(found.disabled, disabled, "{choice}");
        assert!(
            found
                .accessible_name
                .as_deref()
                .is_some_and(|name| !name.is_empty())
        );
    }
    let name = window.choice("earlier").accessible_name.unwrap();
    assert!(says(&words.pivot_earlier, &name), "{name}");
    window.events();
    let earlier = window.choice("earlier");
    window.press(&earlier);
    assert!(layouts(&window.events()).is_empty());
}

/// `PVT-032`: a filter is removed in the list.
#[test]
fn pvt032_a_filter_is_removed() {
    let mut layout = by(&["region"], &[], &SUM);
    layout.filters = vec![filter("product", Filter::Is(vec![text("Pen")]))];
    let mut window = open_fields(layout);
    let words = window.messages().pivot_remove_filter;
    let list = window.at("p/fields/filters");
    let all = window.elements();
    let button = all.iter().find(|one| {
        one.role == "button"
            && inside(&list, one)
            && one
                .accessible_name
                .as_deref()
                .is_some_and(|name| says(&words, name))
    });
    window.press(button.expect("a button that removes it"));
    assert!(one_layout(&mut window).filters.is_empty());
}

/// `PVT-033`, `PVT-011`, J4.2: a change above a limit changes nothing, emits nothing and says why.
#[test]
fn pvt033_a_refused_change_says_why() {
    let limits = PivotLimits {
        fields: 1,
        ..PivotLimits::default()
    };
    let mut app = PivotApp::new(by(&["region"], &[], &SUM), sales());
    app.pivot = PivotState::new("p", sale_columns()).limits(limits);
    app.pivot
        .set_layout(by(&["region"], &[], &SUM), &app.rows)
        .unwrap();
    app.fields = true;
    let mut window = open_pivot(app);
    let words = window.messages().pivot_limit;
    let told = |window: &PivotWindow| {
        window.elements().iter().any(|one| {
            let said = [&one.text, &one.label];
            said.iter()
                .any(|one| one.as_deref().is_some_and(|said| says(&words, said)))
        })
    };
    assert!(!told(&window));
    window.choose("p/fields/field/product/add", "rows");
    assert!(layouts(&window.events()).is_empty());
    assert_eq!(names(&window.app().pivot.layout().rows), ["region"]);
    assert!(told(&window), "it says why");
}

/// `PVT-035`: a measure shows its function in words; its menu offers all of them, marks the present
/// one and disables one that another measure of the same column shows already.
#[test]
fn pvt035_the_menu_of_functions_marks_the_present_one() {
    let mut window = open_fields(by(
        &["region"],
        &[],
        &[PivotAggregate::Sum, PivotAggregate::Max],
    ));
    let sum = window.messages().grid_sum.to_lowercase();
    let button = window.at("p/fields/value/0/aggregate");
    let all = window.elements();
    let said = all
        .iter()
        .filter(|one| inside(&button, one))
        .filter_map(|one| one.text.as_deref());
    let named = button
        .accessible_name
        .as_deref()
        .unwrap_or("")
        .to_lowercase();
    assert!(said.map(str::to_lowercase).any(|one| one.contains(&sum)) || named.contains(&sum));
    window.press(&button);
    for (choice, disabled) in [
        ("sum", false),
        ("count", false),
        ("mean", false),
        ("min", false),
        ("max", true),
        ("distinct", false),
    ] {
        assert_eq!(window.choice(choice).disabled, disabled, "{choice}");
    }
    let all = crate::support::nodes(&mut window.rt);
    let marked: Vec<_> = all
        .iter()
        .filter(|one| {
            one["role"]
                .as_str()
                .is_some_and(|role| role.starts_with("menu-item"))
        })
        .filter(|one| has_state(one, "checked"))
        .collect();
    assert_eq!(marked.len(), 1, "{marked:#?}");
    let name = marked[0]["name"].as_str().unwrap().to_lowercase();
    assert!(name.contains(&sum), "{name}");
}

/// `PVT-036`, J4.4: the menu works by keyboard; after a choice the focus is on the menu button of
/// the same field in its new place, and after Escape on the button that opened the menu.
#[test]
fn pvt036_the_focus_follows_the_field() {
    let mut window = open_fields(by(&["region", "product"], &[], &SUM));
    window.reach("p/fields/field/product/more");
    window.key(Key::Enter);
    window.key(Key::Escape);
    assert!(
        window.at("p/fields/field/product/more").focused,
        "after Escape"
    );
    assert!(layouts(&window.events()).is_empty());
    window.key(Key::Enter);
    for _ in 0..8 {
        if window.choice("remove").focused {
            break;
        }
        window.key(Key::Down);
    }
    assert!(window.choice("remove").focused);
    window.key(Key::Enter);
    assert_eq!(names(&one_layout(&mut window).rows), ["region"]);
    let button = window.at("p/fields/field/product/add");
    assert!(button.focused, "{:?}", window.path());
}

/// `PVT-036`: the order of a field is chosen from a menu that names each order and marks the
/// present one.
#[test]
fn pvt036_the_menu_of_orders_marks_the_present_one() {
    let mut window = open_fields(by(&["region"], &[], &SUM));
    let button = window.at("p/fields/field/region/order");
    window.press(&button);
    for choice in ["ascending", "descending", "0/ascending", "0/descending"] {
        let name = window.choice(choice).accessible_name.unwrap_or_default();
        assert!(!name.is_empty(), "{choice}");
    }
    let all = crate::support::nodes(&mut window.rt);
    let marked = all
        .iter()
        .filter(|one| {
            one["role"]
                .as_str()
                .is_some_and(|role| role.starts_with("menu-item"))
        })
        .filter(|one| has_state(one, "checked"));
    assert_eq!(marked.count(), 1);
    let down = window.choice("0/descending");
    window.press(&down);
    let order = PivotOrder {
        measure: Some(0),
        descending: true,
    };
    assert!(one_layout(&mut window).rows[0].order == order);
}

fn shown_events(window: &mut PivotWindow) -> Vec<bool> {
    let events = window.events();
    let all = events.iter().filter_map(|one| match one {
        PivotEvent::FieldsShown(shown) => Some(*shown),
        _ => None,
    });
    all.collect()
}

/// `PVT-037`, J4.5: one button folds the lists away and shows them again; it keeps the focus.
#[test]
fn pvt037_one_button_folds_the_lists() {
    let mut app = PivotApp::new(by(&["region"], &[], &SUM), sales());
    app.fields = true;
    app.foldable = true;
    let mut window = open_pivot(app);
    let there = |window: &PivotWindow| {
        window
            .elements()
            .iter()
            .any(|one| one.path.contains("p/fields/rows"))
    };
    assert!(there(&window));
    window.reach("p/fields/fold");
    for (shown, key) in [(false, Key::Enter), (true, Key::Enter)] {
        window.key(key);
        assert_eq!(shown_events(&mut window), [shown]);
        assert_eq!(window.app().pivot.fields_shown(), shown);
        assert_eq!(there(&window), shown);
        let button = window.at("p/fields/fold");
        assert!(button.focused);
        assert_eq!(button.expanded, Some(shown));
    }
    let button = window.at("p/fields/fold");
    window.press(&button);
    assert_eq!(shown_events(&mut window), [false], "by pointer");
}

/// Pulls the handle of a field to a place and holds it there.
fn hold(window: &mut PivotWindow, handle: &str, to: (f32, f32)) {
    let (x, y) = middle(window.at(handle).rect);
    window.rt.pointer_move(x, y);
    window.rt.pointer_down(x, y);
    window.rt.frame(1.0 / 60.0);
    for step in 1..=12_u8 {
        let part = f32::from(step) / 12.0;
        window
            .rt
            .pointer_move(x + (to.0 - x) * part, y + (to.1 - y) * part);
        window.rt.frame(1.0 / 60.0);
    }
    for _ in 0..30 {
        window.rt.frame(1.0 / 60.0);
    }
}

fn let_go(window: &mut PivotWindow, (x, y): (f32, f32)) {
    window.rt.pointer_up(x, y);
    settle(&mut window.rt);
}

/// A place in the line of a field: 0.25 is in its upper half, 0.75 in its lower half.
fn line(window: &PivotWindow, field: &str, part: f32) -> (f32, f32) {
    let [left, top, width, height] = window.at(&format!("p/fields/field/{field}/handle")).rect;
    (left + width / 2.0 + 20.0, top + height * part)
}

/// `PVT-031`, `PVT-039`, J4.1 and J4.3: a field that is dropped on the upper half of a line goes
/// above it, on the lower half below it, with one event.
#[test]
fn pvt039_a_drop_goes_into_the_shown_gap() {
    for (part, expected) in [(0.25, ["year", "region"]), (0.75, ["region", "year"])] {
        let mut window = open_fields(by(&["region"], &["year"], &SUM));
        let to = line(&window, "region", part);
        hold(&mut window, "p/fields/field/year/handle", to);
        assert!(
            layouts(&window.events()).is_empty(),
            "nothing before the drop"
        );
        let_go(&mut window, to);
        let layout = one_layout(&mut window);
        assert_eq!(names(&layout.rows), expected);
        assert!(layout.columns.is_empty());
    }
}

/// `PVT-039`, J4.3: while a field is dragged, a card with its name floats with the pointer, its
/// line is faded, a bar shows the gap and no line moves.
#[test]
fn pvt039_a_card_floats_with_the_pointer() {
    let mut window = open_fields(by(&["region", "product"], &["year"], &SUM));
    let before: Vec<_> = ["region", "product", "year"]
        .map(|one| window.at(&format!("p/fields/field/{one}/handle")).rect)
        .to_vec();
    let quiet = crate::picture::Picture::of(&mut window.rt, crate::pivot_window::ROOM);
    let to = line(&window, "region", 0.25);
    hold(&mut window, "p/fields/field/year/handle", to);
    let card = |window: &PivotWindow, (x, y): (f32, f32)| {
        window.elements().iter().any(|one| {
            let (left, top) = middle(one.rect);
            one.text.as_deref() == Some("Year")
                && (left - x).abs() < 200.0
                && (top - y).abs() < 60.0
        })
    };
    assert!(card(&window, to), "the card is at the pointer");
    let after: Vec<_> = ["region", "product", "year"]
        .map(|one| window.at(&format!("p/fields/field/{one}/handle")).rect)
        .to_vec();
    assert_eq!(before, after, "no line moves before the drop");
    let source = window.at("p/fields/field/year/handle");
    assert!(source.opacity < 1.0, "its line is faded");
    let upper = crate::picture::Picture::of(&mut window.rt, crate::pivot_window::ROOM);
    for list in ["rows", "values", "unused"] {
        let rect = window.at(&format!("p/fields/{list}")).rect;
        assert!(
            upper.differs(&quiet, rect) > 0.0,
            "the list {list} stands out"
        );
    }
    let lower = line(&window, "region", 0.75);
    window.rt.pointer_move(lower.0, lower.1);
    for _ in 0..30 {
        window.rt.frame(1.0 / 60.0);
    }
    assert!(card(&window, lower));
    let moved = crate::picture::Picture::of(&mut window.rt, crate::pivot_window::ROOM);
    // Left of the pointer, where the card does not stand: the bar is at another place.
    let [left, top, _, height] = window.at("p/fields/rows").rect;
    assert!(moved.differs(&upper, [left, top, lower.0 - left - 24.0, height]) > 0.0);
    let_go(&mut window, lower);
}

/// `PVT-039`, J4.3: Escape and a release outside the lists change nothing and leave no mark.
#[test]
fn pvt039_a_drag_that_ends_elsewhere_changes_nothing() {
    for escape in [true, false] {
        let mut window = open_fields(by(&["region"], &["year"], &SUM));
        let outside = (200.0, 1_150.0);
        window.rt.pointer_move(outside.0, outside.1);
        settle(&mut window.rt);
        let quiet = crate::picture::Picture::of(&mut window.rt, crate::pivot_window::ROOM);
        let to = if escape {
            line(&window, "region", 0.25)
        } else {
            outside
        };
        hold(&mut window, "p/fields/field/year/handle", to);
        if escape {
            window.key(Key::Escape);
        }
        let_go(&mut window, to);
        window.rt.pointer_move(outside.0, outside.1);
        settle(&mut window.rt);
        assert!(layouts(&window.events()).is_empty());
        assert_eq!(names(&window.app().pivot.layout().columns), ["year"]);
        assert!(window.at("p/fields/field/year/handle").opacity > 0.99);
        let after = crate::picture::Picture::of(&mut window.rt, crate::pivot_window::ROOM);
        let rows = window.at("p/fields/rows").rect;
        assert!(after.differs(&quiet, rows) < 0.01, "no mark is left");
    }
}

/// `PVT-039`, `PVT-031`: an empty list says that a field can be dropped there, and takes it.
#[test]
fn pvt039_an_empty_list_takes_a_field() {
    let mut window = open_fields(by(&["region"], &[], &SUM));
    let words = window.texts().pivot_drop;
    let list = window.at("p/fields/columns");
    let all = window.elements();
    let said = all.iter().filter(|one| inside(&list, one));
    assert!(
        said.filter_map(|one| one.text.as_deref())
            .any(|one| says(&words, one))
    );
    let to = middle(list.rect);
    hold(&mut window, "p/fields/field/region/handle", to);
    let_go(&mut window, to);
    let layout = one_layout(&mut window);
    assert!(layout.rows.is_empty());
    assert_eq!(names(&layout.columns), ["region"]);
}

/// `PVT-031`: dragging gives the same result as the menu, for a measure too.
#[test]
fn pvt031_a_column_is_dropped_on_the_measures() {
    let mut window = open_fields(by(&["region"], &[], &SUM));
    let [left, top, width, height] = window.at("p/fields/value/0/handle").rect;
    let to = (left + width / 2.0 + 20.0, top + height * 0.75);
    hold(&mut window, "p/fields/field/year/handle", to);
    let_go(&mut window, to);
    let dropped = one_layout(&mut window).measures;
    let mut window = open_fields(by(&["region"], &[], &SUM));
    window.choose("p/fields/field/year/add", "values");
    let chosen: Vec<Measure> = one_layout(&mut window).measures;
    assert!(dropped == chosen, "{dropped:?} {chosen:?}");
}

/// `PVT-031`, J4.1: a measure is dragged within its list and back to the other columns, with the
/// same result as by the menu.
#[test]
fn pvt031_a_measure_is_dragged() {
    let two = [PivotAggregate::Sum, PivotAggregate::Max];
    let open = || open_fields(by(&["region"], &[], &two));
    let window = open();
    let [left, top, width, height] = window.at("p/fields/value/0/handle").rect;
    let first = (left + width / 2.0 + 20.0, top + height * 0.25);
    let others = middle(window.at("p/fields/unused").rect);
    for (to, choice, left) in [(first, "earlier", 2), (others, "remove", 1)] {
        let mut window = open();
        hold(&mut window, "p/fields/value/1/handle", to);
        assert!(layouts(&window.events()).is_empty());
        let_go(&mut window, to);
        let dropped = one_layout(&mut window).measures;
        let mut window = open();
        window.choose("p/fields/value/1/more", choice);
        let chosen = one_layout(&mut window).measures;
        assert!(dropped == chosen, "{dropped:?} {chosen:?}");
        assert_eq!(dropped.len(), left, "{choice}");
    }
}

/// `PVT-039`: of the lists that can take a field, the one below the pointer stands out most.
#[test]
fn pvt039_the_list_below_the_pointer_stands_out_most() {
    let mut window = open_fields(by(&["region"], &["year"], &SUM));
    let picture = |window: &mut PivotWindow| Picture::of(&mut window.rt, crate::pivot_window::ROOM);
    // The upper edge of the rows: neither the bar of a gap nor the card stands there.
    let [left, top, width, _] = window.at("p/fields/rows").rect;
    let edge = [left - 1.0, top - 1.0, width / 2.0, 5.0];
    let quiet = picture(&mut window);
    let elsewhere = middle(window.at("p/fields/unused").rect);
    hold(&mut window, "p/fields/field/year/handle", elsewhere);
    let other = picture(&mut window).change(&quiet, edge);
    let to = line(&window, "region", 0.75);
    window.rt.pointer_move(to.0, to.1);
    for _ in 0..30 {
        window.rt.frame(1.0 / 60.0);
    }
    let below = picture(&mut window).change(&quiet, edge);
    assert!(below > other && other > 0, "{below} {other}");
}
