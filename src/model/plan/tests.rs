use std::collections::BTreeSet;

use super::{Dependency, DependencyKind, Frame, Kind, Look, Plan, Task, draw};
use crate::model::base::{Id, ModelError};
use crate::model::plot::{PaintRole, Primitive, Span};
use crate::model::time::{DAY_MS, Date, Instant, Unit, WorkCalendar, Zone};

fn id(text: &str) -> Id {
    Id::new(text)
}

fn date(text: &str) -> Date {
    Date::parse(text).unwrap()
}

fn days(task: &str, start: &str, end: &str) -> Task {
    Task::days(id(task), task, date(start), date(end))
}

fn group(task: &str) -> Task {
    Task::group(id(task), task)
}

fn dep(name: &str, from: &str, to: &str) -> Dependency {
    Dependency::new(id(name), id(from), id(to))
}

fn refused(tasks: Vec<Task>, deps: Vec<Dependency>) -> ModelError {
    Plan::new(tasks, deps).unwrap_err()
}

fn pair() -> Vec<Task> {
    vec![
        days("a", "2026-03-02", "2026-03-04"),
        days("b", "2026-03-04", "2026-03-05"),
    ]
}

#[test]
fn gnt001_to_gnt006_each_error_has_its_code() {
    let a = || days("a", "2026-03-02", "2026-03-04");
    let cases = [
        (refused(vec![a(), a()], vec![]), "duplicate_id"),
        (refused(vec![a().parent(id("x"))], vec![]), "unknown_id"),
        (
            refused(vec![days("a", "2026-03-04", "2026-03-02")], vec![]),
            "invalid_interval",
        ),
        (
            refused(vec![days("a", "2026-03-04", "2026-03-04")], vec![]),
            "invalid_interval",
        ),
        (refused(vec![a().progress(f64::NAN)], vec![]), "non_finite"),
        (refused(vec![a().progress(1.01)], vec![]), "invalid_domain"),
        (refused(vec![a().progress(-0.1)], vec![]), "invalid_domain"),
        (
            refused(pair(), vec![dep("d", "a", "b"), dep("d", "a", "b")]),
            "duplicate_id",
        ),
        (refused(pair(), vec![dep("d", "a", "x")]), "unknown_id"),
        (
            refused(pair(), vec![dep("d", "a", "b").lag_minutes(-5_256_001)]),
            "invalid_lag",
        ),
        (
            refused(pair(), vec![dep("d", "a", "b").lag_minutes(i64::MIN)]),
            "invalid_lag",
        ),
    ];
    for (error, code) in cases {
        assert_eq!(error.code(), code, "{error}");
    }
    assert!(Plan::new(pair(), vec![dep("d", "a", "b").lag_minutes(5_256_000)]).is_ok());
}

#[test]
fn gnt007_cycles_name_their_tasks() {
    let error = refused(
        vec![
            group("d").parent(id("a")),
            group("a").parent(id("b")),
            group("b").parent(id("c")),
            group("c").parent(id("a")),
        ],
        vec![],
    );
    let ids = vec![id("a"), id("b"), id("c")];
    assert_eq!(error, ModelError::ParentCycle { ids });
    let tasks = vec![group("a"), group("b"), group("c"), group("d")];
    let deps = vec![
        dep("1", "a", "b"),
        dep("2", "b", "c"),
        dep("3", "c", "d"),
        dep("4", "d", "b"),
    ];
    let ids = vec![id("b"), id("c"), id("d")];
    assert_eq!(refused(tasks, deps), ModelError::DependencyCycle { ids });
    let own = refused(vec![group("a")], vec![dep("1", "a", "a")]);
    assert_eq!(own.code(), "dependency_cycle");
    assert_eq!(own, ModelError::DependencyCycle { ids: vec![id("a")] });
}

#[test]
fn gnt008_a_chain_as_deep_as_the_data_does_not_overflow() {
    let count = 100_000;
    let name = |i: usize| i.to_string();
    // The leaf is given first and the root last.
    let mut tasks = vec![
        days("0", "2026-03-02", "2026-03-04")
            .progress(0.5)
            .parent(id("1")),
    ];
    for i in 1..count {
        let task = group(&name(i));
        tasks.push(if i + 1 < count {
            task.parent(id(&name(i + 1)))
        } else {
            task
        });
    }
    let deps = (1..count)
        .map(|i| dep(&name(i), &name(i - 1), &name(i)))
        .collect();
    let plan = Plan::new(tasks, deps).unwrap();
    let root = plan.schedule(&Zone::utc())[count - 1];
    assert_eq!((root.kind, root.progress), (Kind::Summary, 0.5));
    assert_eq!(plan.depth_of(0), count - 1);
}

#[test]
fn gnt004_and_gnt005_a_summary_spans_and_weighs_the_tasks_below_it() {
    let tasks = vec![
        // Its own days are ignored.
        days("top", "2020-01-01", "2020-01-02").progress(1.0),
        group("phase").parent(id("top")),
        days("a", "2026-03-02", "2026-03-05")
            .parent(id("phase"))
            .progress(1.0),
        days("b", "2026-03-09", "2026-03-10").parent(id("phase")),
        Task::milestone(id("m"), "m", date("2026-03-12"))
            .parent(id("top"))
            .progress(1.0),
        group("later").parent(id("top")),
    ];
    let plan = Plan::new(tasks, vec![]).unwrap();
    let all = plan.schedule(&Zone::utc());
    let at = |d| date(d).day_number() * DAY_MS;
    let span = |a, b| {
        Some(Span {
            start_ms: at(a),
            end_ms: at(b),
        })
    };
    assert_eq!(all[0].span, span("2026-03-02", "2026-03-12"));
    assert_eq!(all[1].span, span("2026-03-02", "2026-03-10"));
    assert_eq!((all[0].progress, all[1].progress), (0.75, 0.75));
    let kinds: Vec<Kind> = all.iter().map(|t| t.kind).collect();
    use Kind::{Milestone, Summary, Task as Bar, Unscheduled};
    assert_eq!(kinds, [Summary, Summary, Bar, Bar, Milestone, Unscheduled]);
    // Only milestones below: the plain mean.
    let only = vec![
        group("p"),
        Task::milestone(id("m"), "m", date("2026-03-02"))
            .parent(id("p"))
            .progress(1.0),
        Task::milestone(id("n"), "n", date("2026-03-03")).parent(id("p")),
    ];
    let only = Plan::new(only, vec![]).unwrap().schedule(&Zone::utc());
    assert_eq!(only[0].progress, 0.5);
}

#[test]
fn gnt009_a_timed_task_stands_at_the_wall_clock_and_weighs_its_elapsed_time() {
    let at = |text| Instant::parse(text).unwrap();
    let timed =
        |task: &str, start, end| Task::timed(id(task), task, at(start), at(end)).parent(id("p"));
    let tasks = vec![
        group("p"),
        // 47 hours of elapsed time over the night in which the clock jumps.
        timed("a", "2026-03-27T23:00:00Z", "2026-03-29T22:00:00Z").progress(1.0),
        timed("b", "2026-04-01T00:00:00Z", "2026-04-02T23:00:00Z"),
    ];
    let plan = Plan::new(tasks, vec![]).unwrap();
    let all = plan.schedule(&Zone::new("Europe/Berlin").unwrap());
    let span = all[1].span.unwrap();
    assert_eq!(span.end_ms - span.start_ms, 2 * DAY_MS);
    assert_eq!(span.start_ms, date("2026-03-28").day_number() * DAY_MS);
    assert!(all[0].timed);
    assert_eq!(all[0].progress, 0.5);
}

#[test]
fn gnt021_to_gnt024_the_layout_draws_the_shown_rows_only() {
    let count = 10_000;
    let tasks: Vec<Task> = (0..count)
        .map(|i| days(&i.to_string(), "2026-03-02", "2026-03-04"))
        .collect();
    let deps = (1..count)
        .map(|i| {
            dep(&i.to_string(), &(i - 1).to_string(), &i.to_string())
                .kind(DependencyKind::StartToStart)
        })
        .collect();
    let plan = Plan::new(tasks, deps).unwrap();
    let schedule = plan.schedule(&Zone::utc());
    let rows: Vec<usize> = (0..count).collect();
    let row_of: Vec<Option<usize>> = (0..count).map(Some).collect();
    let frame = Frame {
        left_ms: (date("2026-03-01").day_number() * DAY_MS) as f64,
        ms_per_point: DAY_MS as f64 / 10.0,
        width: 140.0,
        height: 280.0,
        top: 5_000.5,
        row_height: 28.0,
        bar_height: 16.0,
    };
    assert_eq!(frame.rows(count), 5_000..5_011);
    let calendar = WorkCalendar::default();
    let pending = BTreeSet::from([id("5001")]);
    let mut look = Look {
        grid: Unit::Week,
        first_day: 0,
        calendar: Some(&calendar),
        today: Some(date("2026-03-03")),
        current: Some(5_001),
        pending: &pending,
        critical: None,
        latest: &[],
        planned: &[],
        pauses: &[],
    };
    let drawn = draw(&plan, &schedule, &rows, &row_of, &frame, &look);
    let count_of = |all: &[Primitive], wanted: PaintRole| {
        all.iter()
            .filter(|p| match p {
                Primitive::Rect { role, .. } | Primitive::Polyline { role, .. } => *role == wanted,
                _ => false,
            })
            .count()
    };
    assert_eq!(count_of(&drawn, PaintRole::Task), 11);
    // A line and a head for each dependency that reaches a shown row, and a line below each row.
    assert_eq!(count_of(&drawn, PaintRole::Dependency), 12);
    let heads = drawn
        .iter()
        .filter(|p| matches!(p, Primitive::Ribbon { .. }));
    assert_eq!(heads.count(), 12);
    assert_eq!(count_of(&drawn, PaintRole::Grid), 11);
    // Weekends of two weeks from Sunday: 1, 7, 8, 14 and, at the edge, 15 March.
    assert_eq!(count_of(&drawn, PaintRole::NonWorking), 5);
    assert_eq!(count_of(&drawn, PaintRole::Today), 1);
    assert_eq!(count_of(&drawn, PaintRole::Pending), 1);
    look.calendar = None;
    look.today = None;
    let drawn = draw(&plan, &schedule, &rows, &row_of, &frame, &look);
    assert_eq!(count_of(&drawn, PaintRole::NonWorking), 0);
    assert_eq!(count_of(&drawn, PaintRole::Today), 0);
}

/// The shapes of a plan whose rows are its tasks, from 2 March, 10 points for a day.
fn drawn(plan: &Plan) -> Vec<Primitive> {
    let schedule = plan.schedule(&Zone::utc());
    let rows: Vec<usize> = (0..plan.tasks().len()).collect();
    let row_of: Vec<Option<usize>> = rows.iter().copied().map(Some).collect();
    let frame = Frame {
        left_ms: (date("2026-03-02").day_number() * DAY_MS) as f64,
        ms_per_point: DAY_MS as f64 / 10.0,
        width: 400.0,
        height: 300.0,
        top: 0.0,
        row_height: 28.0,
        bar_height: 16.0,
    };
    let look = Look {
        grid: Unit::Week,
        first_day: 0,
        calendar: None,
        today: None,
        current: None,
        pending: &BTreeSet::new(),
        critical: None,
        latest: &[],
        planned: &[],
        pauses: &[],
    };
    draw(plan, &schedule, &rows, &row_of, &frame, &look)
}

#[test]
fn gnt021_the_open_part_of_a_bar_is_pale_inside_its_edge() {
    let open = |done: f64| -> Vec<[f32; 4]> {
        let task = days("a", "2026-03-02", "2026-03-12").progress(done);
        let plan = Plan::new(vec![task], Vec::new()).unwrap();
        let of = |p: &Primitive| match p {
            Primitive::Rect { rect, role } if *role == PaintRole::Open => Some(*rect),
            _ => None,
        };
        drawn(&plan).iter().filter_map(of).collect()
    };
    assert_eq!(open(1.0).len(), 0, "all of it has the full color");
    assert_eq!(open(0.0), [[1.0, 7.0, 98.0, 14.0]]);
    assert_eq!(open(0.5), [[50.0, 7.0, 49.0, 14.0]]);
}

#[test]
fn gnt022_a_line_reaches_a_later_task_with_one_bend() {
    let line = |later: Task| -> Vec<[f32; 2]> {
        let first = days("a", "2026-03-02", "2026-03-07");
        let plan = Plan::new(vec![first, later], vec![dep("d", "a", "b")]).unwrap();
        let of = |p: &Primitive| match p {
            Primitive::Polyline { points, .. } => Some(points.clone()),
            _ => None,
        };
        drawn(&plan).iter().find_map(of).unwrap()
    };
    // Onto the upper edge of the bar, a little behind its start.
    let apart = line(days("b", "2026-03-09", "2026-03-12"));
    assert_eq!(apart, [[50.0, 14.0], [76.0, 14.0], [76.0, 34.0]]);
    let meeting = line(days("b", "2026-03-07", "2026-03-12"));
    assert_eq!(meeting, [[50.0, 14.0], [56.0, 14.0], [56.0, 34.0]]);
    let milestone = line(Task::milestone(id("b"), "b", date("2026-03-09")));
    assert_eq!(milestone, [[50.0, 14.0], [70.0, 14.0], [70.0, 35.0]]);
    let at_the_end = line(Task::milestone(id("b"), "b", date("2026-03-07")));
    assert_eq!(at_the_end, [[50.0, 14.0], [50.0, 14.0], [50.0, 35.0]]);
    // A very short bar in its middle.
    let at = |text| Instant::parse(text).unwrap();
    let [from, to] = ["2026-03-07T00:00:00Z", "2026-03-07T12:00:00Z"].map(at);
    let short = line(Task::timed(id("b"), "b", from, to));
    assert_eq!(short, [[50.0, 14.0], [52.5, 14.0], [52.5, 34.0]]);
    // One that starts too early is reached at its start, also where it goes on after the first one.
    let broken = line(days("b", "2026-03-03", "2026-03-12"));
    assert_eq!((broken.len(), broken[5]), (6, [10.0, 42.0]));
    let before = line(days("b", "2026-03-03", "2026-03-05"));
    assert_eq!(before.len(), 6);
}

#[test]
fn gnt004_the_last_day_of_a_plan_includes_its_milestones() {
    let last_of = |tasks: Vec<Task>| {
        let plan = Plan::new(tasks, vec![]).unwrap();
        super::plan_days(&plan.schedule(&Zone::utc()))
    };
    let day = |text| date(text).day_number();
    let milestone = |task: &str, at: &str| Task::milestone(id(task), task, date(at));
    let bar = days("a", "2026-03-02", "2026-04-20");
    // The end of a bar is excluded; a milestone on the day after it is a day of the plan.
    assert_eq!(
        last_of(vec![bar, milestone("m", "2026-04-20")]),
        Some([day("2026-03-02"), day("2026-04-20")])
    );
    assert_eq!(
        last_of(vec![milestone("m", "2026-04-20")]),
        Some([day("2026-04-20"); 2])
    );
    assert_eq!(
        last_of(vec![
            group("p"),
            milestone("m", "2026-03-02").parent(id("p")),
            milestone("n", "2026-03-09").parent(id("p")),
        ]),
        Some([day("2026-03-02"), day("2026-03-09")])
    );
    assert_eq!(last_of(vec![group("g")]), None);
}
