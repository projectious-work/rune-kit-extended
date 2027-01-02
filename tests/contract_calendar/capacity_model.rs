//! `capacity-analysis@v2`: working hours, the critical path with them, and the analysis, without a
//! window (J1, J2, J6, J7).

use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::plan::{
    Allocation, Capacity, CapacityRules, Dependency, Group, LineKey, MOST_LOAD_DAYS, Period, Plan,
    Resource, SlackRules, Task,
};
use rune_kit_extended::model::time::{DAY_MS, Weekday, WorkCalendar, WorkInterval};

use crate::bench::{berlin, day, instant, wall};
use crate::planning_model::{days, id, office, person, share, work};
use crate::planning_resources::{FRIDAY, MONDAY, THURSDAY, TUESDAY, WEDNESDAY, plan_of};

const NEXT_MONDAY: &str = "2026-03-09";

fn hours(start: u16, end: u16) -> WorkInterval {
    WorkInterval::new(start, end)
}

/// Monday to Friday, 8 to 12 and 13 to 17: 480 minutes.
fn day_shift() -> WorkCalendar {
    office()
        .hours(&[hours(480, 720), hours(780, 1_020)])
        .unwrap()
}

/// `CPA-001`: intervals for all days, for one weekday and for one date, up to the midnight that ends
/// the day.
#[test]
fn cpa001_hours_of_days_and_dates() {
    let calendar = day_shift()
        .hours_on(Weekday::Friday, &[hours(480, 720)])
        .unwrap()
        .exception(day(TUESDAY), &[hours(1_200, 1_440)])
        .unwrap();
    assert!(calendar.has_hours());
    assert_eq!(
        calendar.intervals_of(Weekday::Monday),
        [hours(480, 720), hours(780, 1_020)]
    );
    assert_eq!(calendar.intervals_of(Weekday::Friday), [hours(480, 720)]);
    assert_eq!(calendar.intervals_on(day(TUESDAY)), [hours(1_200, 1_440)]);
    for (date, minutes) in [
        (MONDAY, 480),
        (TUESDAY, 240),
        (FRIDAY, 240),
        ("2026-03-07", 0),
    ] {
        assert_eq!(calendar.minutes_on(day(date)), minutes, "{date}");
    }
    let all: Vec<_> = calendar.exceptions().map(|(date, _)| date).collect();
    assert_eq!(all, [day(TUESDAY)]);
}

fn is_refused(result: Result<WorkCalendar, ModelError>) -> bool {
    matches!(&result, Err(ModelError::InvalidInterval { .. }))
        && result.is_err_and(|e| e.code() == "invalid_interval")
}

/// `CPA-002`: empty, after midnight, overlapping or touching intervals, and no interval at all.
#[test]
fn cpa002_bad_intervals_are_refused() {
    let bad: [&[WorkInterval]; 5] = [
        &[hours(600, 600)],
        &[hours(600, 540)],
        &[hours(1_200, 1_441)],
        &[hours(480, 720), hours(700, 900)],
        &[hours(480, 720), hours(720, 900)],
    ];
    for intervals in bad {
        assert!(is_refused(office().hours(intervals)), "{intervals:?}");
        assert!(
            is_refused(office().hours_on(Weekday::Monday, intervals)),
            "{intervals:?}"
        );
        assert!(
            is_refused(office().exception(day(MONDAY), intervals)),
            "{intervals:?}"
        );
    }
    assert!(is_refused(office().hours(&[])));
    assert!(is_refused(office().hours_on(Weekday::Monday, &[])));
    // A minute between two intervals is enough, and a night is one interval on each of its days.
    assert!(office().hours(&[hours(480, 720), hours(721, 900)]).is_ok());
    let night = office()
        .hours(&[hours(0, 360), hours(1_320, 1_440)])
        .unwrap();
    assert_eq!(night.minutes_on(day(MONDAY)), 480);
}

/// `CPA-003`: an exception wins over weekday and holiday; hours of a day off have no effect.
#[test]
fn cpa003_an_exception_wins() {
    let calendar = day_shift()
        .holiday(day(WEDNESDAY))
        .exception(day(WEDNESDAY), &[hours(600, 660)])
        .unwrap()
        .exception(day(THURSDAY), &[])
        .unwrap()
        .exception(day("2026-03-07"), &[hours(480, 600)])
        .unwrap()
        .hours_on(Weekday::Sunday, &[hours(480, 600)])
        .unwrap();
    for (date, works, minutes) in [
        (WEDNESDAY, true, 60),
        (THURSDAY, false, 0),
        ("2026-03-07", true, 120),
        ("2026-03-08", false, 0),
        (MONDAY, true, 480),
    ] {
        assert_eq!(calendar.is_working(day(date)), works, "{date}");
        assert_eq!(calendar.minutes_on(day(date)), minutes, "{date}");
    }
}

/// `CPA-004`: without stated hours a working day is worked for all its 1,440 minutes.
#[test]
fn cpa004_without_hours_nothing_changes() {
    let calendar = office();
    assert!(!calendar.has_hours());
    assert_eq!(calendar.stated_minutes(day(MONDAY)), None);
    assert_eq!(calendar.minutes_on(day(MONDAY)), 1_440);
    assert_eq!(calendar.minutes_on(day("2026-03-07")), 0);
    let friday = office()
        .hours_on(Weekday::Friday, &[hours(480, 720)])
        .unwrap();
    assert_eq!(friday.stated_minutes(day(FRIDAY)), Some(240));
    assert_eq!(friday.minutes_on(day(MONDAY)), 1_440);
    let zone = berlin();
    // Friday noon to Monday noon: 12 hours on each.
    let worked = calendar.working_minutes(
        &zone,
        wall(&zone, FRIDAY, 720),
        wall(&zone, NEXT_MONDAY, 720),
    );
    assert_eq!(worked, 1_440);
}

/// `CPA-005`, J7: counting, adding and taking away working minutes over a weekend.
#[test]
fn cpa005_working_minutes() {
    let (zone, calendar) = (berlin(), day_shift());
    let at = |date, minute| wall(&zone, date, minute);
    // Friday 16:00 to 17:00 and Monday 8:00 to 9:00.
    assert_eq!(
        calendar.working_minutes(&zone, at(FRIDAY, 960), at(NEXT_MONDAY, 540)),
        120
    );
    // Monday 11:00 to 14:00 without the hour at noon.
    assert_eq!(
        calendar.working_minutes(&zone, at(MONDAY, 660), at(MONDAY, 840)),
        120
    );
    let add = |from, minutes| calendar.add_working_minutes(&zone, from, minutes).unwrap();
    assert_eq!(add(at(FRIDAY, 960), 120), at(NEXT_MONDAY, 540));
    assert_eq!(add(at(NEXT_MONDAY, 540), -120), at(FRIDAY, 960));
    // Work that fills an interval ends at its end, not when the next one begins.
    assert_eq!(add(at(FRIDAY, 960), 60), at(FRIDAY, 1_020));
    assert_eq!(add(at(MONDAY, 480), 240), at(MONDAY, 720));
    let free = calendar.clone().exception(day(NEXT_MONDAY), &[]).unwrap();
    assert_eq!(
        free.add_working_minutes(&zone, at(FRIDAY, 960), 120)
            .unwrap(),
        at("2026-03-10", 540)
    );
}

/// `CPA-006`, J7: on 29 March 2026 the clocks of Berlin go from 2:00 to 3:00.
#[test]
fn cpa006_the_clock_skips_an_hour() {
    let zone = berlin();
    let nights = WorkCalendar::new(&Weekday::ALL)
        .hours(&[hours(0, 180)])
        .unwrap();
    let midnight = wall(&zone, "2026-03-29", 0);
    // 0:00 to 3:00 stays 180 minutes, though only two hours pass.
    assert_eq!(
        nights.working_minutes(&zone, midnight, wall(&zone, "2026-03-29", 240)),
        180
    );
    // 150 minutes after midnight is 2:30, which there is not: 3:00 summer time, 1:00 in UTC.
    assert_eq!(
        nights.add_working_minutes(&zone, midnight, 150).unwrap(),
        instant("2026-03-29T01:00:00Z")
    );
}

/// `CPA-006`, J7: on 25 October 2026 the hour from 2:00 to 3:00 comes twice.
#[test]
fn cpa006_the_clock_repeats_an_hour() {
    let zone = berlin();
    let nights = WorkCalendar::new(&Weekday::ALL)
        .hours(&[hours(0, 240)])
        .unwrap();
    let midnight = wall(&zone, "2026-10-25", 0);
    assert_eq!(
        nights.working_minutes(&zone, midnight, wall(&zone, "2026-10-25", 240)),
        240
    );
    let (first, second) = (
        instant("2026-10-25T00:30:00Z"),
        instant("2026-10-25T01:30:00Z"),
    );
    assert_eq!(
        nights.add_working_minutes(&zone, midnight, 150).unwrap(),
        first,
        "the earlier 2:30"
    );
    assert_eq!(
        nights.working_minutes(&zone, first, second),
        0,
        "between both passes"
    );
    // 2:45 came first before the start: that would be the wrong side.
    assert!(nights.add_working_minutes(&zone, second, 15).unwrap() >= second);
    let back = nights.add_working_minutes(&zone, first, -15).unwrap();
    assert!(back <= first);
}

/// `CPA-006` and the errors: a time beyond the calendar is `overflow`.
#[test]
fn cpa005_times_beyond_the_calendar() {
    let (zone, calendar) = (berlin(), day_shift());
    let start = wall(&zone, MONDAY, 480);
    let far = calendar.add_working_minutes(&zone, start, i64::MAX);
    assert!(matches!(far, Err(ModelError::Overflow)), "{far:?}");
}

fn rules(calendar: WorkCalendar) -> SlackRules {
    SlackRules {
        calendar,
        ..SlackRules::default()
    }
}

fn wall_ms(date: &str, minute: i64) -> i64 {
    day(date).day_number() * DAY_MS + minute * 60_000
}

/// `CPA-010`, J7: slack, duration and lag of timed tasks count the hours only.
#[test]
fn cpa010_the_critical_path_counts_hours() {
    let zone = berlin();
    let timed = |name: &str, (from, start): (&str, i64), (to, end): (&str, i64)| {
        Task::timed(
            id(name),
            name,
            wall(&zone, from, start),
            wall(&zone, to, end),
        )
    };
    let whole = timed("whole", (MONDAY, 480), (MONDAY, 1_020));
    let short = timed("short", (MONDAY, 480), (MONDAY, 600));
    let plan = Plan::new(vec![whole, short], Vec::new()).unwrap();
    let path = plan.critical_path(&zone, &rules(day_shift())).unwrap();
    // 10:00 to 12:00 and 13:00 to 17:00.
    assert_eq!(path.tasks()[1].as_ref().unwrap().total_minutes, Some(360));

    let first = timed("first", (MONDAY, 480), (MONDAY, 960));
    let second = timed("second", (FRIDAY, 960), (NEXT_MONDAY, 540));
    let held = timed("held", (MONDAY, 480), (MONDAY, 540));
    let link =
        |name: &str, to: &str, lag| Dependency::new(id(name), id("first"), id(to)).lag_minutes(lag);
    let plan = Plan::new(
        vec![first, second, held],
        vec![link("a", "held", 120), link("b", "second", 1_920)],
    );
    let path = plan
        .unwrap()
        .critical_path(&zone, &rules(day_shift()))
        .unwrap();
    let early = |n: usize| {
        let span = path.tasks()[n].as_ref().unwrap().early;
        (span.start_ms, span.end_ms)
    };
    // Monday 16:00 and 120 minutes: one hour that day and one the next. It lasts an hour.
    assert_eq!(early(2), (wall_ms(TUESDAY, 540), wall_ms(TUESDAY, 600)));
    // 1,920 minutes after Monday 16:00 are Friday 16:00: four days. Two hours reach over the weekend.
    assert_eq!(early(1), (wall_ms(FRIDAY, 960), wall_ms(NEXT_MONDAY, 540)));
}

/// `CPA-011`, J7: a plan of days has the same times with and without hours; 24 hours are one
/// working day.
#[test]
fn cpa011_tasks_of_days_keep_their_days() {
    let link = |name: &str, from: &str, to: &str| Dependency::new(id(name), id(from), id(to));
    let plan = Plan::new(
        vec![
            days("one", MONDAY, TUESDAY),
            days("two", MONDAY, THURSDAY),
            days("three", MONDAY, FRIDAY),
            days("last", FRIDAY, "2026-03-11"),
        ],
        vec![
            link("a", "one", "two").lag_minutes(1_440),
            link("b", "two", "last"),
            link("c", "one", "three"),
        ],
    )
    .unwrap();
    let times = |calendar| {
        let path = plan.critical_path(&berlin(), &rules(calendar)).unwrap();
        let all = path.tasks().iter().flatten();
        let spans = all.map(|t| {
            [
                t.early.start_ms,
                t.early.end_ms,
                t.late.start_ms,
                t.late.end_ms,
            ]
        });
        (spans.collect::<Vec<_>>(), path.end_ms())
    };
    let with = times(day_shift());
    assert_eq!(with, times(office()));
    // `one` ends with Monday; one working day later is Wednesday. `two` keeps its three days:
    // Wednesday to Friday, and `last` its three: Monday to Wednesday.
    let midnight = |date| wall_ms(date, 0);
    assert_eq!(with.0[1][0], midnight(WEDNESDAY));
    assert_eq!(with.0[3][0], midnight(NEXT_MONDAY));
    assert!(
        with.0.iter().flatten().all(|ms| ms % DAY_MS == 0),
        "they start and end at midnight"
    );
}

/// Ann: 8 hours on Monday, 9 on Tuesday, 3 on Wednesday. Bo: 4 hours on Monday to Wednesday.
fn team() -> Plan {
    plan_of(
        vec![
            days("one", MONDAY, TUESDAY),
            days("two", TUESDAY, WEDNESDAY),
            days("three", WEDNESDAY, THURSDAY),
            days("long", MONDAY, THURSDAY),
        ],
        vec![person("ann"), person("bo")],
        vec![
            work("a", "one", "ann", 480),
            work("b", "two", "ann", 540),
            work("c", "three", "ann", 180),
            share("d", "long", "bo", 500),
        ],
    )
}

fn team_rules() -> CapacityRules {
    CapacityRules {
        calendar: office(),
        groups: vec![Group::new(id("crew"), "%crew", [id("ann"), id("bo")])],
        ..CapacityRules::default()
    }
}

fn analysis(plan: &Plan, rules: &CapacityRules) -> Capacity {
    Capacity::new(plan, &berlin(), rules).unwrap()
}

fn line(all: &Capacity, name: &str) -> usize {
    let key = if name == "crew" {
        LineKey::Group(id(name))
    } else {
        LineKey::Resource(id(name))
    };
    all.line_of(&key).unwrap()
}

/// Load, capacity and excess of some days in minutes, and the days with too much.
fn figures(all: &Capacity, name: &str, from: &str, count: i64) -> (i64, i64, i64, u32) {
    let from = day(from).day_number();
    let found = all.figures(line(all, name), from, from + count);
    assert_eq!(found.is_over(), found.over_days > 0);
    (
        found.load / 1_000,
        found.capacity / 1_000,
        found.excess / 1_000,
        found.over_days,
    )
}

/// `CPA-020`, J1: capacity, load, utilization and too much of each resource and group, for any days.
#[test]
fn cpa020_figures_of_resources_and_groups() {
    let all = analysis(&team(), &team_rules());
    assert_eq!(all.lines().len(), 3);
    let crew = &all.lines()[line(&all, "crew")];
    assert!(crew.is_group() && crew.name == "%crew" && crew.members.len() == 2);
    assert_eq!(figures(&all, "ann", MONDAY, 1), (480, 480, 0, 0));
    assert_eq!(figures(&all, "ann", TUESDAY, 1), (540, 480, 60, 1));
    assert_eq!(figures(&all, "ann", MONDAY, 2), (1_020, 960, 60, 1));
    let from = day(MONDAY).day_number();
    let of = |name, from, to| all.figures(line(&all, name), from, to).permille();
    assert_eq!(of("bo", from, from + 1), Some(500));
    assert_eq!(
        of("ann", from + 1, from + 2),
        Some(1_125),
        "540 of 480 minutes"
    );
    assert_eq!(of("ann", from + 5, from + 6), None, "nothing of nothing");
    assert_eq!(all.first_day(), Some(from));
}

/// `CPA-020`: days, weeks from any first day, and months.
#[test]
fn cpa020_periods() {
    let date = |text: &str| day(text).day_number();
    let wednesday = date(WEDNESDAY);
    assert_eq!(Period::default(), Period::Week);
    assert_eq!(Period::Day.start(wednesday, 0), wednesday);
    assert_eq!(Period::Day.step(wednesday, -3), wednesday - 3);
    assert_eq!(Period::Month.start(wednesday, 0), date("2026-03-01"));
    assert_eq!(
        Period::Month.step(date("2026-03-01"), 1),
        date("2026-04-01")
    );
    assert_eq!(
        Period::Month.step(date("2026-03-01"), -1),
        date("2026-02-01")
    );
    assert_eq!(
        Period::Month.step(date("2026-03-01"), 12),
        date("2027-03-01")
    );
    assert_eq!(Period::Week.step(wednesday, 2), wednesday + 14);
    // The contract does not say which number is which weekday: each gives another start.
    let mut starts: Vec<_> = (0..7)
        .map(|first| Period::Week.start(wednesday, first))
        .collect();
    starts.sort_unstable();
    assert_eq!(starts, (wednesday - 6..=wednesday).collect::<Vec<_>>());
}

/// `CPA-021`: the load is that of the resource view, day by day, over a weekend too.
#[test]
fn cpa021_the_load_is_that_of_the_resource_view() {
    use rune_kit_extended::model::plan::Loads;
    let plan = plan_of(
        vec![
            days("t", FRIDAY, "2026-03-11"),
            Task::milestone(id("m"), "#m", day(FRIDAY)),
            days("rest", "2026-03-07", NEXT_MONDAY),
        ],
        vec![person("ann")],
        vec![
            work("a", "t", "ann", 100),
            work("b", "m", "ann", 60),
            work("c", "rest", "ann", 61),
        ],
    );
    let (loads, all) = (
        Loads::new(&plan, &berlin(), &office()),
        analysis(&plan, &team_rules_of_ann()),
    );
    let first = day(FRIDAY).day_number();
    for one in first..first + 6 {
        let expected = loads.bucket(&plan, 0, one, one + 1).load;
        assert_eq!(
            all.figures(line(&all, "ann"), one, one + 1).load,
            expected,
            "day {}",
            one - first
        );
    }
    // 100 minutes over Friday, Monday and Tuesday: 33.333, 33.333 and 33.334.
    assert_eq!(
        all.figures(line(&all, "ann"), first + 4, first + 5).load,
        33_334
    );
    assert_eq!(all.without_days(line(&all, "ann")), 1);
}

fn team_rules_of_ann() -> CapacityRules {
    let mut rules = team_rules();
    rules.groups = Vec::new();
    rules
}

fn allocation(who: &str, percent: u32, from: &str, to: &str) -> Allocation {
    Allocation {
        resource: id(who),
        percent,
        from: day(from),
        to: day(to),
    }
}

/// `CPA-022`: a day off 0; stated minutes before those of the resource, times the percent.
#[test]
fn cpa022_the_capacity_of_a_day() {
    let mut rules = team_rules_of_ann();
    rules.calendar = office()
        .hours_on(Weekday::Friday, &[hours(480, 720)])
        .unwrap()
        .exception(day(THURSDAY), &[])
        .unwrap();
    // Half of the time on Tuesday and Friday; `to` does not belong to the period.
    rules.allocations = vec![
        allocation("ann", 50, TUESDAY, WEDNESDAY),
        allocation("ann", 150, FRIDAY, "2026-03-08"),
    ];
    let all = analysis(&team(), &rules);
    let capacity = |who, date| figures(&all, who, date, 1).1;
    for (date, minutes) in [
        (MONDAY, 480),
        (TUESDAY, 240),
        (WEDNESDAY, 480),
        (THURSDAY, 0),
        // 240 minutes are stated, times 150 %.
        (FRIDAY, 360),
        ("2026-03-07", 0),
    ] {
        assert_eq!(capacity("ann", date), minutes, "{date}");
    }
    assert_eq!(
        capacity("bo", TUESDAY),
        480,
        "the share is that of Ann only"
    );
    let own = person("ann").calendar(
        day_shift()
            .hours_on(Weekday::Monday, &[hours(480, 540)])
            .unwrap(),
    );
    let plan = plan_of(
        vec![days("t", MONDAY, TUESDAY)],
        vec![own],
        vec![work("a", "t", "ann", 60)],
    );
    assert_eq!(
        figures(&analysis(&plan, &rules), "ann", MONDAY, 1).1,
        60,
        "the own calendar first"
    );
}

fn code(change: impl FnOnce(&mut CapacityRules)) -> &'static str {
    let mut rules = team_rules();
    change(&mut rules);
    Capacity::new(&team(), &berlin(), &rules).map_or_else(|e| e.code(), |_| "fine")
}

/// `CPA-023`, J6: the bounds of allocations and groups and their errors.
#[test]
fn cpa023_allocations_and_groups_are_checked() {
    let with = |all: Vec<Allocation>| code(|rules| rules.allocations = all);
    let one = |percent| with(vec![allocation("ann", percent, MONDAY, TUESDAY)]);
    assert_eq!(
        [one(0), one(1_000), one(1_001)],
        ["fine", "fine", "invalid_units"]
    );
    assert_eq!(
        with(vec![allocation("ann", 50, MONDAY, MONDAY)]),
        "invalid_interval"
    );
    assert_eq!(
        with(vec![allocation("ann", 50, TUESDAY, MONDAY)]),
        "invalid_interval"
    );
    let pair = |who, from| {
        vec![
            allocation("ann", 50, MONDAY, WEDNESDAY),
            allocation(who, 50, from, FRIDAY),
        ]
    };
    assert_eq!(with(pair("ann", TUESDAY)), "invalid_interval");
    assert_eq!(with(pair("ann", WEDNESDAY)), "fine", "one after the other");
    assert_eq!(with(pair("bo", TUESDAY)), "fine");
    assert_eq!(
        with(vec![allocation("cy", 50, MONDAY, TUESDAY)]),
        "unknown_id"
    );

    let group = |name: &str, all: &[&str]| Group::new(id(name), name, all.iter().map(|i| id(i)));
    let groups = |all: Vec<Group>| code(|rules| rules.groups = all);
    assert_eq!(
        groups(vec![group("g", &["ann"]), group("g", &["bo"])]),
        "duplicate_id"
    );
    assert_eq!(groups(vec![group("g", &["ann", "ann"])]), "duplicate_id");
    assert_eq!(groups(vec![group("g", &["cy"])]), "unknown_id");
    assert_eq!(
        groups(vec![group("g", &["ann"]), group("h", &["ann", "bo"])]),
        "fine"
    );
}

/// `CPA-024`, J1: 481 whole minutes are too much, 480.67 are not; room elsewhere takes nothing away.
#[test]
fn cpa024_too_much_is_a_matter_of_a_day() {
    for (minutes, over) in [(1_442, 0), (1_443, 3)] {
        let all = vec![work("a", "t", "ann", minutes)];
        let plan = plan_of(vec![days("t", MONDAY, THURSDAY)], vec![person("ann")], all);
        let all = analysis(&plan, &team_rules_of_ann());
        assert_eq!(
            figures(&all, "ann", MONDAY, 7).3,
            over,
            "{minutes} minutes over three days"
        );
    }
    let all = analysis(&team(), &team_rules());
    // Ann has 20 of 40 hours in the week, but 9 on Tuesday; Bo has 12 and room each day.
    assert_eq!(figures(&all, "ann", MONDAY, 7), (1_200, 2_400, 60, 1));
    assert_eq!(figures(&all, "bo", MONDAY, 7), (720, 2_400, 0, 0));
    assert_eq!(figures(&all, "crew", MONDAY, 7), (1_920, 4_800, 60, 1));
    let over = all.over_days(
        line(&all, "crew"),
        day(MONDAY).day_number(),
        day(FRIDAY).day_number(),
    );
    assert_eq!(over.len(), 1);
    assert_eq!(
        (over[0].day, over[0].load, over[0].capacity),
        (day(TUESDAY).day_number(), 540_000, 480_000)
    );
    assert_eq!(
        all.all_over(line(&all, "ann")).collect::<Vec<_>>(),
        [day(TUESDAY).day_number()]
    );
}

/// `CPA-025`, J2: what loads a week, and what loads its day with too much.
#[test]
fn cpa025_causes() {
    let plan = team();
    let all = analysis(&plan, &team_rules());
    let (from, to) = (day(MONDAY).day_number(), day(MONDAY).day_number() + 7);
    let list = |causes: Vec<rune_kit_extended::model::plan::Cause>| {
        let mut all: Vec<_> = causes
            .iter()
            .map(|c| (c.assignment, c.task, c.load / 1_000))
            .collect();
        all.sort_unstable();
        all
    };
    let ann = line(&all, "ann");
    assert_eq!(
        list(all.causes(&plan, ann, from, to)),
        [(0, 0, 480), (1, 1, 540), (2, 2, 180)]
    );
    assert_eq!(list(all.over_causes(&plan, ann, from, to)), [(1, 1, 540)]);
    let crew = line(&all, "crew");
    assert_eq!(list(all.causes(&plan, crew, from, to)).len(), 4);
    assert_eq!(list(all.over_causes(&plan, line(&all, "bo"), from, to)), []);
}

/// `CPA-026`: days add up to weeks and months, and members to their group, to the thousandth.
#[test]
fn cpa026_sums() {
    let people = vec![person("ann"), Resource::new(id("bo"), "%bo", 433)];
    let tasks = vec![
        days("t", MONDAY, "2026-03-19"),
        days("u", "2026-02-25", "2026-04-08"),
    ];
    let all = vec![
        work("a", "t", "ann", 7_001),
        share("b", "u", "bo", 1_337),
        work("c", "u", "ann", 9_999),
    ];
    let plan = plan_of(tasks, people, all);
    let all = analysis(&plan, &team_rules());
    let sums = |name: &str, from: i64, to: i64| {
        let f = all.figures(line(&all, name), from, to);
        [f.capacity, f.load, f.excess]
    };
    let add = |a: [i64; 3], b: [i64; 3]| [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
    let (month, next) = (
        day("2026-03-01").day_number(),
        day("2026-04-01").day_number(),
    );
    for name in ["ann", "bo", "crew"] {
        let days = (month..next).fold([0; 3], |sum, one| add(sum, sums(name, one, one + 1)));
        assert_eq!(days, sums(name, month, next), "{name}");
        let week = month + 1;
        let days = (week..week + 7).fold([0; 3], |sum, one| add(sum, sums(name, one, one + 1)));
        assert_eq!(days, sums(name, week, week + 7), "{name}");
    }
    assert_eq!(
        add(sums("ann", month, next), sums("bo", month, next)),
        sums("crew", month, next)
    );
}

/// `CPA-027`: 1,000 assignments of 2,000 days are 2,000,000; one day more is refused.
#[test]
fn cpa027_two_million_days_at_most() {
    assert_eq!(MOST_LOAD_DAYS, 2_000_000);
    let start = day(MONDAY);
    let end = crate::bench::later(start, 2_000);
    let plan = |more: bool| {
        let tasks = vec![
            Task::days(id("long"), "#long", start, end),
            days("one", MONDAY, TUESDAY),
        ];
        let name = |n: i32| Id::new(format!("a{n}"));
        let mut all: Vec<_> = (0..1_000)
            .map(|n| {
                rune_kit_extended::model::plan::Assignment::share(name(n), id("long"), id("ann"), 1)
            })
            .collect();
        if more {
            all.push(work("more", "one", "ann", 1));
        }
        plan_of(tasks, vec![person("ann")], all)
    };
    let of = |more| Capacity::new(&plan(more), &berlin(), &team_rules_of_ann());
    assert!(of(false).is_ok());
    let refused = of(true).err();
    assert!(
        matches!(
            refused,
            Some(ModelError::LimitExceeded {
                limit: "capacity_load_days"
            })
        ),
        "{refused:?}"
    );
    assert_eq!(refused.map(|e| e.code()), Some("limit_exceeded"));
}
