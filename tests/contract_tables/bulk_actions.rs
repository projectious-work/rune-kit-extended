//! `bulk-actions@v1`: boxes to tick rows, and actions with a preview.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::grid::{BulkPlan, CellValue, Filter, ViewConfig};
use rune_kit_extended::rune::{ElementInfo, Key, Mods};
use rune_kit_extended::view::grid::DataGridState;

use crate::fixture::{
    App, Rows, Window, change, chosen, dec, filter, id, ids, int, open, order_columns, orders,
    text, ticked,
};

/// Orders where *c* and *e* have no amount.
fn source() -> Rows {
    let mut rows = orders();
    rows.all[4].1[2] = CellValue::Missing;
    rows
}

/// *zero* sets each amount to 0 and leaves out rows without one; *delete* removes the rows.
fn plan(rows: &Rows, action: &Id, chosen: &[Id]) -> BulkPlan {
    let mut plan = BulkPlan::new(action.clone(), chosen.to_vec());
    for row in chosen {
        if action.as_str() == "delete" {
            plan.removed.push(row.clone());
            continue;
        }
        match rows.at(row.as_str(), "amount") {
            CellValue::Missing => plan.leave_out(row.clone(), "It has no amount"),
            before => plan
                .changes
                .push(change(row.as_str(), "amount", before, dec("0"))),
        }
    }
    plan
}

/// `BKA-001`, J2.1: a plan counts rows, not cells, and each once.
#[test]
fn bka001_a_plan_counts_rows() {
    let rows = source();
    let all = ids(&["a", "b", "c", "d", "e", "f"]);
    let mut plan = plan(&rows, &id("zero"), &all);
    assert_eq!(
        (plan.rows.len(), plan.changes.len(), plan.touched()),
        (6, 4, 4)
    );
    assert_eq!(plan.reasons(), [("It has no amount", 2)]);
    plan.changes.push(change("a", "count", int(3), int(0)));
    assert_eq!(plan.touched(), 4, "a second cell of a row");
    plan.removed.push(id("b"));
    assert_eq!(plan.touched(), 4, "b is named twice");
    plan.leave_out(id("f"), "Locked");
    let mut reasons = plan.reasons();
    reasons.sort_unstable();
    assert_eq!(reasons, [("It has no amount", 2), ("Locked", 1)]);
    assert!(!plan.is_empty() && BulkPlan::new(id("zero"), all).is_empty());
}

/// `BKA-002`: a plan is current only while its rows exist and its cells hold their values.
#[test]
fn bka002_a_plan_gets_old() {
    let rows = source();
    let zero = plan(&rows, &id("zero"), &ids(&["a", "b"]));
    assert!(zero.is_current(&rows));
    let mut other = rows.clone();
    other.all[3].1[2] = int(1);
    other.all[0].1[3] = int(1);
    assert!(zero.is_current(&other), "other rows and cells");
    other.all[1].1[2] = dec("4.61");
    assert!(!zero.is_current(&other));
    let mut other = rows.clone();
    other.all.remove(1);
    assert!(!zero.is_current(&other));
    let delete = plan(&rows, &id("delete"), &ids(&["b"]));
    assert!(delete.is_current(&rows) && !delete.is_current(&other));
}

fn open_boxes() -> Window<Rows> {
    let mut app = App::new(
        DataGridState::new("grid", order_columns()).with_boxes(),
        source(),
    );
    app.parts.bulk = true;
    app.plan = plan;
    open(app)
}

fn tick(window: &mut Window<Rows>, row: &str) {
    window.click(&format!("grid/tick/{row}"));
}

/// `BKA-010`, J1.1: a press on a box adds or removes its row, Shift those between, Space the row of
/// the cursor; the cursor moves without a change.
#[test]
fn bka010_boxes_tick_rows() {
    let mut window = open_boxes();
    tick(&mut window, "a");
    tick(&mut window, "f");
    assert_eq!(window.selection(), ["a", "f"]);
    tick(&mut window, "f");
    assert_eq!(window.selection(), ["a"]);
    assert_eq!(chosen(&window.events()).len(), 3);
    tick(&mut window, "b");
    window.holding(Mods::SHIFT, |window| tick(window, "d"));
    assert_eq!(window.selection(), ["a", "b", "c", "d"]);
    window.press_cell("f", "Note");
    window.key(Key::Up);
    window.key(Key::Left);
    assert_eq!(window.cursor(), Some(("e".into(), "city".into())));
    assert_eq!(window.selection(), ["a", "b", "c", "d"], "they stay ticked");
    window.space();
    assert_eq!(window.selection(), ["a", "b", "c", "d", "e"]);
    window.key(Key::Up);
    window.space();
    assert_eq!(window.selection(), ["a", "b", "c", "e"]);
}

/// What the box above says of itself.
fn above(window: &mut Window<Rows>) -> &'static str {
    let name = window.texts().tick_all;
    let all = crate::support::nodes(&mut window.rt);
    let found = all.iter().find(|one| {
        one["name"]
            .as_str()
            .is_some_and(|said| crate::fixture::says(&name, said))
            && ticked(one).is_some()
    });
    found.and_then(ticked).expect("a box above")
}

/// `BKA-011`, J1.2: the box above ticks every shown row or none, and shows when only some are.
#[test]
fn bka011_the_box_above_ticks_all_or_none() {
    let mut window = open_boxes();
    let none = above(&mut window);
    window.click("grid/tick-all");
    assert_eq!(window.selection(), ["a", "b", "c", "d", "e", "f"]);
    let all = above(&mut window);
    window.click("grid/tick-all");
    assert!(window.selection().is_empty());
    assert_eq!(above(&mut window), none);
    tick(&mut window, "b");
    let some = above(&mut window);
    assert!(
        some != none && some != all && none != all,
        "{none} {some} {all}"
    );
    tick(&mut window, "b");
    window.arrange(ViewConfig {
        filters: vec![filter("city", Filter::Is(vec![text("Aachen")]))],
        ..ViewConfig::default()
    });
    window.click("grid/tick-all");
    assert_eq!(window.selection(), ["b", "e"], "only shown rows");
}

/// `BKA-012`, J1.2: a row that is gone is not selected.
#[test]
fn bka012_a_row_that_is_gone_is_not_selected() {
    let mut window = open_boxes();
    tick(&mut window, "b");
    tick(&mut window, "c");
    window.host(|app| {
        app.rows.all.remove(1);
        app.refresh();
    });
    assert_eq!(window.selection(), ["c"]);
}

fn preview(window: &mut Window<Rows>, action: &str) {
    window.click(&format!("grid/bulk/action/{action}"));
    assert!(
        window.is_there("grid/bulk/preview"),
        "a preview of {action}"
    );
}

fn previewed(window: &Window<Rows>) -> String {
    window.words_in(crate::support::rect(&window.rt, "grid/bulk/preview"))
}

/// `BKA-020`, J2.1 and J2.2: an action first shows what it does; the second press gives the plan to
/// the host.
#[test]
fn bka020_an_action_shows_what_it_does() {
    let mut window = open_boxes();
    let texts = window.texts();
    window.click("grid/tick-all");
    let chosen = window
        .told(&texts.bulk_selected)
        .expect("how many are selected");
    assert!(chosen.contains('6'), "{chosen}");
    preview(&mut window, "zero");
    let changed = window.told(&texts.bulk_changed).expect("how many change");
    assert!(changed.contains('4'), "{changed}");
    let left = window.told(&texts.bulk_left_out).expect("how many stay");
    assert!(left.contains('2'), "{left}");
    let words = previewed(&window);
    assert!(words.contains("It has no amount"), "{words}");
    for old in ["10.00", "4.60", "5.00", "7.50"] {
        assert!(words.contains(old), "{old}: {words}");
    }
    assert!(window.app().confirmed.is_empty());
    window.click("grid/bulk/confirm");
    let plans = std::mem::take(&mut window.app().confirmed);
    assert_eq!(plans.len(), 1);
    assert_eq!((plans[0].rows.len(), plans[0].touched()), (6, 4));
    assert_eq!(plans[0].changes[0].after, dec("0"));
    assert_eq!(
        window.app().rows.at("a", "amount"),
        dec("10.00"),
        "the host acts"
    );
}

/// `BKA-020`: an action that does harm looks different from the same one that does none.
#[test]
fn bka020_an_action_that_does_harm_looks_so() {
    let [(plain, _), (harm, rect)] = [false, true].map(|harm| {
        let mut window = open_boxes();
        window.host(|app| app.harm = harm);
        tick(&mut window, "a");
        let rect = crate::support::rect(&window.rt, "grid/bulk/action/zero");
        (window.picture(), rect)
    });
    assert!(harm.differs(&plain, rect) > 0.0);
}

/// `BKA-020`: the preview shows the new values beside the old ones.
#[test]
fn bka020_the_preview_shows_the_new_value() {
    let mut window = open_boxes();
    window.app().plan = |rows, action, chosen| {
        let mut plan = BulkPlan::new(action.clone(), chosen.to_vec());
        for row in chosen {
            let before = rows.at(row.as_str(), "amount");
            let change = change(row.as_str(), "amount", before, dec("77.25"));
            plan.changes.push(change);
        }
        plan
    };
    tick(&mut window, "a");
    preview(&mut window, "zero");
    let words = previewed(&window);
    assert!(
        words.contains("10.00") && words.contains("77.25"),
        "{words}"
    );
}

/// `BKA-020`: rows that go are counted.
#[test]
fn bka020_rows_that_go_are_counted() {
    let mut window = open_boxes();
    let texts = window.texts();
    tick(&mut window, "a");
    tick(&mut window, "b");
    preview(&mut window, "delete");
    let removed = window.told(&texts.bulk_removed).expect("how many go");
    assert!(removed.contains('2'), "{removed}");
}

/// Twenty rows with the amounts 1001 to 1020; the last seven are locked for seven reasons.
fn many() -> Rows {
    let mut rows = orders();
    rows.all = (1..=20)
        .map(|at| {
            (
                id(&format!("n{at}")),
                vec![text("Bonn"), text(""), int(1_000 + at), int(at)],
            )
        })
        .collect();
    rows
}

fn plan_many(rows: &Rows, action: &Id, chosen: &[Id]) -> BulkPlan {
    let mut plan = BulkPlan::new(action.clone(), chosen.to_vec());
    for row in chosen {
        let before = rows.at(row.as_str(), "amount");
        plan.changes
            .push(change(row.as_str(), "amount", before, int(0)));
    }
    for at in 1..=7 {
        plan.leave_out(id(&format!("n{at}")), format!("Reason R{at}R"));
    }
    plan
}

/// `BKA-020`: 12 changes and 5 reasons are named, the others counted.
#[test]
fn bka020_the_preview_names_the_first_changes() {
    let mut app = App::new(
        DataGridState::new("grid", order_columns()).with_boxes(),
        many(),
    );
    app.parts.bulk = true;
    app.plan = plan_many;
    let mut window = open(app);
    window.click("grid/tick-all");
    preview(&mut window, "zero");
    let inside = |window: &Window<Rows>| -> Vec<String> {
        let all = window.elements().into_iter();
        let all = all.filter(|one: &ElementInfo| one.path.contains("grid/bulk/preview"));
        all.filter_map(|one| one.text).collect()
    };
    let words = inside(&window).join(" | ");
    let named = (1_001..=1_020).filter(|at| words.contains(&at.to_string()));
    assert_eq!(named.count(), 12, "{words}");
    let reasons = (1..=7).filter(|at| words.contains(&format!("R{at}R")));
    assert_eq!(reasons.count(), 5, "{words}");
    let more = format!("{{before}}{}{{after}}", window.texts().bulk_more);
    let counted: Vec<_> = inside(&window)
        .into_iter()
        .filter(|one| crate::fixture::says(&more, one))
        .collect();
    assert!(counted.iter().any(|one| one.contains('8')), "{counted:?}");
}

/// `BKA-021`, J2.3: what is no longer true is not handed over; the user is told and looks again.
#[test]
fn bka021_an_outdated_preview_does_nothing() {
    let changes: [fn(&mut Window<Rows>); 2] = [
        |window| {
            window.host(|app| {
                app.rows.all[0].1[2] = dec("11.00");
                app.refresh();
            });
        },
        |window| window.host(|app| app.grid.select_rows(ids(&["a", "b", "d"]))),
    ];
    for (at, act) in changes.into_iter().enumerate() {
        let mut window = open_boxes();
        let outdated = window.texts().bulk_outdated;
        window.host(|app| app.grid.select_rows(ids(&["a", "b"])));
        preview(&mut window, "zero");
        act(&mut window);
        if window.is_there("grid/bulk/confirm") {
            window.click("grid/bulk/confirm");
        }
        assert!(window.app().confirmed.is_empty(), "{at}");
        assert!(window.told(&outdated).is_some(), "{at}");
        window.click("grid/bulk/again");
        assert!(window.app().confirmed.is_empty(), "{at}");
        window.click("grid/bulk/confirm");
        let plans = std::mem::take(&mut window.app().confirmed);
        assert_eq!(plans.len(), 1, "{at}");
        assert!(plans[0].is_current(&window.app().rows));
        assert_eq!(plans[0].rows.len(), if at == 0 { 2 } else { 3 });
    }
}

/// `BKA-022`, J2.2: Escape and *Cancel* close the preview, and the focus is in the grid again.
#[test]
fn bka022_a_preview_is_closed_without_a_change() {
    for escape in [true, false] {
        let mut window = open_boxes();
        window.press_cell("b", "City");
        window.space();
        window.events();
        preview(&mut window, "zero");
        assert!(window.app().grid.bulk_plan().is_some());
        if escape {
            window.key(Key::Escape);
        } else {
            window.click("grid/bulk/cancel");
        }
        assert!(!window.is_there("grid/bulk/preview"));
        assert!(window.app().grid.bulk_plan().is_none() && window.app().confirmed.is_empty());
        assert_eq!(window.selection(), ["b"]);
        assert!(!window.focus().contains("grid/bulk"), "{}", window.focus());
        window.key(Key::Down);
        assert_eq!(
            window.cursor().unwrap().0,
            "c",
            "the keys are those of the grid"
        );
    }
}

/// `bulk-actions@v1`: *none* ends the selection, and the actions work by keyboard.
#[test]
fn j2_actions_work_by_keyboard() {
    let mut window = open_boxes();
    window.click("grid/tick-all");
    window.key_on("grid/bulk/action/zero");
    window.key_on("grid/bulk/confirm");
    assert_eq!(window.app().confirmed.len(), 1);
    window.click("grid/bulk/none");
    assert!(window.selection().is_empty());
}
