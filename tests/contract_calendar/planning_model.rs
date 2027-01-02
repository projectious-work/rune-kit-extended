//! `planning-views@v3`: resources, loads, lanes and changes of work, without a window (J1, J3, J4,
//! J8).

use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::plan::{
    Assignment, Bucket, Lane, Loads, Part, Plan, PlanChange, Resource, Task, Timing, TreePlace,
    Units, WorkChange, default_lanes, pack,
};
use rune_kit_extended::model::time::{DAY_MS, Weekday, WorkCalendar, Zone};

use crate::bench::{berlin, day, wall};

const MONDAY: &str = "2026-03-02";
const FRIDAY: &str = "2026-03-06";

pub fn id(text: &str) -> Id {
    Id::new(text)
}

/// A task of days; `end` is the day after the last one.
pub fn days(name: &str, start: &str, end: &str) -> Task {
    Task::days(id(name), format!("#{name}"), day(start), day(end))
}

pub fn work(name: &str, task: &str, resource: &str, minutes: u32) -> Assignment {
    Assignment::work(id(name), id(task), id(resource), minutes)
}

pub fn share(name: &str, task: &str, resource: &str, permille: u32) -> Assignment {
    Assignment::share(id(name), id(task), id(resource), permille)
}

/// Someone who works eight hours a day.
pub fn person(name: &str) -> Resource {
    Resource::new(id(name), format!("%{name}"), 480)
}

/// Monday to Friday.
pub fn office() -> WorkCalendar {
    WorkCalendar::new(&[
        Weekday::Monday,
        Weekday::Tuesday,
        Weekday::Wednesday,
        Weekday::Thursday,
        Weekday::Friday,
    ])
}

fn plan(tasks: Vec<Task>, people: Vec<Resource>, all: Vec<Assignment>) -> Result<Plan, ModelError> {
    Plan::new(tasks, Vec::new())
        .unwrap()
        .with_resources(people, all)
}

/// A plan of one person.
fn of_ann(tasks: Vec<Task>, all: Vec<Assignment>) -> Plan {
    plan(tasks, vec![person("ann")], all).unwrap()
}

/// What the first resource has on one day and the days after it.
fn bucket(plan: &Plan, from: &str, count: i64) -> Bucket {
    let loads = Loads::new(plan, &berlin(), &office());
    let from = day(from).day_number();
    loads.bucket(plan, 0, from, from + count)
}

/// The load of each of these days in thousandths of a minute.
fn day_loads(plan: &Plan, from: &str, count: i64) -> Vec<i64> {
    let first = day(from).day_number();
    let loads = Loads::new(plan, &berlin(), &office());
    let one = |day| loads.bucket(plan, 0, day, day + 1).load;
    (first..first + count).map(one).collect()
}

fn code(result: Result<Plan, ModelError>) -> &'static str {
    result.map_or_else(|error| error.code(), |_| "fine")
}

/// `PLV-001`, J4: identity, name, capacity of 1 to 1,440 minutes and a calendar of its own.
#[test]
fn plv001_a_plan_holds_resources() {
    let own = WorkCalendar::new(&[Weekday::Saturday]);
    let ann = person("ann").calendar(own.clone());
    let plan_of = |capacity| {
        let people = vec![ann.clone(), Resource::new(id("bo"), "%bo", capacity)];
        plan(
            vec![days("t", MONDAY, FRIDAY)],
            people,
            vec![work("a", "t", "ann", 60)],
        )
    };
    let full = plan_of(1_440).unwrap();
    let first = &full.resources()[0];
    assert_eq!(
        (first.id(), first.name(), first.capacity()),
        (&id("ann"), "%ann", 480)
    );
    assert_eq!(first.work_calendar(), Some(&own));
    assert_eq!(full.resources()[1].work_calendar(), None);
    assert_eq!(full.tasks().len(), 1);
    assert_eq!(full.assignments()[0].id(), &id("a"));
    assert!(plan_of(1).is_ok());
    assert!(matches!(
        plan_of(0),
        Err(ModelError::InvalidCapacity { index: 1 })
    ));
    assert!(matches!(
        plan_of(1_441),
        Err(ModelError::InvalidCapacity { index: 1 })
    ));
    assert_eq!(code(plan_of(0)), "invalid_capacity");
}

/// `PLV-002`, J4: work of 1 to 60,000,000 minutes, a share of 1 to 10,000 thousandths.
#[test]
fn plv002_an_assignment_names_task_resource_and_units() {
    let one = share("s", "t", "ann", 250);
    assert_eq!((one.task(), one.resource()), (&id("t"), &id("ann")));
    assert_eq!(one.units(), Units::Share { permille: 250 });
    assert_eq!(
        work("w", "t", "ann", 90).units(),
        Units::Work { minutes: 90 }
    );

    let with = |second: Assignment| {
        let all = vec![work("first", "t", "ann", 60), second];
        plan(vec![days("t", MONDAY, FRIDAY)], vec![person("ann")], all)
    };
    for fits in [1, 60_000_000] {
        assert!(with(work("w", "t", "ann", fits)).is_ok(), "{fits} minutes");
    }
    for fits in [1, 10_000] {
        assert!(
            with(share("s", "t", "ann", fits)).is_ok(),
            "{fits} thousandths"
        );
    }
    for bad in [work("w", "t", "ann", 0), work("w", "t", "ann", 60_000_001)] {
        assert!(matches!(
            with(bad),
            Err(ModelError::InvalidUnits { index: 1 })
        ));
    }
    for bad in [share("s", "t", "ann", 0), share("s", "t", "ann", 10_001)] {
        assert_eq!(code(with(bad)), "invalid_units");
    }
}

/// `PLV-002`, J4: each new error has its code and names the identity.
#[test]
fn plv002_unknown_and_double_items_are_refused() {
    let with = |people: Vec<Resource>, all: Vec<Assignment>| {
        plan(vec![days("t", MONDAY, FRIDAY)], people, all)
    };
    let ann = || vec![person("ann")];
    let twice = with(vec![person("ann"), person("ann")], Vec::new());
    assert!(matches!(twice, Err(ModelError::DuplicateId { id: one }) if one == id("ann")));
    let twice = with(
        ann(),
        vec![work("a", "t", "ann", 1), share("a", "t", "ann", 1)],
    );
    assert!(matches!(twice, Err(ModelError::DuplicateId { id: one }) if one == id("a")));
    let nobody = with(ann(), vec![work("a", "t", "bo", 1)]);
    assert!(matches!(nobody, Err(ModelError::UnknownId { id: one }) if one == id("bo")));
    let nothing = with(ann(), vec![work("a", "gone", "ann", 1)]);
    assert!(matches!(nothing, Err(ModelError::UnknownId { id: one }) if one == id("gone")));
}

/// `PLV-003`: a task from nine to five takes nobody's time by itself, and no more than is assigned.
#[test]
fn plv003_elapsed_time_is_no_work() {
    let zone = berlin();
    let task = || {
        Task::timed(
            id("t"),
            "#t",
            wall(&zone, MONDAY, 540),
            wall(&zone, MONDAY, 1_020),
        )
    };
    assert_eq!(day_loads(&of_ann(vec![task()], Vec::new()), MONDAY, 1), [0]);
    let hour = of_ann(vec![task()], vec![work("a", "t", "ann", 60)]);
    assert_eq!(day_loads(&hour, MONDAY, 1), [60_000]);
}

/// `PLV-004`: the days of a timed task are those that the clock of the zone shows.
#[test]
fn plv004_the_zone_decides_the_days() {
    // 23:30 to 00:30 in UTC on 3 and 4 March is 00:30 to 01:30 on the 4th in Berlin.
    let utc = Zone::utc();
    let late = Task::timed(
        id("t"),
        "#t",
        wall(&utc, "2026-03-03", 1_410),
        wall(&utc, "2026-03-04", 30),
    );
    let plan = of_ann(vec![late], vec![work("a", "t", "ann", 60)]);
    assert_eq!(day_loads(&plan, "2026-03-03", 3), [0, 60_000, 0]);
    let loads = Loads::new(&plan, &utc, &office());
    let third = day("2026-03-03").day_number();
    assert_eq!(loads.bucket(&plan, 0, third, third + 1).load, 30_000);
    assert_eq!(loads.bucket(&plan, 0, third + 1, third + 2).load, 30_000);
}

/// `PLV-004`: in Berlin 29 March has 23 and 25 October 25 hours; each is one day.
#[test]
fn plv004_a_change_of_the_clock_keeps_the_days() {
    let zone = berlin();
    let always = person("ann").calendar(WorkCalendar::new(&Weekday::ALL));
    for (before, after) in [("2026-03-28", "2026-03-30"), ("2026-10-24", "2026-10-26")] {
        let long = Task::timed(
            id("t"),
            "#t",
            wall(&zone, before, 1_380),
            wall(&zone, after, 60),
        );
        let plan = plan(
            vec![long],
            vec![always.clone()],
            vec![work("a", "t", "ann", 300)],
        )
        .unwrap();
        // 300 minutes over three days.
        assert_eq!(
            day_loads(&plan, before, 4),
            [100_000, 100_000, 100_000, 0],
            "{before}"
        );
        let whole = plan_of_days(before, after, always.clone());
        assert_eq!(
            day_loads(&whole, before, 3),
            [150_000, 150_000, 0],
            "{before}"
        );
    }
}

fn plan_of_days(from: &str, to: &str, who: Resource) -> Plan {
    plan(
        vec![days("t", from, to)],
        vec![who],
        vec![work("a", "t", "ann", 300)],
    )
    .unwrap()
}

/// `PLV-005`, J1: only working days, those of the resource before those of the view.
#[test]
fn plv005_working_days_carry_the_load() {
    // Friday to Monday: two working days of the office.
    let plan_one = of_ann(
        vec![days("t", FRIDAY, "2026-03-10")],
        vec![work("a", "t", "ann", 960)],
    );
    assert_eq!(day_loads(&plan_one, FRIDAY, 5), [480_000, 0, 0, 480_000, 0]);
    let weekend = person("ann").calendar(WorkCalendar::new(&[Weekday::Saturday, Weekday::Sunday]));
    let task = || vec![days("t", FRIDAY, "2026-03-10")];
    let other = plan(task(), vec![weekend], vec![work("a", "t", "ann", 960)]).unwrap();
    assert_eq!(day_loads(&other, FRIDAY, 5), [0, 480_000, 480_000, 0, 0]);
    let free = person("ann").calendar(office().holiday(day(FRIDAY)));
    let holiday = plan(task(), vec![free], vec![share("a", "t", "ann", 500)]).unwrap();
    assert_eq!(day_loads(&holiday, FRIDAY, 5), [0, 0, 0, 240_000, 0]);
}

/// `PLV-005`: a task on a weekend only spreads its work over all its days, a share gives nothing.
#[test]
fn plv005_without_a_working_day() {
    let weekend = || vec![days("t", "2026-03-07", "2026-03-09")];
    let plan = of_ann(weekend(), vec![work("a", "t", "ann", 100)]);
    assert_eq!(day_loads(&plan, FRIDAY, 4), [0, 50_000, 50_000, 0]);
    let plan = of_ann(weekend(), vec![share("a", "t", "ann", 1_000)]);
    assert_eq!(day_loads(&plan, FRIDAY, 4), [0, 0, 0, 0]);
}

/// `PLV-006`: 100 minutes over three days: floor(100000/3) = 33333, floor(200000/3) - 33333 = 33333,
/// 100000 - 66666 = 33334.
#[test]
fn plv006_the_days_add_up_to_the_work() {
    let plan = of_ann(
        vec![days("t", MONDAY, "2026-03-05")],
        vec![work("a", "t", "ann", 100)],
    );
    assert_eq!(day_loads(&plan, MONDAY, 3), [33_333, 33_333, 33_334]);
    // 1000/7 = 142.857…, 285.71, 428.57, 571.43, 714.29, 857.14, 1000, over two weekends.
    let plan = of_ann(
        vec![days("t", MONDAY, "2026-03-11")],
        vec![work("a", "t", "ann", 1)],
    );
    assert_eq!(
        day_loads(&plan, MONDAY, 9),
        [142, 143, 143, 143, 143, 0, 0, 143, 143]
    );
    assert_eq!(bucket(&plan, MONDAY, 9).load, 1_000);
}

/// `PLV-006`: a share of 500 thousandths of 480 minutes is 240 minutes on each day; 10,000
/// thousandths are ten times the capacity.
#[test]
fn plv006_a_share_is_the_same_each_day() {
    let task = || vec![days("t", MONDAY, "2026-03-04")];
    let half = of_ann(task(), vec![share("a", "t", "ann", 500)]);
    assert_eq!(day_loads(&half, MONDAY, 3), [240_000, 240_000, 0]);
    let most = of_ann(task(), vec![share("a", "t", "ann", 10_000)]);
    assert_eq!(day_loads(&most, MONDAY, 1), [4_800_000]);
    let least = of_ann(task(), vec![share("a", "t", "ann", 1)]);
    assert_eq!(day_loads(&least, MONDAY, 1), [480]);
}

/// `PLV-007`, J1: 1442 minutes over three days are 480.67 a day, which is 480 in whole minutes;
/// 1443 are 481.
#[test]
fn plv007_over_allocated_from_the_first_whole_minute() {
    let over = |minutes| {
        let task = vec![days("t", MONDAY, "2026-03-05")];
        bucket(
            &of_ann(task, vec![work("a", "t", "ann", minutes)]),
            MONDAY,
            1,
        )
    };
    let fits = over(1_442);
    assert_eq!(
        (fits.capacity, fits.over_days, fits.is_over()),
        (480_000, 0, false)
    );
    let full = over(1_443);
    assert_eq!(
        (full.load, full.over_days, full.is_over()),
        (481_000, 1, true)
    );
}

/// `PLV-007`, J1: a day off has no capacity; two tasks at once that fit are no conflict.
#[test]
fn plv007_days_off_and_tasks_at_once() {
    let at_once = of_ann(
        vec![days("t", MONDAY, FRIDAY), days("u", MONDAY, FRIDAY)],
        vec![share("a", "t", "ann", 500), share("b", "u", "ann", 500)],
    );
    let monday = bucket(&at_once, MONDAY, 1);
    assert_eq!(
        (monday.load, monday.capacity, monday.is_over()),
        (480_000, 480_000, false)
    );
    assert_eq!(bucket(&at_once, "2026-03-07", 2).capacity, 0);
    let saturday = of_ann(
        vec![days("t", "2026-03-07", "2026-03-08")],
        vec![work("a", "t", "ann", 1)],
    );
    let saturday = bucket(&saturday, "2026-03-07", 1);
    assert_eq!((saturday.capacity, saturday.is_over()), (0, true));
}

/// `PLV-008`, J1: nine hours on one day stay a conflict in a week with room for 31 hours more.
#[test]
fn plv008_a_week_keeps_the_conflict_of_a_day() {
    let plan = of_ann(
        vec![
            days("t", MONDAY, "2026-03-03"),
            days("u", FRIDAY, "2026-03-07"),
        ],
        vec![work("a", "t", "ann", 540), work("b", "u", "ann", 60)],
    );
    let week = bucket(&plan, MONDAY, 7);
    assert_eq!((week.load, week.capacity), (600_000, 5 * 480_000));
    assert_eq!((week.over_days, week.is_over()), (1, true));
    assert!(!bucket(&plan, "2026-03-03", 6).is_over());
}

/// `PLV-009`: who loads a day or a week, each with task and amount.
#[test]
fn plv009_the_causes_of_a_load() {
    let plan = of_ann(
        vec![
            days("t", MONDAY, "2026-03-04"),
            days("u", "2026-03-03", "2026-03-04"),
            days("v", FRIDAY, "2026-03-07"),
        ],
        vec![
            work("a", "t", "ann", 120),
            share("b", "u", "ann", 500),
            work("c", "v", "ann", 30),
        ],
    );
    let loads = Loads::new(&plan, &berlin(), &office());
    let first = day(MONDAY).day_number();
    let causes = |from, to| {
        let mut all: Vec<_> = loads
            .causes(&plan, 0, from, to)
            .iter()
            .map(|c| (c.assignment, c.task, c.load))
            .collect();
        all.sort_unstable();
        all
    };
    assert_eq!(causes(first, first + 1), [(0, 0, 60_000)]);
    assert_eq!(
        causes(first + 1, first + 2),
        [(0, 0, 60_000), (1, 1, 240_000)]
    );
    assert_eq!(
        causes(first, first + 7),
        [(0, 0, 120_000), (1, 1, 240_000), (2, 2, 30_000)]
    );
    assert_eq!(causes(first + 2, first + 3), []);
}

/// `PLV-010`: a task without a time and a milestone load nothing and are counted.
#[test]
fn plv010_assignments_without_days_are_counted() {
    let plan = of_ann(
        vec![
            days("t", MONDAY, "2026-03-03"),
            Task::milestone(id("m"), "#m", day(MONDAY)),
            Task::group(id("none"), "#none"),
        ],
        vec![
            work("a", "t", "ann", 60),
            work("b", "m", "ann", 60),
            share("c", "none", "ann", 500),
        ],
    );
    assert_eq!(bucket(&plan, MONDAY, 7).load, 60_000);
    let loads = Loads::new(&plan, &berlin(), &office());
    assert_eq!(loads.without_days(0), 2);
}

/// `PLV-010`: a phase with parts on Monday and Thursday spans four days: 400 minutes, 100 each.
#[test]
fn plv010_a_summary_task_loads_the_days_it_spans() {
    let plan = of_ann(
        vec![
            Task::group(id("phase"), "#phase"),
            days("t", MONDAY, "2026-03-03").parent(id("phase")),
            days("u", "2026-03-05", FRIDAY).parent(id("phase")),
        ],
        vec![work("a", "phase", "ann", 400)],
    );
    assert_eq!(
        day_loads(&plan, MONDAY, 5),
        [100_000, 100_000, 100_000, 100_000, 0]
    );
    assert_eq!(Loads::new(&plan, &berlin(), &office()).without_days(0), 0);
}

/// Two phases, one with a phase in it, and two tasks below none.
pub fn phases() -> Vec<Task> {
    vec![
        Task::group(id("build"), "#build"),
        days("walls", MONDAY, FRIDAY).parent(id("build")),
        Task::group(id("inside"), "#inside").parent(id("build")),
        days("paint", FRIDAY, "2026-03-12").parent(id("inside")),
        Task::milestone(id("ready"), "#ready", day("2026-03-12")).parent(id("build")),
        Task::group(id("garden"), "#garden"),
        days("trees", "2026-03-09", "2026-03-13").parent(id("garden")),
        days("taxes", MONDAY, "2026-03-04"),
        Task::milestone(id("party"), "#party", day("2026-03-20")),
    ]
}

fn lanes_of(lanes: &[Lane]) -> Vec<(String, Vec<String>)> {
    let name = |id: &Id| id.as_str().to_owned();
    lanes
        .iter()
        .map(|lane| (lane.title.clone(), lane.tasks.iter().map(name).collect()))
        .collect()
}

/// `PLV-040`, J3: a lane for each top phase with what has no parts below it, and one for the rest.
#[test]
fn plv040_lanes_from_the_phases() {
    let plan = Plan::new(phases(), Vec::new()).unwrap();
    let lanes = lanes_of(&default_lanes(&plan));
    assert_eq!(lanes.len(), 3);
    assert_eq!(lanes[0].0, "#build");
    assert_eq!(lanes[0].1, ["walls", "paint", "ready"]);
    assert_eq!((lanes[1].0.as_str(), lanes[1].1.len()), ("#garden", 1));
    assert_eq!(lanes[2].1, ["taxes", "party"]);
}

fn rows(tasks: Vec<Task>, least: [i64; 2]) -> Vec<Vec<usize>> {
    let all = tasks.iter().map(|t| t.id().clone()).collect();
    let lanes = vec![Lane {
        title: "one".to_owned(),
        tasks: all,
    }];
    let plan = Plan::new(tasks, Vec::new()).unwrap();
    let rows = pack(&plan, &plan.schedule(&berlin()), &lanes, least);
    rows.iter()
        .map(|row| row.marks.iter().map(|m| m.task).collect())
        .collect()
}

/// `PLV-041`, J3: in the order of their start, each in the first row that is free.
#[test]
fn plv041_tasks_are_packed_into_rows() {
    // By start: c (2nd), a (3rd), d (4th), b (6th). c and a overlap, d overlaps both, b follows c.
    let tasks = vec![
        days("a", "2026-03-03", "2026-03-10"),
        days("b", "2026-03-06", "2026-03-08"),
        days("c", MONDAY, "2026-03-05"),
        days("d", "2026-03-04", "2026-03-06"),
    ];
    assert_eq!(rows(tasks, [1, 1]), [vec![2, 1], vec![0], vec![3]]);
}

/// `PLV-041`: a mark takes the width it is drawn with: three days keep the next task away.
#[test]
fn plv041_a_mark_takes_its_drawn_width() {
    let short = || {
        vec![
            days("a", MONDAY, "2026-03-03"),
            days("b", "2026-03-04", "2026-03-05"),
        ]
    };
    assert_eq!(rows(short(), [DAY_MS, DAY_MS]), [vec![0, 1]]);
    assert_eq!(rows(short(), [3 * DAY_MS, DAY_MS]), [vec![0], vec![1]]);
}

/// `PLV-040`: a task that a lane names but the plan does not have is left out.
#[test]
fn plv040_unknown_tasks_of_a_lane_are_left_out() {
    let plan = Plan::new(vec![days("a", MONDAY, FRIDAY)], Vec::new()).unwrap();
    let lanes = vec![Lane {
        title: "mine".to_owned(),
        tasks: vec![id("gone"), id("a")],
    }];
    let rows = pack(&plan, &plan.schedule(&berlin()), &lanes, [1, 1]);
    assert_eq!(rows.iter().map(|r| r.marks.len()).sum::<usize>(), 1);
}

fn two_people() -> Plan {
    let tasks = vec![days("t", MONDAY, FRIDAY), days("u", FRIDAY, "2026-03-07")];
    let all = vec![work("a", "t", "ann", 480), share("b", "u", "bo", 500)];
    plan(tasks, vec![person("ann"), person("bo")], all).unwrap()
}

/// What a plan holds, its assignments without their order.
fn content(plan: &Plan) -> (Vec<Task>, Vec<Resource>, Vec<String>) {
    let mut all: Vec<_> = plan
        .assignments()
        .iter()
        .map(|a| format!("{a:?}"))
        .collect();
    all.sort();
    (plan.tasks().to_vec(), plan.resources().to_vec(), all)
}

/// `PLV-072`, J8: each kind of change is applied, and its inverse restores the plan.
#[test]
fn plv072_a_change_and_its_inverse() {
    let plan = two_people();
    let old = plan.assignments()[0].clone();
    let time = |start: &str, end: &str| Timing::Days {
        start: day(start),
        end: day(end),
    };
    let moved = PlanChange::Time {
        task: id("t"),
        before: time(MONDAY, FRIDAY),
        after: time("2026-03-09", "2026-03-13"),
    };
    let given = old.clone().given_to(id("bo"));
    let less = old.clone().taking(Units::Work { minutes: 420 });
    let changes: [(WorkChange, &str); 5] = [
        (WorkChange::from(moved), "t"),
        (WorkChange::Assign(share("new", "t", "bo", 1_000)), "t"),
        (WorkChange::Unassign(old.clone()), "t"),
        (
            WorkChange::Reassign {
                before: old.clone(),
                after: given.clone(),
            },
            "t",
        ),
        (
            WorkChange::Reassign {
                before: old.clone(),
                after: less.clone(),
            },
            "t",
        ),
    ];
    let mut after = Vec::new();
    for (change, task) in &changes {
        assert_eq!(change.tasks(), [&id(task)]);
        let next = plan.worked(change).unwrap();
        assert_ne!(content(&next), content(&plan), "{change:?}");
        let back = next.worked(&change.inverse()).unwrap();
        assert_eq!(content(&back), content(&plan), "{change:?}");
        after.push(next);
    }
    assert_eq!(
        after[0].task(&id("t")).unwrap().timing(),
        Some(time("2026-03-09", "2026-03-13"))
    );
    assert_eq!(after[1].assignments().len(), 3);
    assert!(after[2].assignment(&id("a")).is_none());
    assert_eq!(after[3].assignment(&id("a")), Some(&given));
    assert_eq!(given.units(), Units::Work { minutes: 480 });
    assert_eq!(after[4].assignment(&id("a")), Some(&less));
    assert_eq!(less.resource(), &id("ann"));
}

/// `PLV-072`: the checks of a new plan hold; an error leaves the plan as it is.
#[test]
fn plv072_a_bad_change_gives_its_error() {
    let plan = two_people();
    let before = content(&plan);
    let old = plan.assignments()[0].clone();
    let nobody = old.clone().given_to(id("cy"));
    let nothing = old.clone().taking(Units::Work { minutes: 0 });
    let cases = [
        (WorkChange::Assign(work("a", "t", "bo", 1)), "duplicate_id"),
        (WorkChange::Assign(work("n", "gone", "bo", 1)), "unknown_id"),
        (
            WorkChange::Assign(share("n", "t", "bo", 10_001)),
            "invalid_units",
        ),
        (
            WorkChange::Unassign(work("gone", "t", "ann", 1)),
            "unknown_id",
        ),
        (
            WorkChange::Reassign {
                before: old.clone(),
                after: nobody,
            },
            "unknown_id",
        ),
        (
            WorkChange::Reassign {
                before: old,
                after: nothing,
            },
            "invalid_units",
        ),
    ];
    for (change, expected) in cases {
        assert_eq!(code(plan.worked(&change)), expected, "{change:?}");
    }
    assert_eq!(content(&plan), before);
}

/// `PLV-062`, `PLV-072`: a change of the place in the plan keeps people, work and days.
#[test]
fn plv072_a_change_of_the_plan_keeps_the_work() {
    let plan = plan(
        phases(),
        vec![person("ann")],
        vec![work("a", "taxes", "ann", 60)],
    )
    .unwrap();
    let before = plan.place_of(&id("taxes")).unwrap();
    let after = TreePlace {
        parent: Some(id("garden")),
        before: None,
    };
    let change = WorkChange::from(PlanChange::Place {
        task: id("taxes"),
        before,
        after,
    });
    let next = plan.worked(&change).unwrap();
    let taxes = next.task(&id("taxes")).unwrap();
    assert_eq!(taxes.parent_id(), Some(&id("garden")));
    assert_eq!(taxes.timing(), plan.task(&id("taxes")).unwrap().timing());
    assert_eq!(next.assignments(), plan.assignments());
}

/// `PLV-061`: each part of a task moves alone, the start never beyond the last day.
#[test]
fn plv061_one_end_changes_alone() {
    let task = days("t", MONDAY, FRIDAY);
    let moved = |part, by| task.shifted(part, (by * DAY_MS, DAY_MS), &berlin());
    let time = |start: &str, end: &str| {
        Some(Timing::Days {
            start: day(start),
            end: day(end),
        })
    };
    assert_eq!(moved(Part::Move, 7), time("2026-03-09", "2026-03-13"));
    assert_eq!(moved(Part::Start, 1), time("2026-03-03", FRIDAY));
    assert_eq!(moved(Part::End, -2), time(MONDAY, "2026-03-04"));
}
