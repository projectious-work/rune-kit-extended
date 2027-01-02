//! `capacity-analysis@v2`: work changes in the view of the utilization (J8).

use rune_kit_extended::model::base::Applied;
use rune_kit_extended::model::plan::{Period, Units, WorkChange};
use rune_kit_extended::rune::{ElementInfo, Key};
use rune_kit_extended::view::planning::{CapacityEvent, CapacityState, WorkProposal};

use crate::bench::{day, drag, hold, letter, mark, middle, name, press_at, press_on};
use crate::capacity_view::{Capacities, capacity, resource};
use crate::planning_desk::{
    PlanDesk, TOOLS, assert_dashed, boxes, cell, enter, forget, has_numbers, has_tool,
    is_previewed, new_work_days, notice, numbers, open, open_phone, picture, reason, seen_parts,
    to_days, tool, use_tool, within,
};
use crate::planning_model::{days, id, share, work};
use crate::planning_resources::{FRIDAY, MONDAY, THURSDAY, TUESDAY, WEDNESDAY};
use crate::support::{press, settle, swipe};

/// Ann spends half of Monday and Tuesday on `long`, Bo two hours of Tuesday on `short`; Cy is free.
fn state() -> CapacityState {
    capacity(
        vec![
            days("long", MONDAY, WEDNESDAY),
            days("short", TUESDAY, WEDNESDAY),
        ],
        &["ann", "bo", "cy"],
        vec![
            share("a", "long", "ann", 500),
            work("b", "short", "bo", 120),
        ],
        &[("crew", &["ann", "bo"])],
    )
}

/// The view with columns of days.
fn by_days(desk: PlanDesk<CapacityState>) -> Capacities {
    let mut rt = open(desk);
    enter(&mut rt);
    letter(&mut rt, "d");
    assert_eq!(rt.state.state.period(), Period::Day);
    forget(&mut rt);
    rt
}

fn editing() -> Capacities {
    by_days(PlanDesk::editing(state()))
}

fn stand(rt: &mut Capacities, who: &str, date: &str, task: &str) {
    let found = cell(rt, who, date);
    press_on(rt, &found);
    enter(rt);
    assert_eq!(
        rt.state.state.current(),
        Some(&id(task)),
        "`CPA-050`: a press makes its task current"
    );
    forget(rt);
}

fn only(rt: &Capacities) -> WorkProposal {
    assert_eq!(rt.state.work.len(), 1, "{:?}", rt.state.work);
    rt.state.work[0].clone()
}

fn place(rt: &Capacities, who: &str, date: &str) -> (f32, f32) {
    middle(cell(rt, who, date).visible)
}

/// The numbers that a cell tells in words, its utilization in percent among them.
fn told_numbers(rt: &Capacities, who: &str, date: &str) -> Vec<String> {
    let place = cell(rt, who, date);
    let texts = within(rt, &place).into_iter().filter_map(|e| e.text);
    numbers(
        &texts
            .chain([name(&place).to_owned()])
            .collect::<Vec<_>>()
            .join(" "),
    )
}

fn says(rt: &Capacities, who: &str, date: &str, percent: &str) {
    let all = told_numbers(rt, who, date);
    assert!(all.iter().any(|n| n == percent), "{percent} % in {all:?}");
}

/// `CPA-050`, `CPA-053`, `CPA-058`, J8.1: the work goes to other days; until then all bars count it
/// and dashed boxes show it.
#[test]
fn cpa050_work_goes_to_other_days() {
    let mut rt = editing();
    stand(&mut rt, "%ann", MONDAY, "long");
    let (from, to) = (place(&rt, "%ann", MONDAY), place(&rt, "%ann", WEDNESDAY));
    says(&rt, "%ann", MONDAY, "50");
    hold(&mut rt, from, to);
    assert!(is_previewed(&rt) && rt.state.work.is_empty());
    assert!(!told_numbers(&rt, "%ann", MONDAY).contains(&"50".to_owned()));
    for date in [WEDNESDAY, THURSDAY] {
        says(&rt, "%ann", date, "50");
        // Ann has 4 of the 16 hours of both.
        says(&rt, "%crew", date, "25");
    }
    let all = boxes(&rt);
    let seen = picture(&mut rt);
    assert!(
        all.iter().any(|b| seen.is_dashed_box(*b)),
        "no dashed box in {all:?}"
    );
    rt.pointer_up(to.0, to.1);
    settle(&mut rt);
    let proposal = only(&rt);
    assert_eq!(
        new_work_days(&proposal.change),
        to_days("long", WEDNESDAY, FRIDAY)
    );
    assert_eq!(rt.state.state.proposals(), std::slice::from_ref(&proposal));
}

/// `CPA-050`: a press makes the task current and tells it once; the cells of a group stay for
/// reading.
#[test]
fn cpa050_groups_are_for_reading() {
    let mut rt = editing();
    let found = cell(&rt, "%ann", MONDAY);
    press_on(&mut rt, &found);
    let current = |e: &&CapacityEvent| **e == CapacityEvent::CurrentChanged(id("long"));
    assert_eq!(
        rt.state.events.iter().filter(current).count(),
        1,
        "{:?}",
        rt.state.events
    );
    for to in [("%crew", THURSDAY), ("%cy", MONDAY)] {
        let (from, to) = (place(&rt, "%crew", MONDAY), place(&rt, to.0, to.1));
        drag(&mut rt, from, to);
        assert!(rt.state.work.is_empty(), "{:?}", rt.state.work);
    }
}

/// `CPA-051`, J8.1: someone else gets the work; days and amount stay.
#[test]
fn cpa051_work_goes_to_someone_else() {
    let mut rt = editing();
    stand(&mut rt, "%ann", MONDAY, "long");
    let (from, to) = (place(&rt, "%ann", MONDAY), place(&rt, "%cy", MONDAY));
    drag(&mut rt, from, to);
    let WorkChange::Reassign { before, after } = only(&rt).change else {
        panic!("{:?}", rt.state.work)
    };
    assert_eq!(
        (before.resource(), after.resource()),
        (&id("ann"), &id("cy"))
    );
    assert_eq!(
        (after.task(), after.units()),
        (&id("long"), Units::Share { permille: 500 })
    );
}

/// `CPA-052`, `CPA-056`, J8.2: V, S and E in steps of 1 and 7 days, each said.
#[test]
fn cpa052_days_by_keys() {
    let cases: [(&str, &[Key], _); 5] = [
        ("v", &[Key::Right], to_days("long", TUESDAY, THURSDAY)),
        (
            "v",
            &[Key::PageDown],
            to_days("long", "2026-03-09", "2026-03-11"),
        ),
        (
            "v",
            &[Key::PageUp],
            to_days("long", "2026-02-23", "2026-02-25"),
        ),
        ("s", &[Key::Right], to_days("long", TUESDAY, WEDNESDAY)),
        ("e", &[Key::Right], to_days("long", MONDAY, THURSDAY)),
    ];
    for (sign, steps, expected) in cases {
        let mut rt = editing();
        stand(&mut rt, "%ann", MONDAY, "long");
        letter(&mut rt, sign);
        assert!(is_previewed(&rt), "{sign}");
        for step in steps {
            rt.take_announcements();
            press(&mut rt, step.clone());
            assert!(
                !crate::bench::said(&mut rt).trim().is_empty(),
                "each step is said"
            );
        }
        press(&mut rt, Key::Enter);
        assert_eq!(
            new_work_days(&only(&rt).change),
            expected,
            "{sign} {steps:?}"
        );
    }
}

/// `CPA-052`, J8.2: the same by buttons, and another person by keys and by buttons.
#[test]
fn cpa052_buttons_and_people() {
    for (action, step, expected) in [
        ("move", "more", to_days("long", TUESDAY, THURSDAY)),
        ("start", "less", to_days("long", "2026-03-01", WEDNESDAY)),
        ("end", "more", to_days("long", MONDAY, THURSDAY)),
    ] {
        let mut rt = editing();
        stand(&mut rt, "%ann", MONDAY, "long");
        use_tool(&mut rt, action);
        use_tool(&mut rt, step);
        use_tool(&mut rt, "apply");
        assert_eq!(
            new_work_days(&only(&rt).change),
            expected,
            "{action} {step}"
        );
    }
    for by_keys in [true, false] {
        let mut rt = editing();
        stand(&mut rt, "%ann", MONDAY, "long");
        if by_keys {
            letter(&mut rt, "v");
            press(&mut rt, Key::Down);
            press(&mut rt, Key::Enter);
        } else {
            use_tool(&mut rt, "move");
            use_tool(&mut rt, "down");
            use_tool(&mut rt, "apply");
        }
        let change = only(&rt).change;
        assert!(
            matches!(&change, WorkChange::Reassign { after, .. } if after.resource() == &id("bo"))
        );
    }
}

/// `CPA-053`, J8.2: amount, another person and the end of the work; meanwhile the bars count it.
#[test]
fn cpa053_amount_people_and_end() {
    let mut rt = editing();
    stand(&mut rt, "%ann", MONDAY, "long");
    letter(&mut rt, "a");
    press(&mut rt, Key::Right);
    says(&rt, "%ann", MONDAY, "60");
    press(&mut rt, Key::Enter);
    let change = only(&rt).change;
    let tenth = matches!(&change, WorkChange::Reassign { after, .. } if after.units() == Units::Share { permille: 600 });
    assert!(tenth, "{change:?}");

    let mut rt = editing();
    stand(&mut rt, "%ann", MONDAY, "long");
    letter(&mut rt, "g");
    press(&mut rt, Key::Enter);
    let WorkChange::Assign(new) = only(&rt).change else {
        panic!("{:?}", rt.state.work)
    };
    assert_eq!(
        (new.task(), new.units()),
        (&id("long"), Units::Share { permille: 1_000 })
    );
    assert_ne!(new.resource(), &id("ann"));

    for by_keys in [true, false] {
        let mut rt = editing();
        stand(&mut rt, "%ann", MONDAY, "long");
        if by_keys {
            press(&mut rt, Key::Delete);
        } else {
            use_tool(&mut rt, "leave");
        }
        if rt.state.work.is_empty() {
            press(&mut rt, Key::Enter);
        }
        assert!(matches!(only(&rt).change, WorkChange::Unassign(old) if old.id() == &id("a")));
    }
}

/// `CPA-053`: a sign of too much comes with the change, before anything is proposed.
#[test]
fn cpa053_too_much_is_seen_before() {
    let mut rt = editing();
    stand(&mut rt, "%ann", MONDAY, "long");
    letter(&mut rt, "a");
    for _ in 0..6 {
        press(&mut rt, Key::Right);
    }
    // 110 % of eight hours on Monday and Tuesday.
    let words = reason(&mut rt) + name(&cell(&rt, "%ann", MONDAY));
    assert!(
        words.contains("~capacity_over") || words.contains("~plan_over"),
        "{words}"
    );
    says(&rt, "%ann", MONDAY, "110");
    assert!(has_numbers(&words, &["2"]), "too much on two days: {words}");
    press(&mut rt, Key::Escape);
    says(&rt, "%ann", MONDAY, "50");
    assert!(rt.state.work.is_empty());
}

/// `CPA-054`, J8.2: a locked task stays, and the view says why.
#[test]
fn cpa054_what_cannot_change_says_why() {
    let mut desk = PlanDesk::editing(state());
    desk.locked = vec![id("long")];
    let mut rt = by_days(desk);
    stand(&mut rt, "%ann", MONDAY, "long");
    for sign in ["v", "s", "e", "a", "g", "delete"] {
        forget(&mut rt);
        if sign == "delete" {
            press(&mut rt, Key::Delete);
        } else {
            letter(&mut rt, sign);
        }
        let words = reason(&mut rt);
        assert!(words.contains(&mark("gantt_no_locked")), "{sign}: {words}");
        assert!(!is_previewed(&rt));
        press(&mut rt, Key::Escape);
    }
    stand(&mut rt, "%ann", MONDAY, "long");
    let (from, to) = (place(&rt, "%ann", MONDAY), place(&rt, "%ann", THURSDAY));
    drag(&mut rt, from, to);
    assert!(rt.state.work.is_empty());
}

/// `CPA-055`, J8.3: off until the host turns it on.
#[test]
fn cpa055_changing_work_is_off_at_first() {
    let mut rt = by_days(PlanDesk::new(state()));
    for name in TOOLS {
        assert!(tool(&mut rt, name).is_none(), "{name}");
    }
    let found = cell(&rt, "%ann", MONDAY);
    press_on(&mut rt, &found);
    enter(&mut rt);
    assert!(rt.state.state.go_to(&id("long")));
    settle(&mut rt);
    for sign in ["v", "s", "e", "a", "g"] {
        letter(&mut rt, sign);
        assert!(!is_previewed(&rt), "{sign}");
    }
    press(&mut rt, Key::Delete);
    press(&mut rt, Key::Enter);
    let (from, to) = (place(&rt, "%ann", MONDAY), place(&rt, "%ann", THURSDAY));
    drag(&mut rt, from, to);
    assert!(rt.state.work.is_empty());
}

/// `CPA-056`, J8.3: three sevenths of a week are three days.
#[test]
fn cpa056_days_in_columns_of_weeks() {
    let mut rt = open(PlanDesk::editing(state()));
    stand(&mut rt, "%ann", MONDAY, "long");
    let week = cell(&rt, "%ann", MONDAY).rect;
    let column = cell(&rt, "%ann", "2026-03-09").rect[0] - week[0];
    let from = (week[0] + column * 0.2, middle(week).1);
    drag(&mut rt, from, (from.0 + column * 3.0 / 7.0, from.1));
    assert_eq!(
        new_work_days(&only(&rt).change),
        to_days("long", THURSDAY, "2026-03-07")
    );
}

/// The cells of the row of Ann, by their place.
fn row(rt: &Capacities) -> Vec<ElementInfo> {
    let all = seen_parts(rt, &["%ann"]).into_iter();
    all.filter(|e| name(e).chars().any(|c| c.is_ascii_digit()) && e.rect[2] < 700.0)
        .collect()
}

/// Presses the cells of Ann until the month of March is chosen.
fn march(rt: &mut Capacities) -> ElementInfo {
    for one in row(rt) {
        press_on(rt, &one);
        let wanted = (&resource("ann"), day("2026-03-01"));
        if rt.state.state.selection() == Some(wanted) {
            return one;
        }
    }
    panic!("no cell of March in {:#?}", row(rt));
}

/// `CPA-056`, J8.3: in columns of a month the steps are 7 and 28 days, and a drag counts days.
#[test]
fn cpa056_days_in_columns_of_months() {
    let start = || {
        let mut rt = open(PlanDesk::editing(state()));
        enter(&mut rt);
        letter(&mut rt, "m");
        assert_eq!(rt.state.state.period(), Period::Month);
        let cell = march(&mut rt);
        enter(&mut rt);
        assert_eq!(rt.state.state.current(), Some(&id("long")));
        forget(&mut rt);
        (rt, cell)
    };
    for (key, expected) in [
        (Key::Right, to_days("long", "2026-03-09", "2026-03-11")),
        (Key::PageDown, to_days("long", "2026-03-30", "2026-04-01")),
    ] {
        let (mut rt, _) = start();
        letter(&mut rt, "v");
        press(&mut rt, key);
        press(&mut rt, Key::Enter);
        assert_eq!(new_work_days(&only(&rt).change), expected);
    }
    let (mut rt, cell) = start();
    let [x, _, w, _] = cell.rect;
    let from = (x + w * 0.2, middle(cell.visible).1);
    drag(&mut rt, from, (from.0 + w * 0.5, from.1));
    let (_, new, _) = new_work_days(&only(&rt).change).unwrap();
    // Half of a month of 31 days: 15 or 16 days, one more or less for the line between columns.
    let moved = day(&new).day_number() - day(MONDAY).day_number();
    assert!((14..=17).contains(&moved), "{moved} days");
}

/// `CPA-057`, J8.3: on a phone a finger moves only the chosen task; the buttons stand below, the
/// rest in a menu.
#[test]
fn cpa057_on_a_phone() {
    let go = |rt: &mut Capacities| {
        let (x, y) = middle(cell(rt, "%ann", MONDAY).visible);
        swipe(rt, (x, y), (x + 80.0, y), 1.0);
    };
    let mut rt = open_phone(PlanDesk::editing(state()));
    go(&mut rt);
    assert!(rt.state.work.is_empty());
    let mut rt = open_phone(PlanDesk::editing(state()));
    let (x, y) = middle(cell(&rt, "%ann", MONDAY).visible);
    swipe(&mut rt, (x, y), (x - 200.0, y), 1.0);
    assert!(rt.state.work.is_empty());
    let scrolled = |e: &CapacityEvent| matches!(e, CapacityEvent::Scrolled(_));
    assert!(
        rt.state.events.iter().any(scrolled),
        "the days scroll: {:?}",
        rt.state.events
    );
    let mut rt = open_phone(PlanDesk::editing(state()));
    assert!(rt.state.state.go_to(&id("long")));
    settle(&mut rt);
    let lowest = cell(&rt, "%cy", MONDAY).rect;
    let first = tool(&mut rt, "move").unwrap();
    assert!(
        first.rect[1] >= lowest[1] + lowest[3] - 1.0,
        "below the rows"
    );
    assert!(
        first.rect[2] >= 43.9 && first.rect[3] >= 43.9,
        "{:?}",
        first.rect
    );
    go(&mut rt);
    let days = new_work_days(&only(&rt).change);
    assert!(days.is_some_and(|(task, start, _)| task == "long" && start.as_str() > MONDAY));
    forget(&mut rt);
    let number = rt.state.state.proposals()[0].number;
    assert_eq!(rt.state.state.accept(number), Applied::Accepted);
    settle(&mut rt);
    let more = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("plan/edit/tools/more"));
    press_at(
        &mut rt,
        middle(more.expect("a menu of what has no room").visible),
    );
    let menu = |e: &ElementInfo| {
        e.key
            .as_deref()
            .is_some_and(|k| k.starts_with("plan/edit/tools/menu/"))
    };
    assert!(rt.elements().iter().any(menu));
}

/// `CPA-058`, J8.1: one proposal, a dashed outline until the host answers, its reason if it refuses.
#[test]
fn cpa058_the_host_answers() {
    let mut rt = editing();
    stand(&mut rt, "%ann", MONDAY, "long");
    assert!(has_tool(&mut rt, "move"));
    letter(&mut rt, "v");
    press(&mut rt, Key::Escape);
    letter(&mut rt, "v");
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Left);
    press(&mut rt, Key::Enter);
    assert!(rt.state.work.is_empty(), "nothing changed");
    press(&mut rt, Key::Escape);
    enter(&mut rt);
    letter(&mut rt, "v");
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Enter);
    let first = only(&rt);
    let before = cell(&rt, "%ann", MONDAY).rect;
    let free = cell(&rt, "%cy", MONDAY).rect;
    let seen = picture(&mut rt);
    assert_dashed(&seen, before, "the work that waits");
    assert_eq!(seen.strokes(free), 0);
    assert_eq!(
        rt.state.state.reject(first.number + 1_000, "no"),
        Applied::Stale
    );
    assert_eq!(
        rt.state.state.reject(first.number, "Ann is ill"),
        Applied::Accepted
    );
    settle(&mut rt);
    assert!(notice(&rt).is_some_and(|n| n.contains("Ann is ill")));
    assert!(rt.state.state.proposals().is_empty());
    let place = cell(&rt, "%ann", MONDAY).rect;
    assert_eq!(picture(&mut rt).strokes(place), 0);
    assert_eq!(rt.state.state.accept(first.number), Applied::Stale);
}
