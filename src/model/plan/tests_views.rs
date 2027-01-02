//! Loads, weeks and rows against values worked out by hand.

use super::{
    Assignment, Dependency, Lane, Loads, Plan, PlanChange, Resource, Spans, Task, default_lanes,
    lay_week, pack, week_start,
};
use crate::model::base::{Id, ModelError};
use crate::model::time::{DAY_MS, Date, Instant, Weekday, WorkCalendar, Zone};

const M: i64 = 1_000;

fn id(text: &str) -> Id {
    Id::new(text)
}

fn march(day: i8) -> Date {
    Date::new(2026, 3, day).unwrap()
}

fn day(d: i8) -> i64 {
    march(d).day_number()
}

fn task(name: &str, from: i8, to: i8) -> Task {
    Task::days(id(name), name, march(from), march(to))
}

fn work(name: &str, task: &str, minutes: u32) -> Assignment {
    Assignment::work(id(name), id(task), id("ana"), minutes)
}

fn share(name: &str, task: &str, permille: u32) -> Assignment {
    Assignment::share(id(name), id(task), id("ana"), permille)
}

/// Monday 2 March 2026 to the week after; Ana works 480 minutes a day.
fn plan(tasks: Vec<Task>, assignments: Vec<Assignment>) -> Plan {
    let ana = Resource::new(id("ana"), "Ana", 480);
    let plan = Plan::new(tasks, Vec::new()).unwrap();
    plan.with_resources(vec![ana], assignments).unwrap()
}

fn loads(plan: &Plan) -> Loads {
    Loads::new(plan, &Zone::utc(), &WorkCalendar::default())
}

fn days(plan: &Plan, loads: &Loads, from: i8, count: i64) -> Vec<[i64; 2]> {
    (day(from)..day(from) + count)
        .map(|d| {
            let b = loads.bucket(plan, 0, d, d + 1);
            [b.load, b.capacity]
        })
        .collect()
}

#[test]
fn plv_working_days_are_counted_without_walking() {
    let calendar = WorkCalendar::default().holiday(march(4)).holiday(march(7));
    // 2 to 15 March: ten weekdays, less the holiday on Wednesday; the one on Saturday is none.
    assert_eq!(calendar.working_days(march(2), march(16)), 9);
    assert_eq!(calendar.working_days(march(4), march(5)), 0);
    assert_eq!(calendar.working_days(march(7), march(9)), 0);
    assert_eq!(calendar.working_days(march(9), march(2)), 0);
    let by_walking = (day(1)..day(29))
        .filter(|&d| calendar.is_working(Date::from_day_number(d).unwrap()))
        .count() as i64;
    assert_eq!(calendar.working_days(march(1), march(29)), by_walking);
}

#[test]
fn plv005_plv006_work_is_spread_exactly_over_working_days() {
    // Thursday to Tuesday: four working days (5, 6, 9, 10), 10 minutes: 2.5 each.
    let plan = plan(vec![task("a", 5, 11)], vec![work("1", "a", 10)]);
    let loads = loads(&plan);
    let load: Vec<i64> = days(&plan, &loads, 5, 6).iter().map(|d| d[0]).collect();
    assert_eq!(load, [2_500, 2_500, 0, 0, 2_500, 2_500]);
    let thirds = self::plan(vec![task("a", 2, 5)], vec![work("1", "a", 10)]);
    let got = days(&thirds, &self::loads(&thirds), 2, 3);
    assert_eq!(
        got.iter().map(|d| d[0]).collect::<Vec<_>>(),
        [3_333, 3_333, 3_334]
    );
}

#[test]
fn plv007_plv009_overlap_within_capacity_is_no_conflict_and_more_is() {
    // Half a day each on two overlapping tasks fills Tuesday; 61 minutes more are too much.
    let tasks = vec![task("a", 2, 4), task("b", 3, 5), task("c", 3, 4)];
    let mut assignments = vec![share("1", "a", 500), share("2", "b", 500)];
    let full = plan(tasks.clone(), assignments.clone());
    let tuesday = loads(&full).bucket(&full, 0, day(3), day(4));
    assert_eq!((tuesday.load, tuesday.capacity), (480 * M, 480 * M));
    assert!(!tuesday.is_over());
    assignments.push(work("3", "c", 61));
    let over = plan(tasks, assignments);
    let loads = loads(&over);
    let tuesday = loads.bucket(&over, 0, day(3), day(4));
    assert_eq!((tuesday.load, tuesday.over_days), (541 * M, 1));
    let causes = loads.causes(&over, 0, day(3), day(4));
    let causes: Vec<_> = causes.iter().map(|c| (c.task, c.load / M)).collect();
    assert_eq!(causes, [(0, 240), (1, 240), (2, 61)]);
}

#[test]
fn plv007_rounded_parts_make_no_false_conflict() {
    // Three times 480 minutes over three days: 1440 thousandths-exact, never above 480.
    let tasks = vec![task("a", 2, 5)];
    let parts = ["1", "2", "3"].map(|n| work(n, "a", 480)).to_vec();
    let plan = plan(tasks, parts);
    let week = loads(&plan).bucket(&plan, 0, day(2), day(9));
    assert_eq!(
        (week.load, week.capacity, week.over_days),
        (1_440 * M, 2_400 * M, 0)
    );
}

#[test]
fn plv008_a_week_keeps_the_conflict_of_a_day() {
    let plan = plan(vec![task("a", 2, 3)], vec![work("1", "a", 600)]);
    let week = loads(&plan).bucket(&plan, 0, day(2), day(9));
    assert_eq!(
        (week.load, week.capacity, week.over_days),
        (600 * M, 2_400 * M, 1)
    );
}

#[test]
fn plv005_a_task_without_working_days_keeps_its_work() {
    // Saturday and Sunday.
    let plan = plan(
        vec![task("a", 7, 9)],
        vec![work("1", "a", 120), share("2", "a", 1_000)],
    );
    let loads = loads(&plan);
    assert_eq!(days(&plan, &loads, 7, 2), [[60 * M, 0], [60 * M, 0]]);
    assert_eq!(loads.bucket(&plan, 0, day(7), day(9)).over_days, 2);
}

#[test]
fn plv001_a_resource_has_holidays_of_its_own() {
    let leave = WorkCalendar::default().holiday(march(3));
    let ana = Resource::new(id("ana"), "Ana", 480).calendar(leave);
    let plan = Plan::new(vec![task("a", 2, 5)], Vec::new()).unwrap();
    let plan = plan
        .with_resources(vec![ana], vec![work("1", "a", 100)])
        .unwrap();
    let loads = loads(&plan);
    assert_eq!(
        days(&plan, &loads, 2, 3),
        [[50 * M, 480 * M], [0, 0], [50 * M, 480 * M]]
    );
}

#[test]
fn plv004_timed_tasks_take_the_dates_of_the_zone_across_a_clock_change() {
    let at = |text| Instant::parse(text).unwrap();
    // In Berlin: all of Sunday 29 March, which has 23 hours.
    let timed = Task::timed(
        id("a"),
        "a",
        at("2026-03-28T23:00:00Z"),
        at("2026-03-29T22:00:00Z"),
    );
    let plan = plan(vec![timed], vec![work("1", "a", 90)]);
    let berlin = Zone::new("Europe/Berlin").unwrap();
    let every = WorkCalendar::new(&Weekday::ALL);
    let loads = Loads::new(&plan, &berlin, &every);
    assert_eq!(
        days(&plan, &loads, 28, 3)
            .iter()
            .map(|d| d[0])
            .collect::<Vec<_>>(),
        [0, 90 * M, 0]
    );
    // In UTC it starts on the 28th, so it takes two days.
    let loads = Loads::new(&plan, &Zone::utc(), &every);
    assert_eq!(
        days(&plan, &loads, 28, 2)
            .iter()
            .map(|d| d[0])
            .collect::<Vec<_>>(),
        [45 * M, 45 * M]
    );
}

#[test]
fn plv010_milestones_and_tasks_without_time_load_nothing() {
    let tasks = vec![
        Task::milestone(id("m"), "m", march(2)),
        Task::group(id("g"), "g"),
    ];
    let plan = plan(tasks, vec![work("1", "m", 60), work("2", "g", 60)]);
    let loads = loads(&plan);
    assert_eq!(loads.without_days(0), 2);
    assert_eq!(loads.bucket(&plan, 0, day(1), day(9)).load, 0);
}

#[test]
fn plv001_plv002_bad_resources_and_assignments_are_refused() {
    let base = || Plan::new(vec![task("a", 2, 3)], Vec::new()).unwrap();
    let ana = |minutes| Resource::new(id("ana"), "Ana", minutes);
    let fail =
        |r: Vec<Resource>, a: Vec<Assignment>| base().with_resources(r, a).unwrap_err().code();
    assert_eq!(fail(vec![ana(1), ana(1)], vec![]), "duplicate_id");
    assert_eq!(fail(vec![ana(0)], vec![]), "invalid_capacity");
    assert_eq!(fail(vec![ana(1_441)], vec![]), "invalid_capacity");
    let twice = vec![work("1", "a", 1), work("1", "a", 1)];
    assert_eq!(fail(vec![ana(480)], twice), "duplicate_id");
    assert_eq!(fail(vec![ana(480)], vec![work("1", "x", 1)]), "unknown_id");
    assert_eq!(fail(vec![], vec![work("1", "a", 1)]), "unknown_id");
    for bad in [
        work("1", "a", 0),
        share("1", "a", 0),
        share("1", "a", 10_001),
    ] {
        assert_eq!(fail(vec![ana(480)], vec![bad]), "invalid_units");
    }
    assert_eq!(
        base().with_resources(vec![ana(0)], vec![]).unwrap_err(),
        ModelError::InvalidCapacity { index: 0 }
    );
}

#[test]
fn plv001_an_accepted_change_keeps_the_resources() {
    let plan = plan(
        vec![task("a", 2, 3), task("b", 3, 4)],
        vec![work("1", "a", 60)],
    );
    let link = PlanChange::Link(Dependency::new(id("d"), id("a"), id("b")));
    let next = plan.applied(&link).unwrap();
    assert_eq!(next.resources(), plan.resources());
    assert_eq!(next.assignments(), plan.assignments());
    assert_eq!(next.assigned(), [[0, 0]]);
}

#[test]
fn plv030_weeks_start_where_the_host_says() {
    // 4 March 2026 is a Wednesday.
    assert_eq!(week_start(day(4), 0), day(2));
    assert_eq!(week_start(day(4), 6), day(1));
    assert_eq!(week_start(day(4), 5), day(4) - 4);
    assert_eq!(week_start(day(2), 0), day(2));
    let before_1970 = Date::new(1969, 12, 31).unwrap().day_number();
    assert_eq!(week_start(before_1970, 0), before_1970 - 2);
}

#[test]
fn plv031_plv032_a_week_packs_bars_and_counts_the_hidden() {
    let ranges = Spans::new(vec![(-2, 2, 0), (0, 1, 1), (1, 9, 2), (1, 2, 3), (3, 4, 4)]);
    let week = lay_week(&ranges.overlapping(0, 7), 0, 2);
    let bars: Vec<_> = week
        .bars
        .iter()
        .map(|b| (b.what, b.column, b.length, b.lane, b.before, b.after))
        .collect();
    // Day 1 has three, so it has a bar on one line only; the other days keep both.
    assert_eq!(
        bars,
        [
            (0, 0, 2, 0, true, false),
            (1, 0, 1, 1, false, false),
            (4, 3, 1, 0, false, false)
        ]
    );
    assert_eq!(
        week.days.each_ref().map(|d| d.hidden),
        [0, 2, 1, 1, 1, 1, 1]
    );
    assert_eq!(week.days[1].all, [0, 2, 3]);
    let roomy = lay_week(&ranges.overlapping(0, 7), 0, 3);
    assert_eq!(roomy.bars.len(), 5);
    assert!(roomy.days.iter().all(|d| d.hidden == 0));
}

#[test]
fn plv054_spans_find_a_long_range_that_began_long_before() {
    let mut items: Vec<_> = (0..1_000).map(|i| (i, i + 1, i as usize)).collect();
    items.push((-5, 5_000, 1_000));
    let spans = Spans::new(items);
    let found: Vec<usize> = spans.overlapping(500, 502).iter().map(|s| s.2).collect();
    assert_eq!(found, [1_000, 500, 501]);
    assert_eq!(spans.extent(), Some([-5, 5_000]));
    assert!(spans.overlapping(6_000, 6_001).is_empty());
}

#[test]
fn plv040_plv041_lanes_and_rows() {
    let tasks = vec![
        Task::group(id("p"), "Phase"),
        task("a", 2, 6).parent(id("p")),
        task("b", 4, 9).parent(id("p")),
        task("c", 6, 8).parent(id("p")),
        Task::milestone(id("m"), "Ship", march(20)),
    ];
    let plan = Plan::new(tasks, Vec::new()).unwrap();
    let lanes = default_lanes(&plan);
    let lane = |title: &str, tasks: &[&str]| Lane {
        title: title.to_owned(),
        tasks: tasks.iter().map(|t| id(t)).collect(),
    };
    assert_eq!(lanes, [lane("Phase", &["a", "b", "c"]), lane("", &["m"])]);
    let schedule = plan.schedule(&Zone::utc());
    let rows = pack(&plan, &schedule, &lanes, [DAY_MS, 3 * DAY_MS]);
    let shown: Vec<(usize, Vec<usize>)> = rows
        .iter()
        .map(|r| (r.lane, r.marks.iter().map(|m| m.task).collect()))
        .collect();
    // c starts when a has ended, so it shares its row.
    assert_eq!(shown, [(0, vec![1, 3]), (0, vec![2]), (1, vec![4])]);
    assert_eq!(rows[2].marks[0].end_ms, (day(20) + 3) * DAY_MS);
    // A mark that needs more room than the task is long pushes the next one down.
    let wide = pack(&plan, &schedule, &lanes, [6 * DAY_MS, DAY_MS]);
    assert_eq!(wide.len(), 4);
}
