//! `gantt-editing@v3`: pauses, deadline and constraint by keyboard and buttons, and the line of
//! actions.

use rune_kit_extended::model::plan::{
    Constraint, ConstraintKind, MOST_PAUSES, Plan, PlanChange, Task, TaskGroup, Timing,
};
use rune_kit_extended::model::time::Date;
use rune_kit_extended::rune::Key;
use rune_kit_extended::view::messages::GanttDetailMessages;

use crate::common::{
    choose_item, id, ids, instant, keys, letter, march, plan, says, task, there, title, words_of,
};
use crate::gantt_host::{
    GRID, Host, WIDE, Window, agree, at_rows, choose, days, editing, open, previewing, proposed,
    the_proposal,
};
use crate::support::{click, press, rect, settle};

/// An application that also lets its users change the details.
fn details(plan: Plan) -> Host {
    let mut given = editing(plan);
    given.details = true;
    given
}

fn one(task: Task) -> Plan {
    plan(vec![task], vec![])
}

/// The time and the pauses of the one proposal.
fn split_to(rt: &Window) -> (Timing, Vec<Timing>) {
    match the_proposal(rt).change {
        PlanChange::Pauses { after, .. } => (after.timing, after.pauses),
        other => panic!("no pauses: {other:?}"),
    }
}

fn due_to(rt: &Window) -> Option<Date> {
    match the_proposal(rt).change {
        PlanChange::Deadline { after, .. } => after,
        other => panic!("no deadline: {other:?}"),
    }
}

fn bound_to(rt: &Window) -> Option<Constraint> {
    match the_proposal(rt).change {
        PlanChange::Constraint { after, .. } => after,
        other => panic!("no constraint: {other:?}"),
    }
}

/// Starts an action on `a` of a plan with one task, presses keys and gives the window.
fn act(task: Task, sign: &str, steps: &[Key]) -> Window {
    let mut rt = at_rows(details(one(task)), "a");
    letter(&mut rt, sign);
    keys(&mut rt, steps);
    rt
}

/// `GED-056`, J5.1: with editing, but without the details, their keys do nothing and the menu does
/// not offer them.
#[test]
fn ged056_details_are_off_at_first() {
    let given = || one(task("a", 2, 12).pauses([days(5, 6)]));
    let words = GanttDetailMessages::default();
    let offers = |rt: &Window, label: &str| {
        rt.elements().iter().any(|one| {
            let name = one.accessible_name.as_deref().unwrap_or("");
            one.role.starts_with("menuitem") && name.starts_with(label)
        })
    };
    for with in [false, true] {
        let mut host = editing(given());
        host.details = with;
        let mut rt = at_rows(host, "a");
        if !with {
            for sign in ["x", "j", "d", "c"] {
                letter(&mut rt, sign);
                assert!(!previewing(&rt), "{sign}");
                press(&mut rt, Key::Enter);
            }
            assert!(proposed(&rt).is_empty());
        }
        click(&mut rt, "plan/edit/more");
        for label in [
            &words.split,
            &words.join,
            &words.set_deadline,
            &words.set_constraint,
        ] {
            assert_eq!(offers(&rt, label), with, "{label}");
        }
    }
}

/// `GED-051`, `GED-059`, J5.2: a split begins in the middle of the ten days of work with a pause of
/// one day; Right moves the place by a day. Up and Down make the pause longer or shorter: the
/// catalog and the journey differ about which does what, so one of them has to give two days. The
/// host applies it and the inverse restores the plan.
#[test]
fn ged059_a_split_begins_in_the_middle() {
    let whole = || task("a", 2, 12);
    let rt = act(whole(), "x", &[Key::Enter]);
    assert_eq!(split_to(&rt), (days(2, 13), vec![days(7, 8)]));
    let rt = act(whole(), "x", &[Key::Right, Key::Right, Key::Enter]);
    assert_eq!(split_to(&rt), (days(2, 13), vec![days(9, 10)]));
    let lengths = [Key::Up, Key::Down].map(|key| {
        let rt = act(whole(), "x", &[Key::Right, key, Key::Enter]);
        split_to(&rt)
    });
    let longer = (days(2, 14), vec![days(8, 10)]);
    assert_eq!(
        lengths.iter().filter(|one| **one == longer).count(),
        1,
        "{lengths:?}"
    );
    let mut rt = act(whole(), "x", &[Key::Enter]);
    let before = rt.state.gantt.plan().tasks().to_vec();
    let proposal = the_proposal(&rt);
    agree(&mut rt, proposal.number, &proposal.change);
    let plan = rt.state.gantt.plan();
    assert_eq!(plan.task(&id("a")).unwrap().paused(), [days(7, 8)]);
    let back = plan.applied(&proposal.change.inverse()).unwrap();
    assert_eq!(back.tasks(), before);
}

/// `GED-059`: the page keys move the place by seven steps, one forward and the other back.
#[test]
fn ged059_page_keys_move_the_split_by_seven_days() {
    let places = [Key::PageUp, Key::PageDown].map(|key| {
        let rt = act(task("a", 2, 32), "x", &[key, Key::Enter]);
        split_to(&rt).1
    });
    // The middle of 30 days from the 2nd is the 17th.
    let want = [vec![days(10, 11)], vec![days(24, 25)]];
    let turned = [want[1].clone(), want[0].clone()];
    assert!(places == want || places == turned, "{places:?}");
}

/// `GED-059`: a timed task of four hours is split after two of them by a pause of an hour.
#[test]
fn ged059_a_timed_task_is_split_by_hours() {
    let at = |hour: u32| instant(&format!("2026-03-03T{hour:02}:00:00Z"));
    let times = |from: u32, to: u32| Timing::Times {
        start: at(from),
        end: at(to),
    };
    let timed = Task::timed(id("a"), title("a"), at(8), at(12));
    let rt = act(timed.clone(), "x", &[Key::Enter]);
    assert_eq!(split_to(&rt), (times(8, 13), vec![times(10, 11)]));
    let rt = act(timed, "x", &[Key::Right, Key::Enter]);
    assert_eq!(split_to(&rt), (times(8, 13), vec![times(11, 12)]));
}

/// `GED-051`, `GED-059`, J5.2: the join goes through the pauses and takes one out; the work behind
/// it moves back. By key and by the choice in the menu.
#[test]
fn ged059_join_goes_through_the_pauses() {
    let split = || task("a", 2, 14).pauses([days(4, 5), days(8, 9)]);
    let rt = act(split(), "j", &[Key::Enter]);
    let first = split_to(&rt);
    let rt = act(split(), "j", &[Key::Right, Key::Enter]);
    let second = split_to(&rt);
    assert_eq!(first, (days(2, 13), vec![days(7, 8)]));
    assert_eq!(second, (days(2, 13), vec![days(4, 5)]));
    let mut rt = at_rows(details(one(split())), "a");
    click(&mut rt, "plan/edit/more");
    choose_item(&mut rt, &GanttDetailMessages::default().join);
    click(&mut rt, "plan/toolbar/apply");
    assert_eq!(split_to(&rt), first);
}

/// `GED-050`, `GED-052`, `GED-055`, J5.3: the deadline starts at the last day of the task or at the
/// deadline, moves by days and weeks and is cleared; what equals the old one proposes nothing.
#[test]
fn ged052_the_deadline_moves_by_days() {
    let plain = || task("a", 2, 12);
    let due = |day| plain().deadline(march(day));
    let rt = act(plain(), "d", &[Key::Enter]);
    assert_eq!(due_to(&rt), Some(march(11)), "the last day of the task");
    let rt = act(plain(), "d", &[Key::Right, Key::Enter]);
    assert_eq!(due_to(&rt), Some(march(12)));
    let rt = act(due(20), "d", &[Key::Left, Key::Enter]);
    assert_eq!(due_to(&rt), Some(march(19)), "from the deadline");
    let weeks = [Key::PageUp, Key::PageDown].map(|key| {
        let rt = act(due(20), "d", &[key, Key::Enter]);
        due_to(&rt)
    });
    assert!(
        weeks == [Some(march(13)), Some(march(27))] || weeks == [Some(march(27)), Some(march(13))],
        "{weeks:?}"
    );
    for clear in [Key::Delete, Key::Backspace] {
        let rt = act(due(20), "d", &[clear, Key::Enter]);
        assert_eq!(due_to(&rt), None);
    }
    for steps in [
        vec![Key::Enter],
        vec![Key::Right, Key::Left, Key::Enter],
        vec![Key::Right, Key::Escape],
    ] {
        let rt = act(due(20), "d", &steps);
        assert!(proposed(&rt).is_empty(), "{steps:?}");
        assert!(!previewing(&rt), "{steps:?}");
    }
}

/// `GED-057`, J5.3: the preview of a deadline says by how many days it is missed: a task that ends
/// on the 11th misses the 9th by two.
#[test]
fn ged057_the_preview_says_by_how_many_days() {
    let rt = act(task("a", 2, 12), "d", &[Key::Left, Key::Left]);
    let words = words_of(&rt, "plan/preview");
    let texts = crate::common::texts_in(&rt, rect(&rt, "plan/preview"));
    let all = texts
        .into_iter()
        .fold(words, |all, (text, _)| all + " " + &text);
    let left = crate::common::without(&all, &["9 Mar 2026", "11 Mar 2026"]);
    assert!(crate::common::numbers(&left).contains(&2), "{all}");
}

/// `GED-057`, J5.6: moving a task past its deadline says so in the preview, and the proposal names
/// the task; a move that keeps it does not.
#[test]
fn ged057_a_move_past_the_deadline_is_said_and_named() {
    let words = |due: Option<i64>| {
        let given = due.map_or(task("a", 2, 5), |day| task("a", 2, 5).deadline(march(day)));
        let rt = act(given, "m", &[Key::Right, Key::Right]);
        let texts = crate::common::texts_in(&rt, rect(&rt, "plan/preview"));
        let said = words_of(&rt, "plan/preview");
        texts.into_iter().fold(said, |all, (text, _)| all + &text)
    };
    assert_ne!(words(Some(5)), words(None), "the preview says it");
    let given = || task("a", 2, 5).deadline(march(5));
    let rt = act(given(), "m", &[Key::Right, Key::Right, Key::Enter]);
    assert_eq!(the_proposal(&rt).breaks, ids(&["a"]));
    let rt = act(given(), "m", &[Key::Right, Key::Enter]);
    assert!(the_proposal(&rt).breaks.is_empty(), "the 5th is kept");
}

/// `GED-053`, J5.4: the constraint starts at "start no earlier" with the first day, or at the one
/// of the task; Down goes through the six kinds and none. Between start and finish it takes that
/// day of the task until a date is chosen.
#[test]
fn ged053_the_constraint_goes_through_the_kinds() {
    let plain = || task("a", 2, 12);
    let rt = act(plain(), "c", &[Key::Enter]);
    assert_eq!(
        bound_to(&rt),
        Some(Constraint {
            kind: ConstraintKind::StartNoEarlier,
            date: march(2)
        })
    );
    let mut kinds = Vec::new();
    let mut none = 0;
    for downs in 0..7 {
        let mut steps = vec![Key::Down; downs];
        steps.push(Key::Enter);
        let rt = act(plain(), "c", &steps);
        if proposed(&rt).is_empty() {
            none += 1;
            continue;
        }
        let bound = bound_to(&rt).unwrap();
        let day = if bound.kind.is_start() { 2 } else { 11 };
        assert_eq!(bound.date, march(day), "{:?}", bound.kind);
        kinds.push(bound.kind);
        // With a date that the user chose the kind changes alone.
        let mut steps = vec![Key::Right];
        steps.extend(vec![Key::Down; downs]);
        steps.push(Key::Enter);
        let rt = act(plain(), "c", &steps);
        assert_eq!(
            bound_to(&rt),
            Some(Constraint {
                kind: bound.kind,
                date: march(3)
            })
        );
    }
    assert_eq!(none, 1, "none is one of the seven");
    for kind in ConstraintKind::ALL {
        assert!(kinds.contains(&kind), "{kind:?}");
    }
}

/// `GED-053`, `GED-055`: an existing constraint moves by days and weeks and is cleared; what equals
/// the old one proposes nothing.
#[test]
fn ged053_the_date_of_a_constraint_moves_and_goes() {
    let bound = |day| Constraint {
        kind: ConstraintKind::FinishOn,
        date: march(day),
    };
    let given = || task("a", 2, 12).constraint(bound(20));
    let rt = act(given(), "c", &[Key::Right, Key::Enter]);
    assert_eq!(bound_to(&rt), Some(bound(21)));
    let weeks = [Key::PageUp, Key::PageDown].map(|key| {
        let rt = act(given(), "c", &[key, Key::Enter]);
        bound_to(&rt).unwrap().date
    });
    assert!(
        weeks == [march(13), march(27)] || weeks == [march(27), march(13)],
        "{weeks:?}"
    );
    let rt = act(given(), "c", &[Key::Delete, Key::Enter]);
    assert_eq!(bound_to(&rt), None);
    for steps in [
        vec![Key::Enter],
        vec![Key::Up, Key::Down, Key::Enter],
        vec![Key::Right, Key::Escape],
    ] {
        let rt = act(given(), "c", &steps);
        assert!(proposed(&rt).is_empty(), "{steps:?}");
    }
}

/// `GED-054`, J5.5: the tasks that keep their details, each with the reason.
#[test]
fn ged054_details_that_cannot_change_say_why() {
    let full = (0..MOST_PAUSES as i64).map(|n| days(3 + 2 * n, 4 + 2 * n));
    let given = || {
        let mut given = details(plan(
            vec![
                Task::group(id("sum"), title("sum")),
                task("part", 2, 12).parent(id("sum")),
                task("locked", 2, 12).pauses([days(5, 6)]),
                task("waits", 2, 12).pauses([days(5, 6)]),
                Task::group(id("open"), title("open")),
                task("short", 2, 3),
                task("whole", 2, 12),
                task("full", 2, 300).pauses(full.clone()),
            ],
            vec![],
        ));
        given.locked = ids(&["locked"]);
        given.pending = ids(&["waits"]);
        given
    };
    let cases = [
        ("sum", "xjdc", "[[no_summary]]"),
        ("locked", "xjdc", "[[no_locked]]"),
        ("waits", "xjdc", "[[no_waiting]]"),
        ("open", "x", "[[no_dates]]"),
        ("short", "x", "[[no_split]]"),
        ("whole", "j", "[[no_pauses]]"),
        ("full", "x", "[[many_pauses]]"),
    ];
    for (name, signs, why) in cases {
        for sign in signs.chars() {
            let mut rt = at_rows(given(), name);
            letter(&mut rt, &sign.to_string());
            keys(&mut rt, &[Key::Enter]);
            assert!(says(&mut rt, why), "{sign} on {name}: {why}");
            assert!(proposed(&rt).is_empty(), "{sign} on {name}");
        }
    }
    let mut rt = open(given(), WIDE);
    let group = TaskGroup::new(id("team"), "Team", ids(&["whole"]));
    rt.state.gantt.set_groups(vec![group]).unwrap();
    choose(&mut rt, "team");
    crate::common::focus(&mut rt, GRID);
    letter(&mut rt, "d");
    assert!(says(&mut rt, "[[no_group]]"));
    press(&mut rt, Key::Enter);
    assert!(proposed(&rt).is_empty());
}

/// `GED-058`, `GED-022`, J5.7: a new plan with another time, other pauses, another deadline or
/// another constraint clears the preview that started from it.
#[test]
fn ged058_a_new_plan_clears_the_preview_of_a_detail() {
    let base = || {
        task("a", 2, 12)
            .pauses([days(5, 6)])
            .deadline(march(20))
            .constraint(Constraint {
                kind: ConstraintKind::StartOn,
                date: march(2),
            })
    };
    let changed = [
        ("x", task("a", 2, 12).pauses([days(7, 8)])),
        ("j", task("a", 2, 12).pauses([days(7, 8)])),
        ("x", task("a", 3, 13).pauses([days(6, 7)])),
        ("d", base().deadline(march(21))),
        (
            "c",
            base().constraint(Constraint {
                kind: ConstraintKind::StartOn,
                date: march(3),
            }),
        ),
    ];
    for (sign, next) in changed {
        let mut rt = act(base(), sign, &[]);
        assert!(previewing(&rt), "{sign}");
        rt.state.gantt.set_plan(one(next));
        settle(&mut rt);
        assert!(!previewing(&rt), "{sign}");
        press(&mut rt, Key::Enter);
        assert!(proposed(&rt).is_empty(), "{sign}");
    }
}

/// `GED-020`, `GED-052`, `GED-053`, `GED-059`: the details work by buttons alone.
#[test]
fn ged020_details_work_by_buttons() {
    let words = GanttDetailMessages::default();
    let with = |label: &str, buttons: &[&str]| {
        let mut rt = at_rows(details(one(task("a", 2, 12).deadline(march(20)))), "a");
        click(&mut rt, "plan/edit/more");
        choose_item(&mut rt, label);
        for button in buttons {
            click(&mut rt, &format!("plan/toolbar/{button}"));
        }
        click(&mut rt, "plan/toolbar/apply");
        rt
    };
    let rt = with(&words.split, &["more", "longer", "longer", "shorter"]);
    assert_eq!(split_to(&rt), (days(2, 14), vec![days(8, 10)]));
    let rt = with(&words.set_deadline, &["more", "more", "less"]);
    assert_eq!(due_to(&rt), Some(march(21)));
    let rt = with(&words.set_deadline, &["clear"]);
    assert_eq!(due_to(&rt), None);
    let rt = with(&words.set_constraint, &["more"]);
    let bound = bound_to(&rt).unwrap();
    assert_eq!(bound.date, march(3));
}

/// `GED-060`: without a current task the view says that one must be chosen; with one it offers the
/// actions; during an action the steps, applying and cancelling. The plan stays where it is.
#[test]
fn ged060_the_line_of_actions_follows_the_state() {
    let mut rt = open(details(Plan::default()), WIDE);
    assert!(there(&rt, "plan/edit/choose"));
    assert!(!there(&rt, "plan/edit/item/move"));
    rt.state.gantt.set_plan(one(task("a", 2, 12)));
    choose(&mut rt, "a");
    let place = rect(&rt, "plan/axis");
    let items = ["move", "progress", "link"];
    for item in items {
        assert!(there(&rt, &format!("plan/edit/item/{item}")), "{item}");
    }
    assert!(there(&rt, "plan/edit/more"));
    for item in ["new", "rename"] {
        let key = format!("plan/edit/item/{item}");
        assert!(!there(&rt, &key), "{item} needs the switch for the tree");
    }
    assert!(!there(&rt, "plan/edit/choose"));
    assert!(!there(&rt, "plan/toolbar/apply"));
    click(&mut rt, "plan/edit/item/move");
    for item in ["less", "more", "apply", "cancel"] {
        assert!(there(&rt, &format!("plan/toolbar/{item}")), "{item}");
    }
    assert_eq!(rect(&rt, "plan/axis"), place, "the plan does not move");
    let fill = |key: &str| {
        let all = rt.elements();
        let found = all.iter().find(|one| one.key.as_deref() == Some(key));
        format!("{:?}", found.unwrap().effective_fill)
    };
    let (apply, cancel) = (fill("plan/toolbar/apply"), fill("plan/toolbar/cancel"));
    assert_ne!(apply, cancel, "only applying stands out");
    assert_eq!(fill("plan/toolbar/less"), cancel);
    click(&mut rt, "plan/toolbar/more");
    click(&mut rt, "plan/toolbar/cancel");
    assert!(!previewing(&rt) && proposed(&rt).is_empty());
    assert!(there(&rt, "plan/edit/item/move"));
}

/// `GED-060`, `GED-084`: where tasks can be created, a new one is offered also without a current
/// task, and renaming with one.
#[test]
fn ged060_new_tasks_are_offered_where_they_can_be_created() {
    let mut given = editing(Plan::default());
    given.structure = true;
    let mut rt = open(given, WIDE);
    assert!(there(&rt, "plan/edit/item/new"));
    rt.state.gantt.set_plan(one(task("a", 2, 12)));
    choose(&mut rt, "a");
    for item in ["new", "rename", "move", "progress", "link"] {
        assert!(there(&rt, &format!("plan/edit/item/{item}")), "{item}");
    }
}

/// `GED-061`: at 360 points the actions stand below the plan, on a desk they do not.
#[test]
fn ged061_in_a_narrow_view_the_actions_stand_below() {
    for (size, below) in [(WIDE, false), ((360.0, 700.0), true)] {
        let mut rt = open(details(one(task("a", 2, 12))), size);
        choose(&mut rt, "a");
        let (button, axis) = (rect(&rt, "plan/edit/more"), rect(&rt, "plan/axis"));
        let under = button[1] >= axis[1] + axis[3] - 1.0;
        assert_eq!(under, below, "{button:?} and {axis:?}");
    }
}

/// `GED-060`: the menu of the other actions shows the keys that start them.
#[test]
fn ged060_the_menu_shows_the_keys() {
    let mut rt = at_rows(details(one(task("a", 2, 12).pauses([days(5, 6)]))), "a");
    click(&mut rt, "plan/edit/more");
    let words = GanttDetailMessages::default();
    for (label, key) in [
        (&words.split, "X"),
        (&words.join, "J"),
        (&words.set_deadline, "D"),
        (&words.set_constraint, "C"),
    ] {
        let all = rt.elements();
        let item = all.iter().find(|one| {
            let name = one.accessible_name.as_deref().unwrap_or("");
            one.role.starts_with("menuitem") && name.starts_with(label.as_str())
        });
        let place = item.unwrap_or_else(|| panic!("no {label}")).rect;
        let texts = crate::common::texts_in(&rt, place);
        let shown = texts
            .iter()
            .flat_map(|(text, _)| text.split(|sign: char| !sign.is_alphanumeric()))
            .any(|part| part.eq_ignore_ascii_case(key));
        assert!(shown, "{key} beside {label}: {texts:?}");
    }
}
