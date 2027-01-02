//! `gantt-view@v2`: the model of a plan, its calendar, its baseline and its details.

use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::plan::{
    Assignment, Baseline, Constraint, ConstraintKind, Dependency, DependencyKind, Kind, Loads,
    MOST_PAUSES, MOST_PLANNED, Plan, Planned, Resource, Scheduled, Task, Timing, days_late,
    deviation, is_off,
};
use rune_kit_extended::model::time::{
    DAY_MS, Date, Unit, Weekday, WorkCalendar, Zone, ticks, ticks_from,
};

use crate::common::{HOUR_MS, at, berlin, id, ids, instant, link, march, plan, task, week};

fn days(from: i64, to: i64) -> Timing {
    Timing::Days {
        start: march(from),
        end: march(to),
    }
}

fn shown(plan: &Plan, name: &str) -> Scheduled {
    shown_in(plan, name, &Zone::utc())
}

fn shown_in(plan: &Plan, name: &str, zone: &Zone) -> Scheduled {
    plan.schedule(zone)[plan.position(&id(name)).unwrap()]
}

fn span(plan: &Plan, name: &str) -> [i64; 2] {
    let span = shown(plan, name).span.unwrap();
    [span.start_ms, span.end_ms]
}

fn refused(tasks: Vec<Task>, dependencies: Vec<Dependency>) -> ModelError {
    Plan::new(tasks, dependencies).unwrap_err()
}

/// The faults in the order of `errors`, each with tasks of its own.
fn faults() -> Vec<(&'static str, Vec<Task>, Vec<Dependency>)> {
    let many = (0..101).map(|n| days(3 + 2 * n, 4 + 2 * n));
    vec![
        (
            "duplicate_id",
            vec![task("twice", 2, 3), task("twice", 4, 5)],
            vec![],
        ),
        (
            "unknown_id",
            vec![task("orphan", 2, 3).parent(id("nobody"))],
            vec![],
        ),
        ("invalid_interval", vec![task("back", 5, 3)], vec![]),
        (
            "invalid_domain",
            vec![task("over", 2, 3).progress(1.5)],
            vec![],
        ),
        (
            "limit_exceeded",
            vec![task("many", 2, 300).pauses(many)],
            vec![],
        ),
        (
            "invalid_interval",
            vec![task("cut", 2, 9).pauses([days(4, 6), days(5, 7)])],
            vec![],
        ),
        (
            "dependency_cycle",
            vec![
                task("egg", 2, 3).parent(id("hen")),
                task("hen", 2, 3).parent(id("egg")),
            ],
            vec![],
        ),
        (
            "duplicate_id",
            vec![task("p", 2, 3), task("q", 4, 5)],
            vec![link("same", "p", "q"), link("same", "p", "q")],
        ),
        ("unknown_id", vec![], vec![link("loose", "p", "nobody")]),
        (
            "invalid_lag",
            vec![task("r", 2, 3), task("s", 4, 5)],
            vec![link("late", "r", "s").lag_minutes(3_650 * 1_440 + 1)],
        ),
        (
            "dependency_cycle",
            vec![task("x", 2, 3), task("y", 4, 5)],
            vec![link("xy", "x", "y"), link("yx", "y", "x")],
        ),
    ]
}

/// `GNT-001`, J5.1: a plan with every fault reports the first one; each fault that is taken away
/// brings the next of `errors` to the front, and without faults there is a plan.
#[test]
fn gnt001_the_first_error_in_the_order_of_the_contract_is_returned() {
    let all = faults();
    for first in 0..=all.len() {
        // The tasks of faults in dependencies stay, because later dependencies name them.
        let left = &all[first..];
        let mut tasks: Vec<Task> = vec![task("p", 2, 3), task("fine", 2, 3)];
        tasks.extend(left.iter().flat_map(|(_, tasks, _)| tasks.clone()));
        // Two faults may bring the task `p`; only the first fault of all is about doubled tasks.
        let mut known: Vec<Id> = Vec::new();
        tasks.retain(|one| {
            let new = !known.contains(one.id()) || one.id() == &id("twice");
            known.push(one.id().clone());
            new
        });
        let links = left
            .iter()
            .flat_map(|(_, _, links)| links.clone())
            .collect();
        let result = Plan::new(tasks, links);
        match left.first() {
            Some((code, _, _)) => {
                assert_eq!(result.unwrap_err().code(), *code, "fault {first}");
            }
            None => assert_eq!(result.unwrap().tasks().len(), 2),
        }
    }
}

/// `GNT-001`, J5.1: the errors name the identity or the position of what is wrong.
#[test]
fn gnt001_an_error_names_the_identity_or_the_position() {
    let twice = refused(vec![task("a", 2, 3), task("a", 2, 3)], vec![]);
    assert!(matches!(twice, ModelError::DuplicateId { id: name } if name == id("a")));
    let orphan = refused(vec![task("a", 2, 3).parent(id("gone"))], vec![]);
    assert!(matches!(orphan, ModelError::UnknownId { id: name } if name == id("gone")));
    let back = refused(vec![task("a", 2, 3), task("b", 5, 3)], vec![]);
    assert!(matches!(back, ModelError::InvalidInterval { index: 1 }));
    let over = refused(
        vec![task("a", 2, 3), task("b", 2, 3).progress(1.01)],
        vec![],
    );
    assert!(matches!(over, ModelError::InvalidProgress { index: 1 }));
    let nan = refused(vec![task("a", 2, 3).progress(f64::NAN)], vec![]);
    assert!(matches!(nan, ModelError::NonFinite { index: 0 }));
    let both = vec![task("a", 2, 3), task("b", 4, 5)];
    let lag = link("two", "a", "b").lag_minutes(-3_650 * 1_440 - 1);
    let lag = refused(both, vec![link("one", "a", "b"), lag]);
    assert!(matches!(lag, ModelError::InvalidLag { index: 1 }));
}

/// `GNT-002`, J1.1: a task holds what the host gave, and its end is not part of it: a task of 2 up
/// to 5 March has the fourth as its last day.
#[test]
fn gnt002_a_task_keeps_its_parts_and_excludes_its_end() {
    let child = task("child", 2, 5).parent(id("top")).progress(1.0);
    assert_eq!(child.id(), &id("child"));
    assert_eq!(child.title(), "child-work");
    assert_eq!(child.parent_id(), Some(&id("top")));
    assert!((child.done() - 1.0).abs() < 1e-9);
    assert!(child.timing() == Some(days(2, 5)));
    let none = Task::group(id("top"), "Top").progress(0.0);
    assert!(none.timing().is_none());
    let plan = plan(vec![none, child], vec![]);
    assert_eq!(span(&plan, "child"), [at(2), at(5)]);
    assert_eq!(
        shown(&plan, "child").last_day(),
        Some(march(4).day_number())
    );
}

/// `GNT-002`: a task without children and without a time is not scheduled.
#[test]
fn gnt002_a_task_without_a_time_has_no_span() {
    let plan = plan(vec![Task::group(id("idea"), "Idea")], vec![]);
    let idea = shown(&plan, "idea");
    assert!(idea.kind == Kind::Unscheduled);
    assert!(idea.span.is_none());
}

/// `GNT-003`: a milestone ends where it starts; any other task that does so is refused.
#[test]
fn gnt003_only_a_milestone_has_no_length() {
    let noon = instant("2026-03-04T12:00:00Z");
    let plan = plan(
        vec![
            Task::milestone(id("day"), "Day", march(3)),
            Task::timed_milestone(id("hour"), "Hour", noon),
        ],
        vec![],
    );
    assert_eq!(span(&plan, "day"), [at(3), at(3)]);
    assert_eq!(span(&plan, "hour"), [at(4) + 12 * HOUR_MS; 2]);
    assert!(shown(&plan, "day").kind == Kind::Milestone);
    assert!(shown(&plan, "hour").kind == Kind::Milestone);
    let empty = [
        task("a", 3, 3),
        task("a", 4, 3),
        Task::timed(id("a"), "A", noon, noon),
    ];
    for one in empty {
        assert_eq!(refused(vec![one], vec![]).code(), "invalid_interval");
    }
}

/// `GNT-004`, J1.1: a summary spans its descendants at every depth; its own dates do not count, and
/// neither does its mark as a milestone.
#[test]
fn gnt004_a_summary_spans_its_descendants_and_not_its_own_time() {
    let plan = plan(
        vec![
            task("top", 1, 30),
            Task::milestone(id("phase"), "Phase", march(25)).parent(id("top")),
            task("early", 3, 5).parent(id("phase")),
            task("late", 9, 12).parent(id("phase")),
            task("other", 6, 8).parent(id("top")),
        ],
        vec![],
    );
    // phase: 3 to 12; top: the phase and 6 to 8, so 3 to 12 too.
    for name in ["phase", "top"] {
        assert_eq!(span(&plan, name), [at(3), at(12)], "{name}");
        assert!(shown(&plan, name).kind == Kind::Summary, "{name}");
    }
}

/// `GNT-005`, J1.1: 3 days done and 1 day open below one phase are three quarters. The phase above
/// weighs the tasks without children, not its two parts: (3 + 0 + 4) of 8 days.
#[test]
fn gnt005_progress_of_a_summary_is_weighted_by_duration() {
    let plan = plan(
        vec![
            Task::group(id("top"), "Top").progress(0.2),
            Task::group(id("phase"), "Phase").parent(id("top")),
            task("done", 2, 5).parent(id("phase")).progress(1.0),
            task("open", 5, 6).parent(id("phase")),
            task("other", 2, 6).parent(id("top")).progress(1.0),
        ],
        vec![],
    );
    assert!((shown(&plan, "phase").progress - 0.75).abs() < 1e-9);
    assert!((shown(&plan, "top").progress - 7.0 / 8.0).abs() < 1e-9);
}

/// `GNT-005`: without any duration the plain mean counts; beside a task with a duration a milestone
/// weighs nothing.
#[test]
fn gnt005_milestones_count_only_where_nothing_has_a_duration() {
    let stone = |name: &str, top: &str| Task::milestone(id(name), name, march(4)).parent(id(top));
    let plan = plan(
        vec![
            Task::group(id("stones"), "Stones"),
            stone("s1", "stones").progress(1.0),
            stone("s2", "stones"),
            stone("s3", "stones"),
            stone("s4", "stones"),
            Task::group(id("mixed"), "Mixed"),
            stone("s5", "mixed").progress(1.0),
            task("open", 2, 4).parent(id("mixed")),
        ],
        vec![],
    );
    assert!((shown(&plan, "stones").progress - 0.25).abs() < 1e-9);
    assert!(shown(&plan, "mixed").progress.abs() < 1e-9);
}

/// `GNT-005`: on the day of the clock change, 29 March in Berlin, a task of days still counts 24
/// hours, while a timed task from midnight to midnight lasted 23. Done of both: 24 of 47.
#[test]
fn gnt005_days_count_24_hours_and_timed_tasks_the_elapsed_time() {
    let plan = plan(
        vec![
            Task::group(id("top"), "Top"),
            task("day", 29, 30).parent(id("top")).progress(1.0),
            Task::timed(
                id("timed"),
                "Timed",
                instant("2026-03-28T23:00:00Z"),
                instant("2026-03-29T22:00:00Z"),
            )
            .parent(id("top")),
        ],
        vec![],
    );
    let top = shown_in(&plan, "top", &berlin());
    assert!(
        (top.progress - 24.0 / 47.0).abs() < 1e-9,
        "{}",
        top.progress
    );
}

/// `GNT-006`: four types and a lag of up to 3,650 days either way; one minute more is refused.
#[test]
fn gnt006_dependencies_have_four_types_and_a_bounded_lag() {
    let two = || vec![task("a", 2, 3), task("b", 4, 5)];
    let usual = link("l", "a", "b");
    assert!(usual.dependency_kind() == DependencyKind::FinishToStart);
    assert_eq!(usual.lag(), 0);
    let most = 3_650 * 24 * 60;
    for kind in [
        DependencyKind::FinishToStart,
        DependencyKind::StartToStart,
        DependencyKind::FinishToFinish,
        DependencyKind::StartToFinish,
    ] {
        for lag in [most, -most] {
            let plan = plan(two(), vec![link("l", "a", "b").kind(kind).lag_minutes(lag)]);
            assert!(plan.dependencies()[0].dependency_kind() == kind);
            assert_eq!(plan.dependencies()[0].lag(), lag);
        }
        for lag in [most + 1, -most - 1] {
            let bad = link("l", "a", "b").kind(kind).lag_minutes(lag);
            assert_eq!(refused(two(), vec![bad]).code(), "invalid_lag");
        }
    }
}

fn sorted(mut all: Vec<Id>) -> Vec<Id> {
    all.sort_by(|a, b| a.as_str().cmp(b.as_str()));
    all
}

/// `GNT-007`, J5.1: both kinds of cycle name their tasks and no others.
#[test]
fn gnt007_a_cycle_is_reported_with_its_tasks() {
    let parents = vec![
        task("a", 2, 3).parent(id("b")),
        task("b", 2, 3).parent(id("c")),
        task("c", 2, 3).parent(id("a")),
        task("below", 2, 3).parent(id("a")),
        task("apart", 2, 3),
    ];
    let error = refused(parents, vec![]);
    assert_eq!(error.code(), "dependency_cycle");
    let ModelError::ParentCycle { ids: found } = error else {
        panic!("{error:?}");
    };
    assert_eq!(sorted(found), ids(&["a", "b", "c"]));

    let tasks = ["before", "a", "b", "c", "after"].map(|name| task(name, 2, 3));
    let links = vec![
        link("1", "before", "a"),
        link("2", "a", "b"),
        link("3", "b", "c"),
        link("4", "c", "a"),
        link("5", "c", "after"),
    ];
    let error = refused(tasks.to_vec(), links);
    let ModelError::DependencyCycle { ids: found } = error else {
        panic!("{error:?}");
    };
    assert_eq!(sorted(found), ids(&["a", "b", "c"]));
}

/// `GNT-007`: a task that is its own parent or waits for itself is a cycle of one.
#[test]
fn gnt007_a_task_cannot_hang_on_itself() {
    let own = refused(vec![task("a", 2, 3).parent(id("a"))], vec![]);
    assert!(matches!(own, ModelError::ParentCycle { ids: found } if found.contains(&id("a"))));
    let own = refused(vec![task("a", 2, 3)], vec![link("l", "a", "a")]);
    assert!(matches!(own, ModelError::DependencyCycle { ids: found } if found.contains(&id("a"))));
}

/// `GNT-008`, J5.1: 100,000 tasks, each below the one before, do not overflow the stack, and neither
/// does a ring of them nor a chain of as many dependencies.
#[test]
fn gnt008_deep_plans_do_not_overflow() {
    let most = 100_000;
    let name = |n: usize| format!("t{n}");
    let chain = |last: Option<usize>| -> Vec<Task> {
        let all = (0..most).map(|n| {
            let one = task(&name(n), 2, 3);
            match n.checked_sub(1).or(last) {
                Some(above) => one.parent(id(&name(above))),
                None => one,
            }
        });
        all.collect()
    };
    let deep = plan(chain(None), vec![]);
    let all = deep.schedule(&Zone::utc());
    assert_eq!(all[0].span.unwrap().end_ms, at(3));
    assert_eq!(deep.depth_of(most - 1), deep.depth_of(0) + most - 1);
    assert_eq!(
        refused(chain(Some(most - 1)), vec![]).code(),
        "dependency_cycle"
    );

    let flat: Vec<Task> = (0..most).map(|n| task(&name(n), 2, 3)).collect();
    let mut links: Vec<Dependency> = (1..most)
        .map(|n| link(&name(n), &name(n - 1), &name(n)))
        .collect();
    assert_eq!(plan(flat.clone(), links.clone()).links().len(), most - 1);
    links.push(link("back", &name(most - 1), &name(0)));
    assert_eq!(refused(flat, links).code(), "dependency_cycle");
}

/// `GNT-009`: 23:30 UTC on 1 March is half past midnight on 2 March in Berlin; an unknown zone is
/// refused.
#[test]
fn gnt009_an_instant_stands_at_its_time_of_day_in_the_zone() {
    let timed = Task::timed(
        id("t"),
        "T",
        instant("2026-03-01T23:30:00Z"),
        instant("2026-03-02T01:00:00Z"),
    );
    let plan = plan(vec![timed, task("d", 2, 3)], vec![]);
    let here = shown_in(&plan, "t", &berlin()).span.unwrap();
    assert_eq!(here.start_ms, at(2) + HOUR_MS / 2);
    assert_eq!(here.end_ms, at(2) + 2 * HOUR_MS);
    let day = shown_in(&plan, "d", &berlin()).span.unwrap();
    assert_eq!([day.start_ms, day.end_ms], [at(2), at(3)]);
    assert_eq!(
        Zone::new("Europe/Atlantis").unwrap_err().code(),
        "unknown_zone"
    );
}

/// `GNT-010`, J1.3: working weekdays and holidays decide; without a choice it is Monday to Friday.
#[test]
fn gnt010_a_calendar_tells_working_days() {
    let usual = WorkCalendar::default();
    // 2 March 2026 is a Monday.
    let working: Vec<bool> = (2..9).map(|day| usual.is_working(march(day))).collect();
    assert_eq!(working, [true, true, true, true, true, false, false]);
    let own = WorkCalendar::new(&[Weekday::Saturday, Weekday::Monday]).holiday(march(9));
    assert!(own.is_working(march(2)));
    assert!(own.is_working(march(7)));
    assert!(!own.is_working(march(3)));
    assert!(!own.is_working(march(9)), "a holiday on a Monday");
}

/// `GNT-025`, `model_time.ticks`: units start with the one that holds the first day, and the last one
/// begins before the end.
#[test]
fn gnt025_calendar_units_begin_where_the_calendar_says() {
    let date = |month, day| Date::new(2026, month, day).unwrap();
    let months = ticks(Unit::Month, date(1, 15), date(4, 1));
    assert!(months == [date(1, 1), date(2, 1), date(3, 1)]);
    let quarters = ticks(Unit::Quarter, date(2, 15), date(7, 2));
    assert!(quarters == [date(1, 1), date(4, 1), date(7, 1)]);
    let years = ticks(Unit::Year, date(2, 15), date(7, 2));
    assert!(years == [date(1, 1)]);
    let days = ticks(Unit::Day, march(3), march(5));
    assert!(days == [march(3), march(4)]);
    let weeks = ticks(Unit::Week, march(4), march(16));
    assert!(weeks == [march(2), march(9)], "weeks start on Monday");
    let sundays = ticks_from(Unit::Week, march(4), march(16), 6);
    assert!(sundays == [march(1), march(8), march(15)], "6 is Sunday");
}

/// `GNT-011`, J6.1: a baseline has a name and dates of its own; too many entries, a task dated twice
/// and impossible dates are reported in this order.
#[test]
fn gnt011_a_baseline_checks_its_entries_in_order() {
    let good = Baseline::new("First", vec![Planned::days(id("a"), march(2), march(4))]).unwrap();
    assert_eq!(good.name(), "First");
    assert_eq!(good.planned()[0].task(), &id("a"));

    let back = || Planned::days(id("back"), march(4), march(2));
    let twice = || Planned::milestone(id("twice"), march(4));
    let mut all: Vec<Planned> = vec![back(), twice(), twice()];
    all.extend((3..=MOST_PLANNED).map(|n| Planned::milestone(id(&n.to_string()), march(4))));
    assert_eq!((MOST_PLANNED, all.len()), (100_000, 100_001));
    let error = Baseline::new("x", all.clone()).unwrap_err();
    assert!(matches!(
        error,
        ModelError::LimitExceeded {
            limit: "baseline_tasks"
        }
    ));
    all.pop();
    let error = Baseline::new("x", all.clone()).unwrap_err();
    assert!(matches!(error, ModelError::DuplicateId { id: name } if name == id("twice")));
    all.remove(1);
    let error = Baseline::new("x", all.clone()).unwrap_err();
    assert!(matches!(error, ModelError::InvalidInterval { index: 0 }));
    all[0] = Planned::milestone(id("back"), march(4));
    all.push(Planned::milestone(id("last"), march(4)));
    assert_eq!(all.len(), MOST_PLANNED);
    assert!(Baseline::new("x", all).is_ok(), "exactly at the limit");
}

/// `GNT-011`: dates that end at their start are refused without the mark of a milestone.
#[test]
fn gnt011_planned_dates_without_length_need_a_milestone() {
    let noon = instant("2026-03-04T12:00:00Z");
    for one in [
        Planned::days(id("a"), march(4), march(4)),
        Planned::timed(id("a"), noon, noon),
    ] {
        let error = Baseline::new("x", vec![one]).unwrap_err();
        assert_eq!(error.code(), "invalid_interval");
    }
    let stones = vec![
        Planned::milestone(id("a"), march(4)),
        Planned::timed_milestone(id("b"), noon),
    ];
    assert!(Baseline::new("x", stones).is_ok());
}

/// `GNT-012`: entries of tasks that the plan does not have are counted and change nothing.
#[test]
fn gnt012_unknown_entries_are_ignored_and_counted() {
    let entries = ["gone", "a", "lost"].map(|name| Planned::days(id(name), march(2), march(4)));
    let baseline = Baseline::new("First", entries.to_vec()).unwrap();
    let plan = plan(vec![task("a", 5, 7), task("b", 5, 7)], vec![]);
    assert_eq!(baseline.unknown(&plan), 2);
    let all = baseline.schedule(&plan, &Zone::utc());
    assert_eq!(all.len(), 2);
    assert_eq!(all[0].unwrap().span.unwrap().start_ms, at(2));
    assert!(all[1].is_none());
}

/// `GNT-013`, J6.1: planned 2 and 3 March. Work on 4 to 8 March starts 2 and ends 5 days later; work
/// on 1 March starts 1 day and ends 2 days earlier.
#[test]
fn gnt013_the_deviation_counts_calendar_days_of_first_and_last_day() {
    let entries = ["late", "early"].map(|name| Planned::days(id(name), march(2), march(4)));
    let baseline = Baseline::new("First", entries.to_vec()).unwrap();
    let plan = plan(vec![task("late", 4, 9), task("early", 1, 2)], vec![]);
    let planned = baseline.schedule(&plan, &Zone::utc());
    let now = plan.schedule(&Zone::utc());
    assert_eq!(deviation(&now[0], &planned[0].unwrap()), Some([2, 5]));
    assert_eq!(deviation(&now[1], &planned[1].unwrap()), Some([-1, -2]));
}

/// `GNT-013`: an hour later can be another day: 22:30 UTC is still 2 March in Berlin, 23:30 UTC is 3
/// March. In UTC both are the same day.
#[test]
fn gnt013_the_deviation_uses_the_zone_of_the_view() {
    let timed = |start: &str, end: &str| (instant(start), instant(end));
    let (start, end) = timed("2026-03-02T22:30:00Z", "2026-03-03T10:00:00Z");
    let baseline = Baseline::new("First", vec![Planned::timed(id("t"), start, end)]).unwrap();
    let (start, end) = timed("2026-03-02T23:30:00Z", "2026-03-03T11:00:00Z");
    let plan = plan(vec![Task::timed(id("t"), "T", start, end)], vec![]);
    for (zone, want) in [(berlin(), [1, 0]), (Zone::utc(), [0, 0])] {
        let planned = baseline.schedule(&plan, &zone)[0].unwrap();
        assert_eq!(deviation(&plan.schedule(&zone)[0], &planned), Some(want));
    }
}

/// `GNT-070`, J8.1: the number is the place among the parts of each task above, in the order of the
/// host.
#[test]
fn gnt070_an_outline_number_tells_the_place_at_each_level() {
    let plan = plan(
        vec![
            Task::group(id("one"), "One"),
            Task::group(id("two"), "Two"),
            task("first", 2, 3).parent(id("two")),
            task("three", 2, 3).parent(id("deep")),
            task("zero", 2, 3).parent(id("one")),
            task("deep", 2, 3).parent(id("two")),
        ],
        vec![],
    );
    let number = |name: &str| plan.outline(plan.position(&id(name)).unwrap());
    let all = ["one", "zero", "two", "first", "deep", "three"].map(number);
    assert_eq!(all, ["1", "1.1", "2", "2.1", "2.2", "2.2.1"]);
}

/// `GNT-070`: at 12 levels all numbers stand there; at 13 and 14 the last 12.
#[test]
fn gnt070_a_deep_task_tells_its_last_12_numbers() {
    // Level 1 is the second task of the plan, every level below the only one, level 14 the third.
    let mut tasks = vec![task("before", 2, 3)];
    for level in 1..=13 {
        let one = task(&format!("l{level}"), 2, 3);
        tasks.push(if level == 1 {
            one
        } else {
            one.parent(id(&format!("l{}", level - 1)))
        });
    }
    tasks.extend(["a", "b", "l14"].map(|name| task(name, 2, 3).parent(id("l13"))));
    let plan = plan(tasks, vec![]);
    let number = |name: &str| plan.outline(plan.position(&id(name)).unwrap());
    let ones = |count: usize| vec!["1"; count].join(".");
    assert_eq!(number("l12"), format!("2.{}", ones(11)));
    assert_eq!(number("l13"), ones(12));
    assert_eq!(number("l14"), format!("{}.3", ones(11)));
}

/// `GNT-072`, J8.1: the last day of work is 20 March. A deadline on the 18th is missed by 2 days, one
/// on the 20th is kept.
#[test]
fn gnt072_a_deadline_is_the_last_day_and_tells_how_late() {
    let plan = plan(
        vec![task("a", 16, 21), Task::group(id("idea"), "Idea")],
        vec![],
    );
    let now = shown(&plan, "a");
    assert_eq!(days_late(&now, march(18)), Some(2));
    assert!(days_late(&now, march(20)).unwrap() <= 0);
    assert!(days_late(&now, march(25)).unwrap() <= 0);
    assert_eq!(days_late(&shown(&plan, "idea"), march(18)), None);
    assert!(is_off(&task("a", 16, 21).deadline(march(19)), &now));
    assert!(!is_off(&task("a", 16, 21).deadline(march(20)), &now));
    assert!(!is_off(&task("a", 16, 21), &now));
}

/// `GNT-072`: each kind of constraint against work from 10 to 12 March, on the day itself and one day
/// to each side.
#[test]
fn gnt072_each_constraint_tells_whether_it_is_kept() {
    let plan = plan(
        vec![task("a", 10, 13), Task::group(id("idea"), "Idea")],
        vec![],
    );
    let now = shown(&plan, "a");
    // The day of the start is 10 March, that of the finish 12 March: the day before, it, the next.
    let cases = [
        (ConstraintKind::StartNoEarlier, 10, [true, true, false]),
        (ConstraintKind::StartNoLater, 10, [false, true, true]),
        (ConstraintKind::StartOn, 10, [false, true, false]),
        (ConstraintKind::FinishNoEarlier, 12, [true, true, false]),
        (ConstraintKind::FinishNoLater, 12, [false, true, true]),
        (ConstraintKind::FinishOn, 12, [false, true, false]),
    ];
    assert!(ConstraintKind::ALL == cases.map(|(kind, _, _)| kind));
    for (kind, day, want) in cases {
        let holds = [day - 1, day, day + 1].map(|day| {
            let constraint = Constraint {
                kind,
                date: march(day),
            };
            let own = constraint.holds(&now).unwrap();
            assert_eq!(
                is_off(&task("a", 10, 13).constraint(constraint), &now),
                !own
            );
            assert_eq!(constraint.holds(&shown(&plan, "idea")), None);
            own
        });
        assert_eq!(holds, want, "{kind:?}");
        assert_eq!(kind.is_start(), day == 10);
    }
}

/// `GNT-072`: neither a missed deadline nor a broken constraint moves a task.
#[test]
fn gnt072_neither_deadline_nor_constraint_moves_a_task() {
    let broken = Constraint {
        kind: ConstraintKind::StartOn,
        date: march(25),
    };
    let one = task("a", 10, 13).deadline(march(4)).constraint(broken);
    assert!(one.due() == Some(march(4)));
    assert!(one.constrained() == Some(broken));
    let plan = plan(vec![one, task("b", 13, 14)], vec![link("l", "a", "b")]);
    assert_eq!(span(&plan, "a"), [at(10), at(13)]);
    assert_eq!(span(&plan, "b"), [at(13), at(14)]);
}

/// `GNT-074`, J8.1: 100 pauses are allowed and one more is not.
#[test]
fn gnt074_a_task_has_at_most_100_pauses() {
    let with =
        |count: i64| task("a", 1, 400).pauses((0..count).map(|n| days(2 + 2 * n, 3 + 2 * n)));
    assert_eq!(MOST_PAUSES, 100);
    let plan = plan(vec![with(100)], vec![]);
    assert_eq!(plan.pauses(&Zone::utc())[0].len(), 100);
    let error = refused(vec![with(101)], vec![]);
    assert!(matches!(
        error,
        ModelError::LimitExceeded {
            limit: "task_pauses"
        }
    ));
}

/// `GNT-074`: pauses stand apart, in order and with work around them, in days or instants as the task
/// does, and a milestone has none.
#[test]
fn gnt074_pauses_that_do_not_fit_are_refused() {
    let noon = |day: i64| instant(&format!("2026-03-{day:02}T12:00:00Z"));
    let hours = |from, to| Timing::Times {
        start: noon(from),
        end: noon(to),
    };
    let bad: Vec<(&str, Vec<Timing>)> = vec![
        ("overlap", vec![days(4, 6), days(5, 7)]),
        ("touch", vec![days(4, 5), days(5, 6)]),
        ("order", vec![days(7, 8), days(4, 5)]),
        ("no work before", vec![days(3, 5)]),
        ("before the start", vec![days(2, 5)]),
        ("no work behind", vec![days(8, 12)]),
    ];
    for (what, pauses) in bad {
        let error = refused(
            vec![task("z", 3, 5), task("a", 3, 12).pauses(pauses)],
            vec![],
        );
        assert!(
            matches!(error, ModelError::InvalidInterval { index: 1 }),
            "{what}: {error:?}"
        );
    }
    assert!(Plan::new(vec![task("a", 3, 12).pauses([hours(5, 6)])], vec![]).is_err());
    let timed = Task::timed(id("t"), "T", noon(3), noon(12));
    let ok = plan(vec![timed.clone().pauses([hours(5, 6)])], vec![]);
    let pause = ok.pauses(&Zone::utc())[0][0];
    assert_eq!(
        [pause.start_ms, pause.end_ms],
        [5, 6].map(|day| at(day) + 12 * HOUR_MS)
    );
    assert!(Plan::new(vec![timed.pauses([days(5, 6)])], vec![]).is_err());
    let stone = Task::milestone(id("m"), "M", march(4)).pauses([days(4, 5)]);
    assert!(Plan::new(vec![stone], vec![]).is_err());
}

/// `GNT-074`: 10 days with a pause of 5 weigh 5. Done beside an open task of 5 days that is one half,
/// not two thirds. Pauses of a summary do not count.
#[test]
fn gnt074_a_pause_does_not_weigh_and_a_summary_has_none() {
    let plan = plan(
        vec![
            task("top", 1, 30).pauses([days(5, 9)]),
            task("split", 2, 12)
                .parent(id("top"))
                .pauses([days(4, 9)])
                .progress(1.0),
            task("open", 2, 7).parent(id("top")),
        ],
        vec![],
    );
    assert!((shown(&plan, "top").progress - 0.5).abs() < 1e-9);
    let pauses = plan.pauses(&Zone::utc());
    assert!(pauses[0].is_empty());
    assert_eq!(pauses[1].len(), 1);
}

/// `GNT-074`: 240 minutes of work from Monday to Friday with Wednesday off: 60 minutes on each of the
/// four other days, none on Wednesday.
#[test]
fn gnt074_a_day_of_pause_carries_no_load() {
    let person = Resource::new(id("mira"), "Mira", 480);
    let work = Assignment::work(id("w"), id("a"), id("mira"), 240);
    let plan = plan(vec![task("a", 2, 7).pauses([days(4, 5)])], vec![]);
    let plan = plan.with_resources(vec![person], vec![work]).unwrap();
    let loads = Loads::new(&plan, &Zone::utc(), &week());
    let load = |from: i64, to: i64| {
        let days = [from, to].map(|day| march(day).day_number());
        loads.bucket(&plan, 0, days[0], days[1]).load
    };
    // Loads are thousandths of a minute.
    let each: Vec<i64> = (2..7).map(|day| load(day, day + 1)).collect();
    assert_eq!(each, [60_000, 60_000, 0, 60_000, 60_000]);
    assert_eq!(load(2, 7), 240_000);
}

/// `GNT-074`, `[task] read`: the parts of a task are its time and its pauses.
#[test]
fn gnt074_the_parts_of_a_task_are_its_time_and_pauses() {
    let parts = task("a", 2, 9).pauses([days(4, 6)]).parts().unwrap();
    assert!(parts.timing == days(2, 9));
    assert!(parts.pauses == [days(4, 6)]);
    assert!(Task::group(id("g"), "G").parts().is_none());
    assert_eq!(parts.worked_ms(), 5 * DAY_MS);
}
