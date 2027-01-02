//! `critical-path@v1`: plans calculated by hand. The 2nd of March 2026 is a Monday and the 6th a
//! Friday; the default calendar works from Monday to Friday, and a working day has 1,440 minutes.

use rune_kit_extended::model::plan::{
    CriticalPath, DependencyKind, Plan, SlackLevel, SlackRules, Task, TaskSlack,
};
use rune_kit_extended::model::plot::Span;
use rune_kit_extended::model::time::{DAY_MS, Date, Weekday, WorkCalendar, WorkInterval, Zone};
use rune_kit_extended::view::messages::Messages;
use rune_kit_extended::view::planning::slack_text;

use crate::common::{
    HOUR_MS, at, berlin, id, ids, instant, link, march, numbers, plan, task, title, week,
};

const DAY: i64 = 1_440;

fn solved(plan: &Plan) -> CriticalPath {
    with(plan, &SlackRules::default())
}

fn with(plan: &Plan, rules: &SlackRules) -> CriticalPath {
    plan.critical_path(&Zone::utc(), rules).unwrap()
}

fn entry(plan: &Plan, path: &CriticalPath, name: &str) -> TaskSlack {
    path.tasks()[plan.position(&id(name)).unwrap()].unwrap()
}

/// Earliest start and finish.
fn early(plan: &Plan, name: &str) -> [i64; 2] {
    let span = entry(plan, &solved(plan), name).early;
    [span.start_ms, span.end_ms]
}

fn late(plan: &Plan, name: &str) -> [i64; 2] {
    let span = entry(plan, &solved(plan), name).late;
    [span.start_ms, span.end_ms]
}

/// Total and free slack.
fn slack(plan: &Plan, name: &str) -> [Option<i64>; 2] {
    let one = entry(plan, &solved(plan), name);
    [one.total_minutes, one.free_minutes]
}

fn every_day() -> SlackRules {
    SlackRules {
        calendar: WorkCalendar::new(&[
            Weekday::Monday,
            Weekday::Tuesday,
            Weekday::Wednesday,
            Weekday::Thursday,
            Weekday::Friday,
            Weekday::Saturday,
            Weekday::Sunday,
        ]),
        ..SlackRules::default()
    }
}

/// `s` takes Monday; then `y` takes three days and, beside it, `x1` and `x2` one each; `t` takes
/// Friday after both.
fn diamond() -> Plan {
    plan(
        vec![
            task("s", 2, 3),
            task("x1", 3, 4),
            task("x2", 4, 5),
            task("y", 3, 6),
            task("t", 6, 7),
        ],
        vec![
            link("s-x1", "s", "x1"),
            link("x1-x2", "x1", "x2"),
            link("x2-t", "x2", "t"),
            link("s-y", "s", "y"),
            link("y-t", "y", "t"),
            link("s-t", "s", "t"),
        ],
    )
}

/// `CRP-020`, `CRP-022`, `CRP-023`, `CRP-024`, J1.1: by hand: the end is the end of Friday. The way
/// over `x1` and `x2` has two of the three days of `y`, so both have a day of total slack; only
/// `x2` can use it without moving an earliest time. `s`, `y`, `t` and their links are critical; the
/// link from `s` to `t` leaves room.
#[test]
fn crp022_a_diamond_by_hand() {
    let plan = diamond();
    let path = solved(&plan);
    assert_eq!(path.end_ms(), Some(at(7)));
    let want = [
        ("s", [2, 3], [2, 3], 0, 0),
        ("x1", [3, 4], [4, 5], 1, 0),
        ("x2", [4, 5], [5, 6], 1, 1),
        ("y", [3, 6], [3, 6], 0, 0),
        ("t", [6, 7], [6, 7], 0, 0),
    ];
    for (name, first, last, total, free) in want {
        assert_eq!(early(&plan, name), first.map(at), "earliest of {name}");
        assert_eq!(late(&plan, name), last.map(at), "latest of {name}");
        let minutes = [Some(total * DAY), Some(free * DAY)];
        assert_eq!(slack(&plan, name), minutes, "slack of {name}");
        let level = if total == 0 {
            SlackLevel::Critical
        } else {
            SlackLevel::Slack
        };
        assert_eq!(entry(&plan, &path, name).level, level, "{name}");
    }
    assert_eq!(path.critical_links(), ids(&["s-y", "y-t"]));
}

/// `CRP-022`, quality: a delay of any task by its total slack moves the end by nothing, one day
/// more moves it. In plans of eight tasks with lengths and links from fixed tables.
#[test]
fn crp022_the_total_slack_is_what_a_task_can_be_delayed_by() {
    let rules = every_day();
    for case in 0..6_i64 {
        let length = |n: i64| 1 + (n * n + case * 3 + n * case) % 5;
        let mut links = Vec::new();
        for to in 1..8_i64 {
            for from in 0..to {
                if (from * 7 + to * 5 + case) % 3 == 0 {
                    links.push(link(
                        &format!("{from}-{to}"),
                        &from.to_string(),
                        &to.to_string(),
                    ));
                }
            }
        }
        let build = |starts: &dyn Fn(i64) -> i64| {
            let all = (0..8).map(|n| {
                let start = starts(n);
                task(&n.to_string(), start, start + length(n))
            });
            plan(all.collect(), links.clone())
        };
        let base = build(&|_| 2);
        let path = with(&base, &rules);
        for n in 0..8 {
            let one = entry(&base, &path, &n.to_string());
            let days = one.total_minutes.unwrap() / DAY;
            let first = (one.early.start_ms - at(1)) / DAY_MS + 1;
            let end = |more: i64| {
                let late = build(&|m| if m == n { first + days + more } else { 2 });
                with(&late, &rules).end_ms()
            };
            assert_eq!(end(0), path.end_ms(), "case {case}, task {n}");
            assert!(end(1) > path.end_ms(), "case {case}, task {n}");
        }
    }
}

/// `CRP-011`, `CRP-012`, `CRP-020`: a day of no work takes nothing: after Thursday and Friday `b`
/// starts on Monday the 9th, or on the 10th where the 9th is a holiday. What starts later than it
/// must keeps its start.
#[test]
fn crp011_only_working_days_count() {
    let given = |start: i64| {
        plan(
            vec![task("a", 5, 7), task("b", start, start + 1)],
            vec![link("a-b", "a", "b")],
        )
    };
    assert_eq!(early(&given(6), "b"), [at(9), at(10)]);
    assert_eq!(
        early(&given(11), "b"),
        [at(11), at(12)],
        "its start is kept"
    );
    let rules = SlackRules {
        calendar: week().holiday(march(9)),
        ..SlackRules::default()
    };
    let path = with(&given(6), &rules);
    assert_eq!(entry(&given(6), &path, "b").early.start_ms, at(10));
    // From Monday to Friday of the next week `long` has ten days of work, `short` has one.
    let plan = plan(vec![task("long", 2, 14), task("short", 2, 3)], vec![]);
    assert_eq!(slack(&plan, "short"), [Some(9 * DAY), Some(9 * DAY)]);
}

/// `CRP-011`: the change of the clock adds nothing: a task from noon to noon over the night of 29
/// March in Berlin has 24 hours of work though 23 pass; pushed to another day it is as long.
#[test]
fn crp011_a_change_of_the_clock_adds_nothing() {
    let timed = |name: &str, from: &str, to: &str| {
        Task::timed(id(name), title(name), instant(from), instant(to))
    };
    let plan = plan(
        vec![
            timed("night", "2026-03-28T11:00:00Z", "2026-03-29T10:00:00Z"),
            timed("before", "2026-03-30T09:00:00Z", "2026-03-30T10:00:00Z"),
        ],
        vec![link("b-n", "before", "night")],
    );
    let path = plan.critical_path(&berlin(), &every_day()).unwrap();
    let night = path.tasks()[0].unwrap().early;
    assert_eq!(night.start_ms, at(30) + 12 * HOUR_MS);
    assert_eq!(night.end_ms, at(31) + 12 * HOUR_MS);
}

/// `CRP-011`: with working hours from 8 to 16 a timed task counts only the time within them: what
/// cannot begin before the end of Tuesday and takes two hours is done on Wednesday at 10.
#[test]
fn crp011_working_hours_count_for_timed_tasks() {
    let hours = WorkInterval {
        start: 8 * 60,
        end: 16 * 60,
    };
    let rules = SlackRules {
        calendar: week().hours(&[hours]).unwrap(),
        ..SlackRules::default()
    };
    let timed = |name: &str, from: u32, to: u32| {
        let clock = |hour: u32| instant(&format!("2026-03-03T{hour:02}:00:00Z"));
        Task::timed(id(name), title(name), clock(from), clock(to))
    };
    let plan = plan(
        vec![timed("a", 12, 16), timed("b", 12, 14)],
        vec![link("a-b", "a", "b")],
    );
    let path = with(&plan, &rules);
    assert_eq!(entry(&plan, &path, "b").early.end_ms, at(4) + 10 * HOUR_MS);
}

/// `CRP-012`: a bound within a day moves a task of days to the next working day.
#[test]
fn crp012_a_task_of_days_starts_at_midnight() {
    let morning = Task::timed(
        id("a"),
        "a",
        instant("2026-03-03T08:00:00Z"),
        instant("2026-03-03T10:00:00Z"),
    );
    let plan = plan(vec![morning, task("b", 3, 4)], vec![link("a-b", "a", "b")]);
    assert_eq!(early(&plan, "b"), [at(4), at(5)]);
}

/// `CRP-013`: a finished task keeps its dates though its predecessor ends later, has no slack, is
/// not critical and does not limit what comes before it.
#[test]
fn crp013_a_finished_task_keeps_its_dates() {
    let plan = plan(
        vec![
            task("a", 2, 5),
            task("f", 3, 4).progress(1.0),
            task("end", 2, 7),
        ],
        vec![link("a-f", "a", "f")],
    );
    let path = solved(&plan);
    let finished = entry(&plan, &path, "f");
    assert_eq!(finished.early.start_ms, at(3));
    assert_eq!(finished.early.end_ms, at(4));
    assert_eq!(finished.level, SlackLevel::Finished);
    assert!(finished.total_minutes.unwrap_or(0) == 0);
    assert!(finished.free_minutes.unwrap_or(0) == 0);
    assert_eq!(
        slack(&plan, "a")[0],
        Some(2 * DAY),
        "to the end of the plan"
    );
}

/// `CRP-014`: with Monday the 9th as the day of the state an unstarted task starts there. Of the
/// eight working days from the 2nd to the 11th half are left: four from the 9th, until the end of
/// Thursday the 12th; with 55 % done 3.6 are left, rounded up to the same four. Without the day
/// progress does not count.
#[test]
fn crp014_work_that_is_left_is_done_from_the_day_of_the_state() {
    let plan = |done: f64| {
        plan(
            vec![task("new", 2, 4), task("old", 2, 12).progress(done)],
            vec![],
        )
    };
    let rules = SlackRules {
        as_of: Some(march(9)),
        ..SlackRules::default()
    };
    for done in [0.5, 0.55] {
        let given = plan(done);
        let path = with(&given, &rules);
        let new = entry(&given, &path, "new").early;
        assert_eq!([new.start_ms, new.end_ms], [at(9), at(11)]);
        let old = entry(&given, &path, "old").early;
        assert_eq!([old.start_ms, old.end_ms], [at(2), at(13)], "{done}");
        assert_eq!(early(&given, "old"), [at(2), at(12)], "without the day");
        assert_eq!(early(&given, "new"), [at(2), at(4)], "without the day");
    }
}

/// `CRP-014`: dependencies into the start of a started task do not limit the latest times of what
/// comes before: `p` can be late until the end of the plan. Without a day of the state they do.
#[test]
fn crp014_a_started_task_does_not_limit_its_predecessors() {
    let plan = plan(
        vec![task("p", 2, 3), task("old", 3, 13).progress(0.5)],
        vec![link("p-o", "p", "old")],
    );
    let rules = SlackRules {
        as_of: Some(march(3)),
        ..SlackRules::default()
    };
    let path = with(&plan, &rules);
    let p = entry(&plan, &path, "p");
    assert_eq!(Some(p.late.end_ms), path.end_ms());
    assert_eq!(slack(&plan, "p")[0], Some(0), "without the day");
}

/// `CRP-021`: the four types with lags, and a lead. `a` takes the 2nd and 3rd, `b` one day.
#[test]
fn crp021_the_four_types_with_lag() {
    let cases = [
        // b starts a day after the end of a.
        (DependencyKind::FinishToStart, 1, 5),
        // b starts a day after the start of a.
        (DependencyKind::StartToStart, 1, 3),
        // b ends a day after the end of a, at the end of the 4th.
        (DependencyKind::FinishToFinish, 1, 4),
        // b ends three days after the start of a, at the end of the 4th.
        (DependencyKind::StartToFinish, 3, 4),
        // b starts a day before the end of a.
        (DependencyKind::FinishToStart, -1, 3),
    ];
    for (kind, days, start) in cases {
        let plan = plan(
            vec![task("a", 2, 4), task("b", 2, 3)],
            vec![link("a-b", "a", "b").kind(kind).lag_minutes(days * DAY)],
        );
        assert_eq!(
            early(&plan, "b"),
            [at(start), at(start + 1)],
            "{kind:?} {days}"
        );
    }
    // A lag of two days over the weekend: after Friday come Monday and Tuesday.
    let plan = plan(
        vec![task("a", 6, 7), task("b", 6, 7)],
        vec![link("a-b", "a", "b").lag_minutes(2 * DAY)],
    );
    assert_eq!(early(&plan, "b")[0], at(11));
}

/// `CRP-010`, `CRP-023`: `c` has three days of slack, 4,320 minutes: up to this threshold it is
/// nearly critical, one below it is not, and 0 means none.
#[test]
fn crp023_the_threshold_of_nearly_critical() {
    let plan = plan(vec![task("a", 2, 6), task("c", 2, 3)], vec![]);
    for (near_minutes, level) in [
        (0, SlackLevel::Slack),
        (4_319, SlackLevel::Slack),
        (4_320, SlackLevel::NearlyCritical),
    ] {
        let rules = SlackRules {
            near_minutes,
            ..SlackRules::default()
        };
        let path = with(&plan, &rules);
        assert_eq!(entry(&plan, &path, "c").level, level, "{near_minutes}");
        assert_eq!(entry(&plan, &path, "a").level, SlackLevel::Critical);
    }
    let rules = SlackRules::default();
    assert_eq!((rules.as_of, rules.near_minutes), (None, 0));
    assert_eq!(rules.calendar, week());
}

/// `CRP-025`, `CRP-001`, J3.1: dependencies that the dates of the plan break are listed, also of
/// finished tasks; the earliest times keep them and nothing of the host changes.
#[test]
fn crp025_contradicted_dependencies_are_listed() {
    let given = plan(
        vec![
            task("a", 2, 5).progress(1.0),
            task("b", 4, 6),
            task("c", 6, 7),
            task("d", 9, 10),
        ],
        vec![
            link("broken", "a", "b"),
            link("kept", "b", "c"),
            // From the end of Friday to Monday the 9th no working time passes, so a lag of a day
            // is missing though two days lie between.
            link("lag", "c", "d").lag_minutes(DAY),
        ],
    );
    let before = (given.tasks().to_vec(), given.dependencies().to_vec());
    let path = solved(&given);
    assert_eq!(path.contradicted(), ids(&["broken", "lag"]));
    let unfinished = plan(
        vec![task("a", 2, 5), task("b", 4, 6)],
        vec![link("broken", "a", "b")],
    );
    assert_eq!(solved(&unfinished).contradicted(), ids(&["broken"]));
    assert_eq!(early(&unfinished, "b")[0], at(5));
    assert_eq!(given.tasks(), before.0);
    assert_eq!(given.dependencies(), before.1);
}

/// A summary `sum` with `x` (one day) and `y` (two days), both planned from the 2nd, and `a` and
/// `b` of one day beside it.
fn summed(link: rune_kit_extended::model::plan::Dependency) -> Plan {
    plan(
        vec![
            task("a", 2, 4),
            Task::group(id("sum"), title("sum")),
            task("x", 2, 3).parent(id("sum")),
            task("y", 2, 4).parent(id("sum")),
            task("b", 2, 3),
        ],
        vec![link],
    )
}

/// `CRP-030`: a dependency into the start of a summary holds back all tasks below it; one from its
/// finish waits for all of them.
#[test]
fn crp030_summaries_pass_their_dependencies_on() {
    let into = summed(link("l", "a", "sum"));
    assert_eq!(early(&into, "x")[0], at(4));
    assert_eq!(early(&into, "y")[0], at(4));
    let start = link("l", "a", "sum")
        .kind(DependencyKind::StartToStart)
        .lag_minutes(DAY);
    let start = summed(start);
    assert_eq!(early(&start, "x")[0], at(3));
    assert_eq!(early(&start, "y")[0], at(3));
    let from = summed(link("l", "sum", "b"));
    assert_eq!(early(&from, "b")[0], at(4), "after the longer part");
    let finish = summed(link("l", "sum", "b").kind(DependencyKind::FinishToFinish));
    assert_eq!(early(&finish, "b"), [at(3), at(4)]);
    for given in [into, start, from, finish] {
        assert!(solved(&given).ignored().is_empty());
    }
}

/// `CRP-031`: what is not taken into account is listed and moves nothing: into the finish and from
/// the start of a summary, between a summary and its part, and of a task without a time.
#[test]
fn crp031_ignored_dependencies_are_listed() {
    let wrong = [
        link("l", "a", "sum").kind(DependencyKind::FinishToFinish),
        link("l", "a", "sum").kind(DependencyKind::StartToFinish),
        link("l", "sum", "b").kind(DependencyKind::StartToStart),
        link("l", "sum", "b").kind(DependencyKind::StartToFinish),
        link("l", "sum", "x"),
        link("l", "x", "sum"),
    ];
    for one in wrong {
        let given = summed(one.clone().lag_minutes(5 * DAY));
        assert_eq!(solved(&given).ignored(), ids(&["l"]), "{one:?}");
        for name in ["a", "x", "y", "b"] {
            assert_eq!(early(&given, name)[0], at(2), "{name}: {one:?}");
        }
    }
    let none = plan(
        vec![Task::group(id("open"), "open"), task("b", 2, 3)],
        vec![link("l", "open", "b")],
    );
    assert_eq!(solved(&none).ignored(), ids(&["l"]));
}

/// `CRP-032`: a summary shows the outer times of its parts and the least of their slack, with its
/// level and no free slack. A task without a time has no entry; one without dependencies has the
/// end as its limit.
#[test]
fn crp032_summaries_and_tasks_without_time() {
    let given = plan(
        vec![
            Task::group(id("sum"), title("sum")),
            task("x", 2, 3).parent(id("sum")),
            task("y", 3, 5).parent(id("sum")),
            task("long", 2, 7),
            Task::group(id("open"), title("open")),
        ],
        vec![],
    );
    let path = solved(&given);
    let sum = entry(&given, &path, "sum");
    assert_eq!([sum.early.start_ms, sum.early.end_ms], [at(2), at(5)]);
    // `x` can end with the 6th, `y` start on the 5th: the outer latest times are those of both.
    assert_eq!([sum.late.start_ms, sum.late.end_ms], [at(5), at(7)]);
    assert_eq!(sum.total_minutes, Some(2 * DAY), "`x` has 4 and `y` 2 days");
    assert_eq!(sum.free_minutes, None);
    assert_eq!(sum.level, SlackLevel::Slack);
    assert_eq!(slack(&given, "x")[0], Some(4 * DAY));
    assert!(path.tasks()[given.position(&id("open")).unwrap()].is_none());
    assert_eq!(path.tasks().len(), 5);
}

/// The last day of the calendar, found by halving.
fn last_day() -> Date {
    let (mut low, mut high) = (march(1).day_number(), 1_i64 << 40);
    while high - low > 1 {
        let middle = low.midpoint(high);
        if Date::from_day_number(middle).is_some() {
            low = middle;
        } else {
            high = middle;
        }
    }
    Date::from_day_number(low).unwrap()
}

/// `CRP-040`, J4.1: a calendar without work, a circle that dependencies and a summary close, and a
/// time beyond the calendar are refused.
#[test]
fn crp040_the_three_errors() {
    let code = |plan: &Plan, rules: &SlackRules| {
        let error = plan.critical_path(&Zone::utc(), rules).unwrap_err();
        (error.code().to_owned(), format!("{error:?}"))
    };
    let idle = SlackRules {
        calendar: WorkCalendar::new(&[]),
        ..SlackRules::default()
    };
    assert_eq!(code(&diamond(), &idle).0, "invalid_domain");
    let circle = plan(
        vec![
            Task::group(id("sum"), "sum"),
            task("part", 2, 3).parent(id("sum")),
            task("b", 2, 3),
            task("free", 2, 3),
        ],
        vec![link("s-b", "sum", "b"), link("b-p", "b", "part")],
    );
    let (found, words) = code(&circle, &SlackRules::default());
    assert_eq!(found, "dependency_cycle");
    assert!(words.contains("part") && words.contains("\"b\""), "{words}");
    assert!(!words.contains("free"), "{words}");
    let last = last_day();
    let early = Date::from_day_number(last.day_number() - 30).unwrap();
    let end = Date::from_day_number(last.day_number() - 20).unwrap();
    let edge = plan(
        vec![
            Task::days(id("a"), "a", early, end),
            Task::days(id("b"), "b", early, end),
        ],
        vec![link("a-b", "a", "b").lag_minutes(3_650 * DAY)],
    );
    assert_eq!(code(&edge, &SlackRules::default()).0, "overflow");
}

/// `CRP-041`, J4.1: a chain of 10,000 tasks of one day, all planned for Monday the 2nd. Five of
/// them fill a week: the last of 2,000 weeks ends with Friday, 1,999 weeks after the 7th.
#[test]
fn crp041_ten_thousand_tasks_are_calculated() {
    let tasks = (0..10_000).map(|n| task(&n.to_string(), 2, 3)).collect();
    let links = (1..10_000_u32).map(|n| link(&n.to_string(), &(n - 1).to_string(), &n.to_string()));
    let given = plan(tasks, links.collect());
    let path = solved(&given);
    assert_eq!(path.end_ms(), Some(at(7 + 1_999 * 7)));
    assert!(
        path.tasks()
            .iter()
            .all(|one| one.unwrap().total_minutes == Some(0))
    );
}

/// `CRP-050`, J1.1: the marks hold the critical tasks without children, on request also the nearly
/// critical ones, the critical links and the tasks at their ends, here the summary.
#[test]
fn crp050_the_marks_for_the_views() {
    let given = plan(
        vec![
            Task::group(id("sum"), title("sum")),
            task("x", 2, 4).parent(id("sum")),
            task("b", 4, 6),
            task("near", 2, 5),
        ],
        vec![link("s-b", "sum", "b")],
    );
    let rules = SlackRules {
        near_minutes: 1_440,
        ..SlackRules::default()
    };
    let path = with(&given, &rules);
    let marks = path.marks(&given, false);
    assert_eq!(marks.links, ids(&["s-b"]).into_iter().collect());
    assert_eq!(marks.tasks, ids(&["b", "sum", "x"]).into_iter().collect());
    let marks = path.marks(&given, true);
    let all = ids(&["b", "near", "sum", "x"]);
    assert_eq!(marks.tasks, all.into_iter().collect());
    let alone = plan(
        vec![
            Task::group(id("sum"), title("sum")),
            task("x", 2, 4).parent(id("sum")),
        ],
        vec![],
    );
    let marks = solved(&alone).marks(&alone, false);
    assert_eq!(marks.tasks, ids(&["x"]).into_iter().collect());
}

/// `CRP-051`, J2.1: the slack as a text: critical and finished in words, amounts in the largest
/// unit that holds them exactly: 4,320 minutes are 3 days, 2,160 are 36 hours, 90 stay minutes.
#[test]
fn crp051_slack_is_told_in_the_largest_exact_unit() {
    let words = Messages {
        slack_critical: "[[critical]]".into(),
        slack_finished: "[[finished]]".into(),
        ..Messages::default()
    };
    let span = Span {
        start_ms: at(2),
        end_ms: at(3),
    };
    let text = |level: SlackLevel, minutes: i64| {
        let slack = TaskSlack {
            early: span,
            late: span,
            total_minutes: Some(minutes),
            free_minutes: Some(minutes),
            level,
        };
        slack_text(&slack, &words)
    };
    assert!(text(SlackLevel::Critical, 0).contains("[[critical]]"));
    assert!(text(SlackLevel::Finished, 0).contains("[[finished]]"));
    let mut told = Vec::new();
    for (minutes, amount) in [(4_320, 3), (2_160, 36), (180, 3), (90, 90), (1_440, 1)] {
        let text = text(SlackLevel::Slack, minutes);
        let all = numbers(&text);
        assert!(
            !all.is_empty() && all.iter().all(|one| *one == amount),
            "{minutes} minutes are {amount}: {text}"
        );
        told.push(text);
    }
    assert_ne!(told[0], told[2], "3 days and 3 hours");
    assert_ne!(
        text(SlackLevel::NearlyCritical, 90),
        text(SlackLevel::Slack, 90)
    );
}
