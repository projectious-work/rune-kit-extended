//! `planning-views@v3`: work changes in the resource view (J8).

use rune_kit_extended::model::base::Applied;
use rune_kit_extended::model::plan::{Plan, Task, Units, WorkChange};
use rune_kit_extended::rune::Key;
use rune_kit_extended::view::planning::{BucketSize, ResourceEvent, ResourceState, WorkProposal};

use crate::bench::{
    carry, day, day_text, drag, hold, letter, mark, middle, name, press_at, press_on,
};
use crate::planning_desk::{
    PlanDesk, TOOLS, Window, assert_dashed, boxes, cell, enter, forget, has_numbers, has_tool,
    is_previewed, look, new_work_days, notice, numbers, open, open_at, open_phone, picture,
    to_days, told, tool, use_tool,
};
use crate::planning_model::{days, id, share, work};
use crate::planning_resources::{FRIDAY, MONDAY, THURSDAY, TUESDAY, WEDNESDAY, state};
use crate::support::{press, settle, swipe};

type Work = Window<ResourceState>;

/// Ann spends half of Monday and Tuesday on `long`, Bo two hours of Tuesday on `short`; Cy is free.
fn desk() -> PlanDesk<ResourceState> {
    PlanDesk::editing(state(
        vec![
            days("long", MONDAY, WEDNESDAY),
            days("short", TUESDAY, WEDNESDAY),
        ],
        &["ann", "bo", "cy"],
        vec![
            share("a", "long", "ann", 500),
            work("b", "short", "bo", 120),
        ],
    ))
}

/// Presses a cell, which makes its task current, and goes to the content.
fn stand(rt: &mut Work, who: &str, date: &str, task: &str) {
    let found = cell(rt, who, date);
    press_on(rt, &found);
    enter(rt);
    assert_eq!(
        rt.state.state.current(),
        Some(&id(task)),
        "the task of the pressed cell"
    );
    forget(rt);
}

/// The only proposal since the last look.
fn only(rt: &Work) -> WorkProposal {
    assert_eq!(rt.state.work.len(), 1, "{:?}", rt.state.work);
    rt.state.work[0].clone()
}

fn apply(rt: &mut Work, proposal: &WorkProposal) {
    let next = rt.state.state.plan().worked(&proposal.change).unwrap();
    rt.state.state.set_plan(next);
    assert_eq!(rt.state.state.accept(proposal.number), Applied::Accepted);
    settle(rt);
    forget(rt);
}

fn place(rt: &Work, who: &str, date: &str) -> (f32, f32) {
    middle(cell(rt, who, date).visible)
}

/// Hours of load and capacity in the name of a cell.
fn says(rt: &Work, who: &str, date: &str, expected: &str) {
    let words = name(&cell(rt, who, date)).to_owned();
    assert!(
        has_numbers(&words, &[expected, "8"]),
        "{expected} of 8 h: {words}"
    );
}

/// `PLV-073`, `PLV-081`, J8.1: two days to the right; while it is held all sums are those of the
/// change, the old cells pale and the new ones in dashed boxes.
#[test]
fn plv073_the_work_of_a_cell_goes_to_other_days() {
    let mut rt = open(desk());
    stand(&mut rt, "%ann", MONDAY, "long");
    let (from, to) = (place(&rt, "%ann", MONDAY), place(&rt, "%ann", WEDNESDAY));
    let old = cell(&rt, "%ann", MONDAY).rect;
    let before = look(&rt, old);
    says(&rt, "%ann", MONDAY, "4");
    hold(&mut rt, from, to);
    assert!(is_previewed(&rt));
    assert!(rt.state.work.is_empty(), "nothing before the end");
    says(&rt, "%ann", MONDAY, "0");
    for date in [WEDNESDAY, THURSDAY] {
        says(&rt, "%ann", date, "4");
        let (x, y) = place(&rt, "%ann", date);
        let covers =
            |[left, top, w, h]: &[f32; 4]| x >= *left && x <= left + w && y >= *top && y <= top + h;
        let all = boxes(&rt);
        assert!(all.iter().any(covers), "no box at {date}: {all:?}");
    }
    assert_ne!(look(&rt, old), before, "the old cell is pale");
    rt.pointer_up(to.0, to.1);
    settle(&mut rt);
    assert_eq!(
        new_work_days(&only(&rt).change),
        to_days("long", WEDNESDAY, FRIDAY)
    );
    assert!(!is_previewed(&rt));
}

/// `PLV-073`: the box of the new place is dashed.
#[test]
fn plv073_the_new_place_has_a_dashed_box() {
    let mut rt = open(desk());
    stand(&mut rt, "%ann", MONDAY, "long");
    let (from, to) = (place(&rt, "%ann", MONDAY), place(&rt, "%ann", THURSDAY));
    hold(&mut rt, from, to);
    let all = boxes(&rt);
    let seen = picture(&mut rt);
    assert!(
        all.iter().any(|b| seen.is_dashed_box(*b)),
        "no dashed line around one of {all:?}"
    );
    rt.cancel_pointer();
    settle(&mut rt);
    assert!(!is_previewed(&rt));
    assert!(
        rt.state.work.is_empty(),
        "`PLV-081`: a cancelled drag proposes nothing"
    );
}

/// `PLV-073`: a press chooses the task that loads the cell most, unless the current one loads it.
#[test]
fn plv073_a_press_chooses_the_task_of_the_cell() {
    let two = state(
        vec![
            days("small", MONDAY, TUESDAY),
            days("large", MONDAY, TUESDAY),
            days("other", TUESDAY, WEDNESDAY),
        ],
        &["ann"],
        vec![
            work("a", "small", "ann", 60),
            work("b", "large", "ann", 180),
            work("c", "other", "ann", 60),
        ],
    );
    let mut rt = open(PlanDesk::editing(two));
    let monday = cell(&rt, "%ann", MONDAY);
    press_on(&mut rt, &monday);
    assert_eq!(rt.state.state.current(), Some(&id("large")));
    let changed = |e: &&ResourceEvent| matches!(e, ResourceEvent::CurrentChanged(_));
    assert_eq!(rt.state.events.iter().filter(changed).count(), 1);
    assert!(rt.state.state.go_to(&id("small")));
    settle(&mut rt);
    let monday = cell(&rt, "%ann", MONDAY);
    press_on(&mut rt, &monday);
    assert_eq!(
        rt.state.state.current(),
        Some(&id("small")),
        "it loads the cell too"
    );
    let tuesday = cell(&rt, "%ann", TUESDAY);
    press_on(&mut rt, &tuesday);
    assert_eq!(rt.state.state.current(), Some(&id("other")));
    assert!(rt.state.work.is_empty());
}

/// `PLV-074`, J8.1: in the row of someone else the days and the amount stay.
#[test]
fn plv074_work_goes_to_someone_else() {
    let mut rt = open(desk());
    stand(&mut rt, "%ann", MONDAY, "long");
    let (from, to) = (place(&rt, "%ann", MONDAY), place(&rt, "%cy", MONDAY));
    drag(&mut rt, from, to);
    let WorkChange::Reassign { before, after } = only(&rt).change else {
        panic!("{:?}", rt.state.work)
    };
    assert_eq!((before.id(), before.resource()), (&id("a"), &id("ann")));
    assert_eq!(
        (after.id(), after.task(), after.resource()),
        (&id("a"), &id("long"), &id("cy"))
    );
    assert_eq!(after.units(), Units::Share { permille: 500 });
}

/// `PLV-074`: a drag to the side and down changes one of both.
#[test]
fn plv074_one_drag_changes_one_thing() {
    let mut rt = open(desk());
    stand(&mut rt, "%ann", MONDAY, "long");
    let (from, to) = (place(&rt, "%ann", MONDAY), place(&rt, "%cy", THURSDAY));
    drag(&mut rt, from, to);
    let change = only(&rt).change;
    let days = new_work_days(&change).is_some();
    let person =
        matches!(&change, WorkChange::Reassign { after, .. } if after.resource() == &id("cy"));
    assert!(days != person, "{change:?}");
}

/// What a letter or a button starts, the steps and what it proposes.
type Step = (
    &'static str,
    &'static str,
    Vec<Key>,
    Option<(String, String, String)>,
);

fn day_steps() -> Vec<Step> {
    vec![
        (
            "m",
            "move",
            vec![Key::Right],
            to_days("long", TUESDAY, THURSDAY),
        ),
        (
            "m",
            "move",
            vec![Key::PageDown],
            to_days("long", "2026-03-09", "2026-03-11"),
        ),
        (
            "m",
            "move",
            vec![Key::PageDown, Key::PageUp, Key::Left],
            to_days("long", "2026-03-01", TUESDAY),
        ),
        (
            "s",
            "start",
            vec![Key::Right],
            to_days("long", TUESDAY, WEDNESDAY),
        ),
        (
            "s",
            "start",
            vec![Key::Left],
            to_days("long", "2026-03-01", WEDNESDAY),
        ),
        (
            "e",
            "end",
            vec![Key::Right, Key::Right],
            to_days("long", MONDAY, FRIDAY),
        ),
        // The last day left of a task stays.
        (
            "e",
            "end",
            vec![Key::Left, Key::Left, Key::Left],
            to_days("long", MONDAY, TUESDAY),
        ),
    ]
}

/// `PLV-075`, `PLV-079`, J8.2: days by keys, in steps of 1 and 7, each step said.
#[test]
fn plv075_days_by_keys() {
    for (sign, _, steps, expected) in day_steps() {
        let mut rt = open(desk());
        stand(&mut rt, "%ann", MONDAY, "long");
        letter(&mut rt, sign);
        assert!(is_previewed(&rt), "{sign}");
        for step in &steps {
            rt.take_announcements();
            press(&mut rt, step.clone());
            assert!(
                !crate::bench::said(&mut rt).trim().is_empty(),
                "{sign}: a step is said"
            );
        }
        assert!(rt.state.work.is_empty());
        press(&mut rt, Key::Enter);
        assert_eq!(
            new_work_days(&only(&rt).change),
            expected,
            "{sign} {steps:?}"
        );
    }
}

/// `PLV-075`, J8.2: the same by buttons: an action, `more` or `less`, `apply`.
#[test]
fn plv075_days_by_buttons() {
    for (action, step, expected) in [
        ("move", "more", to_days("long", TUESDAY, THURSDAY)),
        ("move", "less", to_days("long", "2026-03-01", TUESDAY)),
        ("start", "more", to_days("long", TUESDAY, WEDNESDAY)),
        ("end", "more", to_days("long", MONDAY, THURSDAY)),
        ("end", "less", to_days("long", MONDAY, TUESDAY)),
    ] {
        let mut rt = open(desk());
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
}

/// `PLV-075`: someone else by keys and by buttons; the cells already count it.
#[test]
fn plv075_someone_else_without_a_drag() {
    for by_keys in [true, false] {
        let mut rt = open(desk());
        stand(&mut rt, "%ann", MONDAY, "long");
        if by_keys {
            letter(&mut rt, "m");
            press(&mut rt, Key::Down);
            says(&rt, "%bo", MONDAY, "4");
            // Two hours of `short` and four of `long`.
            says(&rt, "%bo", TUESDAY, "6");
            press(&mut rt, Key::Enter);
        } else {
            use_tool(&mut rt, "move");
            use_tool(&mut rt, "down");
            use_tool(&mut rt, "apply");
        }
        let change = only(&rt).change;
        let gone =
            matches!(&change, WorkChange::Reassign { after, .. } if after.resource() == &id("bo"));
        assert!(gone, "{change:?}");
    }
}

/// The amount that a proposal gives.
fn new_units(rt: &Work) -> Units {
    match only(rt).change {
        WorkChange::Reassign { after, .. } => after.units(),
        other => panic!("{other:?}"),
    }
}

/// `PLV-076`, J8.2: a tenth of a share or an hour of work, by keys and by buttons.
#[test]
fn plv076_the_amount_changes_in_steps() {
    let cases = [
        (
            "%ann",
            "long",
            Key::Right,
            "more",
            Units::Share { permille: 600 },
        ),
        (
            "%ann",
            "long",
            Key::Left,
            "less",
            Units::Share { permille: 400 },
        ),
        (
            "%bo",
            "short",
            Key::Right,
            "more",
            Units::Work { minutes: 180 },
        ),
        (
            "%bo",
            "short",
            Key::Left,
            "less",
            Units::Work { minutes: 60 },
        ),
    ];
    for (who, task, key, button, expected) in cases {
        let mut rt = open(desk());
        stand(&mut rt, who, TUESDAY, task);
        letter(&mut rt, "a");
        press(&mut rt, key);
        press(&mut rt, Key::Enter);
        assert_eq!(new_units(&rt), expected, "{who} by keys");

        let mut rt = open(desk());
        stand(&mut rt, who, TUESDAY, task);
        use_tool(&mut rt, "amount");
        use_tool(&mut rt, button);
        use_tool(&mut rt, "apply");
        assert_eq!(new_units(&rt), expected, "{who} by buttons");
    }
}

/// `PLV-076`: never to nothing: something stays, however often the amount gets less.
#[test]
fn plv076_the_amount_never_becomes_nothing() {
    for (who, task) in [("%ann", "long"), ("%bo", "short")] {
        let mut rt = open(desk());
        stand(&mut rt, who, TUESDAY, task);
        letter(&mut rt, "a");
        for _ in 0..12 {
            press(&mut rt, Key::Left);
        }
        press(&mut rt, Key::Enter);
        match new_units(&rt) {
            Units::Share { permille } => assert!((1..=100).contains(&permille), "{permille}"),
            Units::Work { minutes } => assert!((1..=60).contains(&minutes), "{minutes}"),
        }
    }
}

/// `PLV-076`, J8.2: a new person with all of their capacity; the preview says that Bo has too much
/// on the one day on which `short` takes two hours.
#[test]
fn plv076_a_person_joins() {
    for by_keys in [true, false] {
        let mut rt = open(desk());
        stand(&mut rt, "%ann", MONDAY, "long");
        if by_keys {
            letter(&mut rt, "g");
        } else {
            use_tool(&mut rt, "join");
        }
        // 8 hours on Monday, 10 on Tuesday, or the next person: Cy has nothing else.
        let mut words = told(&mut rt);
        if !words.contains("%bo") {
            press(&mut rt, Key::Up);
            words = told(&mut rt);
        }
        assert!(words.contains("%bo"), "{words}");
        says(&rt, "%bo", TUESDAY, "10");
        assert!(
            numbers(&words).contains(&"1".to_owned()),
            "too much on one day: {words}"
        );
        if by_keys {
            press(&mut rt, Key::Enter);
        } else {
            use_tool(&mut rt, "apply");
        }
        let WorkChange::Assign(new) = only(&rt).change else {
            panic!("{:?}", rt.state.work)
        };
        assert_eq!((new.task(), new.resource()), (&id("long"), &id("bo")));
        assert_eq!(new.units(), Units::Share { permille: 1_000 });
        assert!(
            rt.state.state.plan().assignment(new.id()).is_none(),
            "an identity of its own"
        );
    }
}

/// Ends the work of the current task and proposes it, also where the view waits for `Enter`.
fn end_work(rt: &mut Work, by_keys: bool) {
    if by_keys {
        press(rt, Key::Delete);
    } else {
        use_tool(rt, "leave");
    }
    if rt.state.work.is_empty() {
        press(rt, Key::Enter);
    }
}

/// `PLV-076`, J8.2: the work of someone ends, and the host can take that back (`PLV-072`, J8.5).
#[test]
fn plv076_work_ends_and_comes_back() {
    for by_keys in [true, false] {
        let mut rt = open(desk());
        stand(&mut rt, "%ann", MONDAY, "long");
        end_work(&mut rt, by_keys);
        let proposal = only(&rt);
        assert!(matches!(&proposal.change, WorkChange::Unassign(old) if old.id() == &id("a")));
        says(&rt, "%ann", MONDAY, "4");
        apply(&mut rt, &proposal);
        says(&rt, "%ann", MONDAY, "0");
        let back = rt
            .state
            .state
            .plan()
            .worked(&proposal.change.inverse())
            .unwrap();
        rt.state.state.set_plan(back);
        settle(&mut rt);
        says(&rt, "%ann", MONDAY, "4");
    }
}

/// Each key that changes work.
const LETTERS: [&str; 5] = ["m", "s", "e", "a", "g"];

/// Presses a key, tries a step and proposes it; what the view said, in the notice or aloud.
fn attempt(rt: &mut Work, sign: &str) -> String {
    forget(rt);
    if sign == "delete" {
        press(rt, Key::Delete);
    } else {
        letter(rt, sign);
    }
    let words = notice(rt).unwrap_or_default() + &crate::bench::said(rt);
    assert!(!is_previewed(rt), "{sign} starts nothing");
    words
}

/// `PLV-077`, J8.3: nothing of a locked or a waiting task changes, and the view says why.
#[test]
fn plv077_locked_and_waiting_tasks_stay() {
    for (waits, why) in [(false, "gantt_no_locked"), (true, "gantt_no_waiting")] {
        let mut desk = desk();
        if waits {
            desk.pending = vec![id("long")];
        } else {
            desk.locked = vec![id("long")];
        }
        let mut rt = open(desk);
        stand(&mut rt, "%ann", MONDAY, "long");
        for sign in LETTERS.iter().chain(&["delete"]) {
            let words = attempt(&mut rt, sign);
            assert!(words.contains(&mark(why)), "{sign} says why: {words}");
            press(&mut rt, Key::Escape);
        }
        let (from, to) = (place(&rt, "%ann", MONDAY), place(&rt, "%ann", THURSDAY));
        drag(&mut rt, from, to);
        assert!(rt.state.work.is_empty());
    }
}

/// `PLV-077`, J8.3: a phase and a task without a time keep what they have; only work can end.
#[test]
fn plv077_phases_and_tasks_without_a_time() {
    let plan = || {
        state(
            vec![
                Task::group(id("phase"), "#phase"),
                days("part", MONDAY, WEDNESDAY).parent(id("phase")),
                Task::group(id("idea"), "#idea"),
            ],
            &["ann", "bo"],
            vec![
                share("a", "phase", "ann", 500),
                share("b", "idea", "ann", 500),
            ],
        )
    };
    let mut rt = open(PlanDesk::editing(plan()));
    stand(&mut rt, "%ann", MONDAY, "phase");
    for sign in LETTERS {
        let words = attempt(&mut rt, sign);
        assert!(!words.trim().is_empty(), "{sign} says why");
        press(&mut rt, Key::Escape);
    }
    assert!(rt.state.work.is_empty());
    end_work(&mut rt, true);
    assert!(matches!(only(&rt).change, WorkChange::Unassign(old) if old.id() == &id("a")));

    let mut rt = open(PlanDesk::editing(plan()));
    crate::planning_desk::stand(&mut rt, "idea");
    for sign in LETTERS {
        let words = attempt(&mut rt, sign);
        assert!(!words.trim().is_empty(), "{sign} says why");
        press(&mut rt, Key::Escape);
    }
    assert!(rt.state.work.is_empty());
}

/// `PLV-077`: nobody gets a task twice.
#[test]
fn plv077_nobody_gets_a_task_twice() {
    let both = state(
        vec![days("t", MONDAY, WEDNESDAY)],
        &["ann", "bo"],
        vec![share("a", "t", "ann", 500), share("b", "t", "bo", 500)],
    );
    let mut rt = open(PlanDesk::editing(both));
    stand(&mut rt, "%ann", MONDAY, "t");
    let (from, to) = (place(&rt, "%ann", MONDAY), place(&rt, "%bo", MONDAY));
    drag(&mut rt, from, to);
    let words = notice(&rt).unwrap_or_default() + &crate::bench::said(&mut rt);
    assert!(words.contains(&mark("already")), "{words}");
    assert!(rt.state.work.is_empty());
    press(&mut rt, Key::Escape);
    enter(&mut rt);
    letter(&mut rt, "m");
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Enter);
    assert!(rt.state.work.is_empty(), "{:?}", rt.state.work);
}

/// `PLV-078`, J8.3: without the host's word no key, drag or button is there.
#[test]
fn plv078_changing_work_is_off_at_first() {
    let mut desk = desk();
    desk.editable = false;
    let mut rt = open(desk);
    for name in TOOLS {
        assert!(tool(&mut rt, name).is_none(), "{name}");
    }
    let found = cell(&rt, "%ann", MONDAY);
    press_on(&mut rt, &found);
    enter(&mut rt);
    assert!(rt.state.state.go_to(&id("long")));
    settle(&mut rt);
    for sign in LETTERS {
        letter(&mut rt, sign);
        assert!(!is_previewed(&rt), "{sign}");
        press(&mut rt, Key::Right);
        press(&mut rt, Key::Enter);
        press(&mut rt, Key::Escape);
    }
    press(&mut rt, Key::Delete);
    press(&mut rt, Key::Enter);
    let (from, to) = (place(&rt, "%ann", MONDAY), place(&rt, "%ann", THURSDAY));
    drag(&mut rt, from, to);
    let (from, to) = (place(&rt, "%ann", MONDAY), place(&rt, "%bo", MONDAY));
    drag(&mut rt, from, to);
    assert!(rt.state.work.is_empty());
}

/// `PLV-079`, J8.4: in a column of a week three sevenths of its width are three days.
#[test]
fn plv079_days_in_columns_of_weeks() {
    let mut rt = open(desk());
    stand(&mut rt, "%ann", MONDAY, "long");
    letter(&mut rt, "-");
    assert_eq!(rt.state.state.bucket(), BucketSize::Week);
    forget(&mut rt);
    let week = cell(&rt, "%ann", MONDAY).rect;
    let next = cell(&rt, "%ann", "2026-03-09").rect;
    let column = next[0] - week[0];
    let from = (week[0] + column * 0.2, middle(week).1);
    drag(&mut rt, from, (from.0 + column * 3.0 / 7.0, from.1));
    assert_eq!(
        new_work_days(&only(&rt).change),
        to_days("long", THURSDAY, "2026-03-07")
    );
}

/// `PLV-080`, J8.4: a finger scrolls; only the work of the current task goes with it.
#[test]
fn plv080_a_finger_moves_only_the_current_task() {
    let mut rt = open_phone(desk());
    let (from, to) = (place(&rt, "%ann", MONDAY), place(&rt, "%ann", TUESDAY));
    swipe(&mut rt, from, to, 1.0);
    assert!(rt.state.work.is_empty(), "no task is current");
    let mut rt = open_phone(desk());
    let (x, y) = place(&rt, "%ann", MONDAY);
    swipe(&mut rt, (x, y), (x - 150.0, y), 1.0);
    assert!(rt.state.work.is_empty());
    let scrolled = |e: &ResourceEvent| matches!(e, ResourceEvent::Scrolled(_));
    assert!(
        rt.state.events.iter().any(scrolled),
        "the days scroll: {:?}",
        rt.state.events
    );

    let mut rt = open_phone(desk());
    assert!(rt.state.state.go_to(&id("long")));
    settle(&mut rt);
    let (from, to) = (place(&rt, "%ann", MONDAY), place(&rt, "%ann", TUESDAY));
    swipe(&mut rt, from, to, 1.0);
    assert_eq!(
        new_work_days(&only(&rt).change),
        to_days("long", TUESDAY, THURSDAY)
    );
}

/// `PLV-080`, `PLV-057`: in a narrow view the buttons stand below it, large enough for a finger, and
/// what has no room is in a menu at their end.
#[test]
fn plv080_the_buttons_of_a_narrow_view() {
    let mut rt = open_phone(desk());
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
    for name in ["start", "end", "amount", "join", "leave"] {
        assert!(
            tool(&mut rt, name).is_some(),
            "{name} in the line or its menu"
        );
    }
    let wide = open(desk());
    let bar = wide
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("plan/edit/move"));
    assert!(bar.is_some_and(|e| e.rect[1] < lowest[1].max(cell(&wide, "%ann", MONDAY).rect[1])));
}

/// `PLV-080`: the menu works like the buttons.
#[test]
fn plv080_what_has_no_room_is_in_a_menu() {
    let mut desk = desk();
    desk.plain = true;
    let mut rt = open_at(desk, (390.0, 800.0));
    assert!(rt.state.state.go_to(&id("long")));
    settle(&mut rt);
    let more = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("plan/edit/tools/more"));
    let more = more.unwrap_or_else(|| panic!("seven buttons have no room in 390 points"));
    press_at(&mut rt, middle(more.visible));
    let menu = |e: &rune_kit_extended::rune::ElementInfo| {
        e.key
            .as_deref()
            .is_some_and(|k| k.starts_with("plan/edit/tools/menu/"))
    };
    assert!(rt.elements().iter().any(menu));
    press(&mut rt, Key::Escape);
    use_tool(&mut rt, "leave");
    if rt.state.work.is_empty() {
        press(&mut rt, Key::Enter);
    }
    assert!(matches!(only(&rt).change, WorkChange::Unassign(_)));
}

/// `PLV-081`: what changes nothing, Escape and the button for it propose nothing.
#[test]
fn plv081_nothing_changed_proposes_nothing() {
    let mut rt = open(desk());
    stand(&mut rt, "%ann", MONDAY, "long");
    letter(&mut rt, "m");
    press(&mut rt, Key::Enter);
    press(&mut rt, Key::Escape);
    letter(&mut rt, "m");
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Left);
    press(&mut rt, Key::Enter);
    press(&mut rt, Key::Escape);
    letter(&mut rt, "a");
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Escape);
    assert!(!is_previewed(&rt));
    use_tool(&mut rt, "move");
    use_tool(&mut rt, "more");
    use_tool(&mut rt, "cancel");
    assert!(!is_previewed(&rt));
    let (from, to) = (place(&rt, "%ann", MONDAY), place(&rt, "%ann", WEDNESDAY));
    hold(&mut rt, from, to);
    carry(&mut rt, to, from);
    rt.pointer_up(from.0, from.1);
    settle(&mut rt);
    assert!(rt.state.work.is_empty(), "{:?}", rt.state.work);
}

/// `PLV-081`, `PLV-059`, J8.5: the work waits with a dashed outline until the host answers; an
/// answer to something else is `Stale`.
#[test]
fn plv081_the_host_accepts_or_refuses() {
    let mut rt = open(desk());
    stand(&mut rt, "%ann", MONDAY, "long");
    letter(&mut rt, "m");
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Enter);
    let first = only(&rt);
    assert_eq!(rt.state.state.proposals(), std::slice::from_ref(&first));
    says(&rt, "%ann", MONDAY, "4");
    let seen = picture(&mut rt);
    assert_dashed(&seen, cell(&rt, "%ann", MONDAY).rect, "the work that waits");
    let words = attempt(&mut rt, "a");
    assert!(words.contains(&mark("gantt_no_waiting")), "{words}");
    assert_eq!(rt.state.state.accept(first.number + 1_000), Applied::Stale);
    assert_eq!(
        rt.state.state.reject(first.number + 1_000, "no"),
        Applied::Stale
    );
    assert_eq!(rt.state.state.proposals().len(), 1);

    assert_eq!(
        rt.state.state.reject(first.number, "Ann is ill"),
        Applied::Accepted
    );
    settle(&mut rt);
    assert!(rt.state.state.proposals().is_empty());
    assert!(
        notice(&rt).is_some_and(|n| n.contains("Ann is ill")),
        "the reason of the host"
    );
    crate::support::click(&mut rt, "plan/notice/dismiss");
    assert!(notice(&rt).is_none());
    assert_eq!(rt.state.state.accept(first.number), Applied::Stale);

    forget(&mut rt);
    enter(&mut rt);
    letter(&mut rt, "m");
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Enter);
    let second = only(&rt);
    assert_ne!(second.number, first.number);
    apply(&mut rt, &second);
    says(&rt, "%ann", MONDAY, "0");
    says(&rt, "%ann", WEDNESDAY, "4");
    assert!(rt.state.state.proposals().is_empty());
}

/// `PLV-081`: other people, or the same in another order, end a preview that goes to one of them;
/// `PLV-071`: so does a new time of the task.
#[test]
fn plv081_a_new_plan_ends_a_preview() {
    let parts = |people: &[&str], start: &str| -> Plan {
        let tasks = vec![
            days("long", start, WEDNESDAY),
            days("short", TUESDAY, WEDNESDAY),
        ];
        let all = vec![
            share("a", "long", "ann", 500),
            work("b", "short", "bo", 120),
        ];
        state(tasks, people, all).plan().clone()
    };
    let down: &[Key] = &[Key::Down];
    for (steps, next) in [
        (down, parts(&["bo", "ann", "cy"], MONDAY)),
        (down, parts(&["ann", "bo"], MONDAY)),
        (&[Key::Right], parts(&["ann", "bo", "cy"], "2026-03-01")),
    ] {
        let mut rt = open(desk());
        stand(&mut rt, "%ann", MONDAY, "long");
        letter(&mut rt, "m");
        for step in steps {
            press(&mut rt, step.clone());
        }
        assert!(is_previewed(&rt));
        rt.state.state.set_plan(next);
        settle(&mut rt);
        assert!(!is_previewed(&rt));
        press(&mut rt, Key::Enter);
        assert!(rt.state.work.is_empty());
    }
}

/// `PLV-075`, `PLV-053`: the view says the new days while keys move the work.
#[test]
fn plv075_the_new_days_are_said() {
    let mut rt = open(desk());
    stand(&mut rt, "%ann", MONDAY, "long");
    assert!(has_tool(&mut rt, "move"));
    letter(&mut rt, "m");
    press(&mut rt, Key::PageDown);
    let words = told(&mut rt);
    assert!(words.contains(&day_text(day("2026-03-09"))), "{words}");
}
