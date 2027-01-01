//! Capacity analysis (`capacity-analysis`): values worked out by hand, clock changes, the use of
//! hours by the critical path, and invariants over made-up plans with a fixed seed.

use super::{
    Allocation, Assignment, Capacity, CapacityRules, Dependency, Group, LineKey, Loads, Period,
    Plan, Resource, SlackRules, Task,
};
use crate::model::base::{Id, ModelError};
use crate::model::plot::Span;
use crate::model::time::{DAY_MS, Date, Instant, Weekday, WorkCalendar, WorkInterval, Zone};

/// A minute in the unit of the figures.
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

fn hm(from: u16, to: u16) -> WorkInterval {
    WorkInterval::new(from * 60, to * 60)
}

fn office() -> WorkCalendar {
    WorkCalendar::default()
        .hours(&[hm(8, 12), hm(13, 17)])
        .unwrap()
}

fn task(name: &str, from: i8, to: i8) -> Task {
    Task::days(id(name), name, march(from), march(to))
}

fn work(name: &str, task: &str, who: &str, minutes: u32) -> Assignment {
    Assignment::work(id(name), id(task), id(who), minutes)
}

/// Ana (8 h a day) and Ben (6 h): Ana has 16 h on Monday and Tuesday 2 and 3 March, Ben 3 h on
/// Monday.
fn team() -> Plan {
    let people = vec![
        Resource::new(id("ana"), "Ana", 480),
        Resource::new(id("ben"), "Ben", 360),
    ];
    let tasks = vec![task("a", 2, 4), task("b", 2, 3)];
    let given = vec![
        work("1", "a", "ana", 16 * 60),
        work("2", "b", "ana", 60),
        work("3", "b", "ben", 180),
    ];
    let plan = Plan::new(tasks, Vec::new()).unwrap();
    plan.with_resources(people, given).unwrap()
}

fn rules() -> CapacityRules {
    CapacityRules {
        groups: vec![Group {
            id: id("all"),
            name: "All".into(),
            resources: vec![id("ana"), id("ben")],
        }],
        ..CapacityRules::default()
    }
}

#[test]
fn cpa_a_week_reports_the_day_that_its_sum_hides() {
    let found = Capacity::new(&team(), &Zone::utc(), &rules()).unwrap();
    let keys: Vec<&LineKey> = found.lines().iter().map(|l| &l.key).collect();
    let resource = |name| LineKey::Resource(id(name));
    assert_eq!(
        keys,
        [
            &LineKey::Group(id("all")),
            &resource("ana"),
            &resource("ben")
        ]
    );
    // Ana: Monday 8 h of task a and 1 h of task b, Tuesday 8 h.
    let ana = found.figures(1, day(2), day(9));
    assert_eq!(ana.load, (16 * 60 + 60) * M);
    assert_eq!(ana.capacity, 5 * 480 * M);
    assert_eq!(ana.excess, 60 * M);
    assert_eq!(ana.over_days, 1);
    assert_eq!(ana.permille(), Some(425));
    assert!(ana.is_over() && ana.is_hidden());
    let monday = found.figures(1, day(2), day(3));
    assert!(monday.is_over() && !monday.is_hidden());
    assert_eq!(monday.permille(), Some(1_125));
    // The group has room in total, and Ana's day is still reported.
    let all = found.figures(0, day(2), day(9));
    assert_eq!(all.capacity, 5 * (480 + 360) * M);
    assert_eq!((all.excess, all.over_days), (60 * M, 1));
    let over = found.over_days(0, day(2), day(9));
    assert_eq!(over.len(), 1);
    assert_eq!(
        (over[0].day, over[0].resource, over[0].load),
        (day(2), 0, 540 * M)
    );
    let causes = found.causes(&team(), 0, day(2), day(9));
    let amounts: Vec<(usize, i64)> = causes.iter().map(|c| (c.task, c.load)).collect();
    assert_eq!(amounts, [(0, 960 * M), (1, 60 * M), (1, 180 * M)]);
    let over: Vec<(usize, i64)> = found
        .over_causes(&team(), 0, day(2), day(9))
        .iter()
        .map(|c| (c.task, c.load))
        .collect();
    assert_eq!(over, [(0, 480 * M), (1, 60 * M)]);
    assert_eq!(found.figures(1, day(7), day(9)).permille(), None);
}

#[test]
fn cpa_hours_exceptions_and_allocations_change_the_capacity() {
    let calendar = office()
        .hours_on(Weekday::Friday, &[hm(8, 12)])
        .unwrap()
        .exception(march(3), &[])
        .unwrap()
        .exception(march(7), &[hm(9, 12)])
        .unwrap();
    let half = Allocation {
        resource: id("ana"),
        percent: 50,
        from: march(4),
        to: march(6),
    };
    let rules = CapacityRules {
        calendar,
        allocations: vec![half],
        ..CapacityRules::default()
    };
    let found = Capacity::new(&team(), &Zone::utc(), &rules).unwrap();
    let week: Vec<i64> = (2..9).map(|d| found.day_capacity(0, day(d)) / M).collect();
    assert_eq!(week, [480, 0, 240, 240, 240, 180, 0]);
    // Tuesday is off: task a has one working day, Monday, which takes all of its 16 hours.
    assert_eq!(found.figures(0, day(2), day(3)).load, (16 * 60 + 60) * M);
    // Ben has no stated hours in his own calendar: his minutes of a day count.
    let own = Resource::new(id("ben"), "Ben", 360).calendar(WorkCalendar::default());
    let plan = Plan::new(Vec::new(), Vec::new()).unwrap();
    let plan = plan.with_resources(vec![own], Vec::new()).unwrap();
    let found = Capacity::new(
        &plan,
        &Zone::utc(),
        &CapacityRules {
            calendar: office(),
            ..CapacityRules::default()
        },
    )
    .unwrap();
    assert_eq!(found.day_capacity(0, day(2)), 360 * M);
}

#[test]
fn cpa_a_part_of_a_minute_of_capacity_is_not_over_until_a_whole_one() {
    // 33 % of 480 minutes are 158.4; 158 minutes of load fit, 159 do not.
    for (minutes, over) in [(158, false), (159, true)] {
        let plan = Plan::new(vec![task("a", 2, 3)], Vec::new()).unwrap();
        let ana = vec![Resource::new(id("ana"), "Ana", 480)];
        let plan = plan
            .with_resources(ana, vec![work("1", "a", "ana", minutes)])
            .unwrap();
        let rules = CapacityRules {
            allocations: vec![Allocation {
                resource: id("ana"),
                percent: 33,
                from: march(1),
                to: march(31),
            }],
            ..CapacityRules::default()
        };
        let found = Capacity::new(&plan, &Zone::utc(), &rules).unwrap();
        assert_eq!(found.figures(0, day(2), day(3)).is_over(), over);
    }
}

#[test]
fn cpa_bad_rules_and_too_many_days_are_refused() {
    let refused = |rules: CapacityRules| Capacity::new(&team(), &Zone::utc(), &rules).err();
    let allocation = |who: &str, percent, from, to| Allocation {
        resource: id(who),
        percent,
        from: march(from),
        to: march(to),
    };
    let with = |allocations| CapacityRules {
        allocations,
        ..CapacityRules::default()
    };
    let unknown = Some(ModelError::UnknownId { id: id("zoe") });
    assert_eq!(refused(with(vec![allocation("zoe", 50, 2, 3)])), unknown);
    assert_eq!(
        refused(with(vec![allocation("ana", 1_001, 2, 3)])),
        Some(ModelError::InvalidUnits { index: 0 })
    );
    assert_eq!(
        refused(with(vec![allocation("ana", 50, 3, 3)])),
        Some(ModelError::InvalidInterval { index: 0 })
    );
    let overlap = vec![allocation("ana", 50, 4, 9), allocation("ana", 20, 2, 5)];
    assert_eq!(
        refused(with(overlap)),
        Some(ModelError::InvalidInterval { index: 0 })
    );
    let touching = vec![allocation("ana", 50, 4, 9), allocation("ana", 20, 2, 4)];
    assert_eq!(refused(with(touching)), None);
    let group = |members: &[&str]| CapacityRules {
        groups: vec![Group {
            id: id("g"),
            name: "G".into(),
            resources: members.iter().map(|m| id(m)).collect(),
        }],
        ..CapacityRules::default()
    };
    assert_eq!(refused(group(&["zoe"])), unknown);
    assert_eq!(
        refused(group(&["ana", "ana"])),
        Some(ModelError::DuplicateId { id: id("ana") })
    );
    // 3,000 assignments of 2,000 days each.
    let long = Task::days(id("a"), "a", march(2), Date::new(2031, 8, 24).unwrap());
    let plan = Plan::new(vec![long], Vec::new()).unwrap();
    let ana = vec![Resource::new(id("ana"), "Ana", 480)];
    let given = (0..3_000).map(|n| work(&n.to_string(), "a", "ana", 1));
    let plan = plan.with_resources(ana, given.collect()).unwrap();
    let found = Capacity::new(&plan, &Zone::utc(), &CapacityRules::default());
    assert!(matches!(found, Err(ModelError::LimitExceeded { .. })));
}

#[test]
fn cpa_clock_changes_add_and_remove_no_day_and_no_capacity() {
    let berlin = Zone::new("Europe/Berlin").unwrap();
    let at = |text| Instant::parse(text).unwrap();
    // All of 29 March and all of 25 October in Berlin: 23 and 25 hours.
    let tasks = vec![
        Task::timed(
            id("a"),
            "a",
            at("2026-03-28T23:00:00Z"),
            at("2026-03-29T22:00:00Z"),
        ),
        Task::timed(
            id("b"),
            "b",
            at("2026-10-24T22:00:00Z"),
            at("2026-10-25T23:00:00Z"),
        ),
    ];
    let plan = Plan::new(tasks, Vec::new()).unwrap();
    let ana = vec![Resource::new(id("ana"), "Ana", 480)];
    let given = vec![work("1", "a", "ana", 90), work("2", "b", "ana", 90)];
    let plan = plan.with_resources(ana, given).unwrap();
    let every = WorkCalendar::new(&Weekday::ALL).hours(&[hm(0, 8)]).unwrap();
    let rules = CapacityRules {
        calendar: every,
        ..CapacityRules::default()
    };
    let found = Capacity::new(&plan, &berlin, &rules).unwrap();
    for date in [march(29), Date::new(2026, 10, 25).unwrap()] {
        let d = date.day_number();
        let around: Vec<[i64; 2]> = (d - 1..=d + 1)
            .map(|d| {
                let f = found.figures(0, d, d + 1);
                [f.load / M, f.capacity / M]
            })
            .collect();
        assert_eq!(around, [[0, 480], [90, 480], [0, 480]], "{date}");
    }
}

#[test]
fn cpa_periods_start_and_step_by_day_week_and_month() {
    let date = |d: i64| Date::from_day_number(d).unwrap().to_string();
    let start = |period: Period, first| date(period.start(day(18), first));
    assert_eq!(start(Period::Day, 0), "2026-03-18");
    assert_eq!(start(Period::Week, 0), "2026-03-16");
    assert_eq!(start(Period::Week, 6), "2026-03-15");
    assert_eq!(start(Period::Month, 0), "2026-03-01");
    assert_eq!(date(Period::Month.step(day(1), 11)), "2027-02-01");
    assert_eq!(date(Period::Month.step(day(1), -3)), "2025-12-01");
    assert_eq!(date(Period::Week.step(day(2), 2)), "2026-03-16");
}

#[test]
fn cpa_the_critical_path_counts_hours_for_timed_tasks() {
    let at = |text| Instant::parse(text).unwrap();
    let timed = |name: &str, from, to| Task::timed(id(name), name, at(from), at(to));
    // Friday 15:00 to 17:00: two hours. It is followed, 30 minutes of work later, by an hour
    // that ends the plan; a second hour has room until then.
    let tasks = vec![
        timed("a", "2026-03-06T15:00:00Z", "2026-03-06T17:00:00Z"),
        timed("b", "2026-03-06T09:00:00Z", "2026-03-06T10:00:00Z"),
        timed("c", "2026-03-06T08:00:00Z", "2026-03-06T09:00:00Z"),
    ];
    let link = Dependency::new(id("d"), id("a"), id("b")).lag_minutes(30);
    let plan = Plan::new(tasks, vec![link]).unwrap();
    let rules = SlackRules {
        calendar: office(),
        ..SlackRules::default()
    };
    let path = plan.critical_path(&Zone::utc(), &rules).unwrap();
    let of = |n: usize| path.tasks()[n].unwrap();
    let ms = |text| at(text).millis();
    // After Friday 17:00 the lag runs on Monday from 8:00.
    assert_eq!(
        of(1).early,
        Span {
            start_ms: ms("2026-03-09T08:30:00Z"),
            end_ms: ms("2026-03-09T09:30:00Z"),
        }
    );
    assert_eq!(path.end_ms(), Some(ms("2026-03-09T09:30:00Z")));
    assert_eq!(of(0).total_minutes, Some(0));
    // From Friday 9:00 to Monday 9:30: seven working hours and an hour and a half.
    assert_eq!(of(2).total_minutes, Some(8 * 60 + 30));
    assert_eq!(path.critical_links(), [id("d")]);
}

#[test]
fn cpa_a_plan_of_days_keeps_its_dates_when_the_calendar_gets_hours() {
    let mut random = Random(311);
    let short = office().hours_on(Weekday::Friday, &[hm(8, 12)]).unwrap();
    for round in 0..200 {
        let count = 2 + random.below(8);
        let tasks: Vec<Task> = (0..count)
            .map(|n| {
                let from = day(2) + random.below(20) as i64;
                let to = from + 1 + random.below(6) as i64;
                let date = |d| Date::from_day_number(d).unwrap();
                Task::days(id(&n.to_string()), "t", date(from), date(to))
                    .progress([0.0, 0.0, 0.5, 1.0][random.below(4) as usize])
            })
            .collect();
        let mut links = Vec::new();
        for to in 1..count {
            if random.below(3) == 0 {
                continue;
            }
            let from = random.below(to);
            let lag = (random.below(5) as i64 - 2) * 1_440;
            let name = id(&format!("d{to}"));
            let link = Dependency::new(name, id(&from.to_string()), id(&to.to_string()));
            links.push(link.lag_minutes(lag));
        }
        let plan = Plan::new(tasks, links).unwrap();
        let as_of = (random.below(2) == 0).then(|| march(10));
        let solve = |calendar: &WorkCalendar| {
            let rules = SlackRules {
                calendar: calendar.clone(),
                as_of,
                near_minutes: 0,
            };
            plan.critical_path(&Zone::utc(), &rules).unwrap()
        };
        let plain = solve(&WorkCalendar::default());
        let hours = solve(&short);
        for (a, b) in plain.tasks().iter().zip(hours.tasks()) {
            let (a, b) = (a.unwrap(), b.unwrap());
            assert_eq!([a.early, a.late], [b.early, b.late], "round {round}");
            assert_eq!(a.level, b.level, "round {round}");
        }
        assert_eq!(plain.critical_links(), hours.critical_links(), "{round}");
        assert_eq!(plain.contradicted(), hours.contradicted(), "{round}");
    }
}

struct Random(u64);

impl Random {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
}

/// Tasks of days and timed tasks around the change to summer time, with work and shares.
fn made_up(random: &mut Random) -> Plan {
    let date = |d| Date::from_day_number(d).unwrap();
    let tasks: Vec<Task> = (0..1 + random.below(20))
        .map(|n| {
            let name = id(&n.to_string());
            let from = day(1) + random.below(90) as i64;
            if random.below(4) == 0 {
                let start = from * DAY_MS + random.below(DAY_MS as u64) as i64;
                let end = start + 1 + random.below(4 * DAY_MS as u64) as i64;
                let at = |ms| Instant::from_millis(ms).unwrap();
                Task::timed(name, "t", at(start), at(end))
            } else {
                let to = from + 1 + random.below(30) as i64;
                Task::days(name, "d", date(from), date(to))
            }
        })
        .collect();
    let people: Vec<Resource> = (0..1 + random.below(4))
        .map(|n| Resource::new(id(&format!("r{n}")), "r", 60 + random.below(600) as u32))
        .collect();
    let given: Vec<Assignment> = (0..random.below(50))
        .map(|n| {
            let task = id(&random.below(tasks.len() as u64).to_string());
            let who = people[random.below(people.len() as u64) as usize]
                .id()
                .clone();
            let name = id(&n.to_string());
            if random.below(2) == 0 {
                Assignment::work(name, task, who, 1 + random.below(5_000) as u32)
            } else {
                Assignment::share(name, task, who, 1 + random.below(2_000) as u32)
            }
        })
        .collect();
    let plan = Plan::new(tasks, Vec::new()).unwrap();
    plan.with_resources(people, given).unwrap()
}

#[test]
fn cpa_the_load_is_that_of_the_resource_view() {
    let mut random = Random(19);
    let zone = Zone::new("Europe/Berlin").unwrap();
    for round in 0..100 {
        let plan = made_up(&mut random);
        let found = Capacity::new(&plan, &zone, &CapacityRules::default()).unwrap();
        let loads = Loads::new(&plan, &zone, &WorkCalendar::default());
        for resource in 0..plan.resources().len() {
            let from = day(1) - 5 + random.below(80) as i64;
            let to = from + 1 + random.below(40) as i64;
            let ours = found.figures(resource, from, to);
            let theirs = loads.bucket(&plan, resource, from, to);
            assert_eq!(
                (ours.load, ours.capacity, ours.over_days),
                (theirs.load, theirs.capacity, theirs.over_days),
                "round {round}, resource {resource}"
            );
            let causes = found.causes(&plan, resource, from, to);
            let mut theirs = loads.causes(&plan, resource, from, to);
            theirs.sort_unstable_by_key(|c| c.assignment);
            assert_eq!(causes, theirs, "round {round}");
        }
    }
}

#[test]
fn cpa_days_add_up_to_weeks_and_months_and_members_to_groups() {
    let mut random = Random(7);
    for round in 0..60 {
        let plan = made_up(&mut random);
        let mut calendar = office();
        for _ in 0..random.below(8) {
            let date = Date::from_day_number(day(1) + random.below(90) as i64).unwrap();
            let short = [hm(8, 11)];
            let hours = &short[..random.below(2) as usize];
            calendar = calendar.exception(date, hours).unwrap();
        }
        let everyone = Group {
            id: id("all"),
            name: "All".into(),
            resources: plan.resources().iter().map(|r| r.id().clone()).collect(),
        };
        let rules = CapacityRules {
            calendar,
            allocations: vec![Allocation {
                resource: id("r0"),
                percent: random.below(200) as u32,
                from: march(10),
                to: march(20),
            }],
            groups: vec![everyone],
        };
        let found = Capacity::new(&plan, &Zone::utc(), &rules).unwrap();
        // Whole months around the plan.
        let [first, end] = [day(1), Date::new(2026, 8, 1).unwrap().day_number()];
        let sum = |line: usize, period: Period| {
            let mut at = period.start(first, 0);
            let mut all = [0; 3];
            while at < end {
                let next = period.step(at, 1);
                // The part of the period within the range.
                let f = found.figures(line, at.max(first), next.min(end));
                all = [all[0] + f.load, all[1] + f.capacity, all[2] + f.excess];
                at = next;
            }
            all
        };
        for line in 0..found.lines().len() {
            let days = sum(line, Period::Day);
            assert_eq!(days, sum(line, Period::Week), "round {round}");
            assert_eq!(days, sum(line, Period::Month), "round {round}");
        }
        let members = (1..found.lines().len()).map(|line| sum(line, Period::Day));
        let total = members.fold([0; 3], |a, b| [a[0] + b[0], a[1] + b[1], a[2] + b[2]]);
        assert_eq!(total, sum(0, Period::Day), "round {round}");
    }
}

/// However long a range is, its capacity is that of its days.
#[test]
fn cpa_the_capacity_of_a_long_range_is_that_of_its_days() {
    let mut random = Random(11);
    let people = vec![Resource::new(id("ana"), "Ana", 450)];
    let plan = Plan::new(Vec::new(), Vec::new()).unwrap();
    let plan = plan.with_resources(people, Vec::new()).unwrap();
    for round in 0..60 {
        let days = [Weekday::Monday, Weekday::Thursday, Weekday::Sunday];
        let mut calendar = WorkCalendar::new(&days).hours_on(days[0], &[hm(8, 11)]);
        for _ in 0..random.below(20) {
            let date = Date::from_day_number(day(1) + random.below(300) as i64).unwrap();
            let own = calendar.unwrap().holiday(date);
            let date = Date::from_day_number(day(1) + random.below(300) as i64).unwrap();
            let some = [hm(9, 14)];
            calendar = own.exception(date, &some[..random.below(2) as usize]);
        }
        let mut at = day(1);
        let allocations = (0..random.below(5)).map(|_| {
            let from = at + random.below(40) as i64;
            at = from + 1 + random.below(60) as i64;
            let [from, to] = [from, at].map(|day| Date::from_day_number(day).unwrap());
            Allocation {
                resource: id("ana"),
                percent: random.below(200) as u32,
                from,
                to,
            }
        });
        let rules = CapacityRules {
            allocations: allocations.collect(),
            calendar: calendar.unwrap(),
            ..CapacityRules::default()
        };
        let found = Capacity::new(&plan, &Zone::utc(), &rules).unwrap();
        for _ in 0..20 {
            let from = day(1) - 30 + random.below(330) as i64;
            let to = from + random.below(330) as i64;
            let all = (from..to).map(|day| found.day_capacity(0, day));
            let sum = all.sum::<i64>();
            assert_eq!(found.figures(0, from, to).capacity, sum, "round {round}");
        }
    }
    // The ends of the calendar, and what lies beyond them.
    let found = Capacity::new(&plan, &Zone::utc(), &CapacityRules::default()).unwrap();
    for (year, month, date) in [(-9999, 1, 1), (9999, 12, 31)] {
        let end = Date::new(year, month, date).unwrap().day_number();
        let [from, to] = [end - 40, end + 40];
        let all = (from..to).map(|day| found.day_capacity(0, day));
        let sum = all.sum::<i64>();
        assert_eq!(found.figures(0, from, to).capacity, sum);
    }
    for [from, to] in [[9, 3], [i64::MAX, i64::MIN]] {
        assert_eq!(found.figures(0, from, to).capacity, 0);
    }
}
