//! Tests of deadlines, constraints, pauses, outline numbers and groups.

use super::*;
use crate::model::plot::{PaintRole, Primitive, Span};
use crate::model::time::{DAY_MS, WorkCalendar, Zone};

const HOUR_MS: i64 = 3_600_000;

fn id(text: &str) -> Id {
    Id::new(text)
}

/// A day of March 2026; the 2nd is a Monday.
fn march(day: i8) -> Date {
    Date::new(2026, 3, day).unwrap()
}

fn days(from: i8, to: i8) -> Timing {
    Timing::Days {
        start: march(from),
        end: march(to),
    }
}

fn task(name: &str, from: i8, to: i8) -> Task {
    Task::days(id(name), name, march(from), march(to))
}

fn one(task: Task) -> Plan {
    Plan::new(vec![task], Vec::new()).unwrap()
}

fn shown(task: &Task) -> Scheduled {
    one(task.clone()).schedule(&Zone::utc())[0]
}

fn parts(whole: Timing, pauses: &[Timing]) -> Parts {
    Parts {
        timing: whole,
        pauses: pauses.to_vec(),
    }
}

#[test]
fn gnt070_an_outline_number_tells_the_place_in_the_tree() {
    let tasks = vec![
        Task::group(id("a"), "A"),
        task("a1", 2, 3).parent(id("a")),
        Task::group(id("a2"), "A2").parent(id("a")),
        task("deep", 2, 3).parent(id("a2")),
        task("b", 2, 3),
    ];
    let plan = Plan::new(tasks, Vec::new()).unwrap();
    let all: Vec<String> = (0..5).map(|at| plan.outline(at)).collect();
    assert_eq!(all, ["1", "1.1", "1.2", "1.2.1", "2"]);
    assert_eq!(plan.outline(99), "");
}

#[test]
fn gnt070_an_outline_number_of_a_very_deep_task_stays_short() {
    let name = |at: usize| format!("t{at}");
    let mut tasks = vec![Task::group(id("t0"), "")];
    tasks.extend((1..50_000).map(|at| Task::group(id(&name(at)), "").parent(id(&name(at - 1)))));
    let plan = Plan::new(tasks, Vec::new()).unwrap();
    let last = plan.outline(49_999);
    assert!(last.starts_with("….1.1"), "{last}");
    assert!(last.len() < 40);
}

#[test]
fn gnt072_a_deadline_counts_the_days_after_it() {
    // From Monday to Friday the 6th.
    let shown = shown(&task("a", 2, 7));
    assert_eq!(days_late(&shown, march(6)), Some(0));
    assert_eq!(days_late(&shown, march(4)), Some(2));
    assert_eq!(days_late(&shown, march(9)), Some(-3));
    let milestone = one(Task::milestone(id("m"), "", march(7))).schedule(&Zone::utc())[0];
    assert_eq!(days_late(&milestone, march(7)), Some(0));
    let undated = one(Task::group(id("g"), "")).schedule(&Zone::utc())[0];
    assert_eq!(days_late(&undated, march(7)), None);
}

#[test]
fn gnt072_a_constraint_is_kept_or_not() {
    // From Tuesday the 3rd to Friday the 6th.
    let shown = shown(&task("a", 3, 7));
    let kept = |kind, day| {
        let constraint = Constraint {
            kind,
            date: march(day),
        };
        constraint.holds(&shown).unwrap()
    };
    let cases = [
        (ConstraintKind::StartNoEarlier, [true, true, false], 3),
        (ConstraintKind::StartNoLater, [false, true, true], 3),
        (ConstraintKind::StartOn, [false, true, false], 3),
        (ConstraintKind::FinishNoEarlier, [true, true, false], 6),
        (ConstraintKind::FinishNoLater, [false, true, true], 6),
        (ConstraintKind::FinishOn, [false, true, false], 6),
    ];
    for (kind, expected, day) in cases {
        let found = [day - 1, day, day + 1].map(|day| kept(kind, day));
        assert_eq!(found, expected, "{kind:?}");
    }
}

#[test]
fn gnt074_pauses_lie_within_the_task_and_apart() {
    let check = |pauses: Vec<Timing>| {
        let split = task("a", 2, 14).pauses(pauses);
        Plan::new(vec![split], Vec::new()).map(|_| ())
    };
    let bad = Err(ModelError::InvalidInterval { index: 0 });
    assert_eq!(check(vec![days(4, 5), days(9, 11)]), Ok(()));
    for pauses in [
        vec![days(2, 4)],
        vec![days(12, 14)],
        vec![days(12, 16)],
        vec![days(4, 6), days(6, 8)],
        vec![days(9, 11), days(4, 5)],
        vec![days(5, 5)],
        vec![Timing::Times {
            start: Instant::from_millis(0).unwrap(),
            end: Instant::from_millis(1).unwrap(),
        }],
    ] {
        assert_eq!(check(pauses.clone()), bad, "{pauses:?}");
    }
    let milestone = Task::milestone(id("m"), "", march(4)).pauses([days(4, 5)]);
    assert_eq!(Plan::new(vec![milestone], Vec::new()).map(|_| ()), bad);
    let many = (0..101).map(|_| days(4, 5)).collect();
    let limit = Err(ModelError::LimitExceeded {
        limit: "task_pauses",
    });
    assert_eq!(check(many), limit);
}

#[test]
fn ged051_a_split_moves_the_rest_and_a_join_brings_it_back() {
    let whole = parts(days(2, 7), &[]);
    let once = whole.split(2 * DAY_MS, 3 * DAY_MS).unwrap();
    assert_eq!(once, parts(days(2, 10), &[days(4, 7)]));
    // Behind the first pause, and before it.
    let behind = once.split(3 * DAY_MS, DAY_MS).unwrap();
    assert_eq!(behind, parts(days(2, 11), &[days(4, 7), days(8, 9)]));
    let before = once.split(DAY_MS, DAY_MS).unwrap();
    assert_eq!(before, parts(days(2, 11), &[days(3, 4), days(5, 8)]));
    // At the same place the pause gets longer.
    let longer = once.split(2 * DAY_MS, DAY_MS).unwrap();
    assert_eq!(longer, parts(days(2, 11), &[days(4, 8)]));
    assert_eq!(behind.join(0).unwrap(), parts(days(2, 8), &[days(5, 6)]));
    assert_eq!(once.join(0).unwrap(), whole);
    assert_eq!(once.join(1), None);
    for (work, pause) in [(0, 1), (5, 1), (9, 1), (2, 0), (2, -1)] {
        assert_eq!(whole.split(work * DAY_MS, pause * DAY_MS), None);
    }
    assert_eq!(whole.split(HOUR_MS, DAY_MS), None);
}

#[test]
fn ged051_every_split_gives_a_valid_task_with_the_same_work() {
    // Deterministic pseudo-random places.
    let mut seed = 7_u64;
    let mut next = |below: i64| {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        i64::try_from(seed >> 40).unwrap() % below
    };
    let start = Instant::from_millis(1_772_000_000_000).unwrap();
    let end = Instant::from_millis(start.millis() + 40 * HOUR_MS).unwrap();
    let mut now = parts(Timing::Times { start, end }, &[]);
    for _ in 0..60 {
        let work = (1 + next(39)) * HOUR_MS;
        let after = now.split(work, (1 + next(5)) * HOUR_MS).unwrap();
        assert_eq!(after.worked_ms(), 40 * HOUR_MS);
        let Timing::Times { start, end } = after.timing else {
            panic!("another kind")
        };
        let task = Task::timed(id("a"), "", start, end).pauses(after.pauses.clone());
        assert!(Plan::new(vec![task], Vec::new()).is_ok(), "{after:?}");
        now = after;
    }
    while !now.pauses.is_empty() {
        now = now.join(now.pauses.len() / 2).unwrap();
    }
    assert_eq!(now, parts(Timing::Times { start, end }, &[]));
}

#[test]
fn ged003_a_moved_task_takes_its_pauses_along_and_a_resized_one_leaves_them() {
    let plan = one(task("a", 2, 14).pauses([days(4, 6), days(9, 11)]));
    let change = |after| PlanChange::Time {
        task: id("a"),
        before: days(2, 14),
        after,
    };
    let pauses = |plan: &Plan| plan.tasks()[0].paused().to_vec();
    let moved = plan.applied(&change(days(3, 15))).unwrap();
    assert_eq!(pauses(&moved), [days(5, 7), days(10, 12)]);
    let back = moved.applied(&change(days(3, 15)).inverse()).unwrap();
    assert_eq!(back.tasks(), plan.tasks());
    let longer = plan.applied(&change(days(2, 20))).unwrap();
    assert_eq!(pauses(&longer), pauses(&plan));
    // A host's own change that cuts through a pause is an error, never a lost pause.
    let cut = plan.applied(&change(days(2, 10)));
    assert_eq!(cut.unwrap_err(), ModelError::InvalidInterval { index: 0 });
}

#[test]
fn ged004_the_ends_of_a_split_task_stop_before_its_pauses() {
    let task = task("a", 2, 14).pauses([days(4, 6), days(9, 11)]);
    let by = |part, days: i64| task.shifted(part, (days * DAY_MS, DAY_MS), &Zone::utc());
    assert_eq!(by(Part::Start, 8), Some(days(3, 14)));
    assert_eq!(by(Part::End, -9), Some(days(2, 12)));
    assert_eq!(by(Part::End, 2), Some(days(2, 16)));
    assert_eq!(by(Part::Move, 2), Some(days(4, 16)));
    assert_eq!(by(Part::Move, 0), None);
}

#[test]
fn gnt005_pauses_are_no_work() {
    // Five days with one of work half done, beside two days of finished work.
    let group = Task::group(id("g"), "");
    let split = task("a", 2, 7).pauses([days(3, 6)]).parent(id("g"));
    let other = task("b", 2, 4).progress(1.0).parent(id("g"));
    let plan = Plan::new(vec![group, split, other], Vec::new()).unwrap();
    let progress = plan.schedule(&Zone::utc())[0].progress;
    assert!((progress - 0.5).abs() < 1e-9, "{progress}");
}

#[test]
fn plv006_a_pause_loads_nothing_and_the_rest_adds_up() {
    let resource = Resource::new(id("mira"), "Mira", 480);
    let load = |assignment| {
        // Two weeks, without the days from the 5th to the 10th.
        let plan = one(task("a", 2, 14).pauses([days(5, 11)]));
        let plan = plan
            .with_resources(vec![resource.clone()], vec![assignment])
            .unwrap();
        let loads = Loads::new(&plan, &Zone::utc(), &WorkCalendar::default());
        (2..14)
            .map(|day| {
                let day = march(day).day_number();
                loads.bucket(&plan, 0, day, day + 1).load
            })
            .collect::<Vec<i64>>()
    };
    let work = load(Assignment::work(id("w"), id("a"), id("mira"), 600));
    // Six working days: Monday to Wednesday and Wednesday to Friday.
    let day = 100_000;
    assert_eq!(work, [day, day, day, 0, 0, 0, 0, 0, 0, day, day, day]);
    let share = load(Assignment::share(id("s"), id("a"), id("mira"), 500));
    assert_eq!(share.iter().filter(|&&l| l == 240_000).count(), 6);
    assert_eq!(share.iter().sum::<i64>(), 6 * 240_000);
}

#[test]
fn ged050_the_new_changes_have_an_inverse_and_apply() {
    let plan = one(task("a", 2, 7));
    let whole = parts(days(2, 7), &[]);
    let rule = Constraint {
        kind: ConstraintKind::FinishNoLater,
        date: march(5),
    };
    let changes = [
        PlanChange::Pauses {
            task: id("a"),
            before: whole.clone(),
            after: whole.split(DAY_MS, DAY_MS).unwrap(),
        },
        PlanChange::Deadline {
            task: id("a"),
            before: None,
            after: Some(march(5)),
        },
        PlanChange::Constraint {
            task: id("a"),
            before: None,
            after: Some(rule),
        },
    ];
    for change in changes {
        let after = plan.applied(&change).unwrap();
        assert_ne!(after.tasks(), plan.tasks());
        assert_eq!(change.tasks(), [&id("a")]);
        let back = after.applied(&change.inverse()).unwrap();
        assert_eq!(back.tasks(), plan.tasks());
    }
}

#[test]
fn ged057_a_change_tells_which_deadlines_and_constraints_it_breaks() {
    let rule = Constraint {
        kind: ConstraintKind::StartNoLater,
        date: march(3),
    };
    let tasks = vec![
        Task::group(id("g"), "").deadline(march(9)),
        task("a", 2, 7).constraint(rule).parent(id("g")),
        // Late all along, but not touched.
        task("b", 2, 7).deadline(march(3)),
    ];
    let plan = Plan::new(tasks, Vec::new()).unwrap();
    let to = |from, to| PlanChange::Time {
        task: id("a"),
        before: days(2, 7),
        after: days(from, to),
    };
    let zone = Zone::utc();
    assert!(plan.broken_by(&zone, &to(3, 8)).is_empty());
    assert_eq!(plan.broken_by(&zone, &to(4, 9)), [id("a")]);
    assert_eq!(plan.broken_by(&zone, &to(6, 11)), [id("a"), id("g")]);
}

#[test]
fn gnt073_groups_take_the_place_of_the_tree() {
    let tasks = vec![
        Task::group(id("p"), "Phase"),
        task("a", 2, 4).parent(id("p")),
        task("b", 4, 7).parent(id("p")),
        task("c", 9, 11),
    ];
    let link = |name: &str, from: &str, to: &str| Dependency::new(id(name), id(from), id(to));
    let links = vec![link("1", "a", "b"), link("2", "p", "c")];
    let plan = Plan::new(tasks, links).unwrap();
    let group =
        |name: &str, tasks: &[&str]| TaskGroup::new(id(name), name, tasks.iter().map(|t| id(t)));
    let shown = plan
        .grouped(&[
            group("red", &["c", "a", "gone", "p"]),
            group("empty", &["gone"]),
        ])
        .unwrap();
    let order: Vec<&str> = shown.tasks().iter().map(|t| t.id().as_str()).collect();
    assert_eq!(order, ["red", "c", "a", "b"]);
    assert_eq!(shown.children_of(0), [1, 2]);
    assert_eq!(shown.parent_of(3), None);
    // The dependency of the phase has no end here.
    assert_eq!(shown.dependencies().len(), 1);
    let twice = |groups: &[TaskGroup]| plan.grouped(groups).unwrap_err();
    let duplicate = |name: &str| ModelError::DuplicateId { id: id(name) };
    assert_eq!(twice(&[group("p", &["a"])]), duplicate("p"));
    let both = [group("x", &["a"]), group("y", &["a"])];
    assert_eq!(twice(&both), duplicate("a"));
    let same = [group("x", &["a"]), group("x", &["b"])];
    assert_eq!(twice(&same), duplicate("x"));
}

#[test]
fn gnt072_marks_stand_at_the_ends_of_days_and_turn_critical() {
    let rule = Constraint {
        kind: ConstraintKind::StartNoLater,
        date: march(3),
    };
    let late = task("a", 4, 7).deadline(march(5)).constraint(rule);
    let kept = task("b", 2, 4).deadline(march(5));
    let plan = Plan::new(vec![late, kept], Vec::new()).unwrap();
    let schedule = plan.schedule(&Zone::utc());
    let frame = Frame {
        left_ms: (march(2).day_number() * DAY_MS) as f64,
        ms_per_point: DAY_MS as f64 / 10.0,
        width: 200.0,
        height: 60.0,
        top: 0.0,
        row_height: 30.0,
        bar_height: 16.0,
    };
    let marks = detail_marks(&plan, &schedule, &[0, 1], &frame);
    let poles: Vec<(f32, PaintRole)> = marks
        .iter()
        .filter_map(|m| match m {
            Primitive::Segment { from, role, .. } => Some((from[0], *role)),
            _ => None,
        })
        .collect();
    // Friday the 6th begins four days after Monday the 2nd.
    let expected = [(40.0, PaintRole::Critical), (40.0, PaintRole::Summary)];
    assert_eq!(poles, expected);
}

#[test]
fn gnt074_the_finished_part_fills_the_pieces_in_order() {
    let plan = one(task("a", 2, 12).pauses([days(4, 8)]).progress(0.5));
    let zone = Zone::utc();
    let frame = Frame {
        left_ms: (march(2).day_number() * DAY_MS) as f64,
        ms_per_point: DAY_MS as f64 / 10.0,
        width: 300.0,
        height: 30.0,
        top: 0.0,
        row_height: 30.0,
        bar_height: 16.0,
    };
    let pauses = plan.pauses(&zone);
    let start_ms = march(4).day_number() * DAY_MS;
    let expected = Span {
        start_ms,
        end_ms: start_ms + 4 * DAY_MS,
    };
    assert_eq!(pauses[0], [expected]);
    let pending = std::collections::BTreeSet::new();
    let look = Look {
        grid: crate::model::time::Unit::Week,
        first_day: 0,
        calendar: None,
        today: None,
        current: None,
        pending: &pending,
        critical: None,
        latest: &[],
        planned: &[],
        pauses: &pauses,
    };
    let schedule = plan.schedule(&zone);
    let shapes = draw(&plan, &schedule, &[0], &[Some(0)], &frame, &look);
    let rects = |wanted: PaintRole| -> Vec<[f32; 2]> {
        let of = |shape: &Primitive| match shape {
            Primitive::Rect { rect, role } if *role == wanted => Some([rect[0], rect[2]]),
            _ => None,
        };
        shapes.iter().filter_map(of).collect()
    };
    assert_eq!(rects(PaintRole::Task), [[0.0, 20.0], [60.0, 40.0]]);
    // 30 of 60 points: the first piece is full, a quarter of the second one.
    assert_eq!(rects(PaintRole::Open), [[70.5, 28.5]]);
}
