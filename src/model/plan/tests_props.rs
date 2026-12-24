//! Properties of the planning views' arithmetic over made-up data (`RKA-051`), with a fixed
//! seed: the test needs variety, not quality.

use super::{
    Assignment, Lane, Loads, Plan, Resource, Spans, Task, Units, days_of, lay_week, pack,
    week_start,
};
use crate::model::base::Id;
use crate::model::time::{DAY_MS, Date, Instant, Weekday, WorkCalendar, Zone};

struct Random(u64);

impl Random {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }

    fn within(&mut self, from: i64, to: i64) -> i64 {
        from + self.below(from.abs_diff(to)) as i64
    }
}

const ROUNDS: u64 = 60;

fn date(day: i64) -> Date {
    Date::from_day_number(day).unwrap()
}

/// Around the change to summer time of 2026.
fn first_day() -> i64 {
    Date::new(2026, 3, 1).unwrap().day_number()
}

fn calendar(random: &mut Random) -> WorkCalendar {
    let worked: Vec<Weekday> = Weekday::ALL
        .into_iter()
        .filter(|_| random.below(4) > 0)
        .collect();
    (0..random.below(6)).fold(WorkCalendar::new(&worked), |calendar, _| {
        calendar.holiday(date(first_day() + random.within(0, 80)))
    })
}

/// Tasks of days, timed tasks, milestones and tasks without a time.
fn task(random: &mut Random, number: u64) -> Task {
    let id = Id::new(number.to_string());
    let from = first_day() + random.within(0, 60);
    let long = 1 + random.below(20) as i64;
    match random.below(8) {
        0 => Task::milestone(id, "m", date(from)),
        1 => Task::group(id, "g"),
        2 => {
            let start = from * DAY_MS + random.within(0, DAY_MS);
            let end = start + random.within(1, 4 * DAY_MS);
            let at = |ms| Instant::from_millis(ms).unwrap();
            Task::timed(id, "t", at(start), at(end))
        }
        _ => Task::days(id, "d", date(from), date(from + long)),
    }
}

fn plan(random: &mut Random) -> Plan {
    let tasks: Vec<Task> = (0..1 + random.below(40)).map(|i| task(random, i)).collect();
    let resources: Vec<Resource> = (0..1 + random.below(4))
        .map(|i| {
            let minutes = 1 + random.below(1_440) as u32;
            let resource = Resource::new(Id::new(format!("r{i}")), "r", minutes);
            if random.below(2) == 0 {
                resource.calendar(calendar(random))
            } else {
                resource
            }
        })
        .collect();
    let assignments = (0..random.below(60))
        .map(|i| {
            let id = Id::new(format!("a{i}"));
            let task = tasks[random.below(tasks.len() as u64) as usize]
                .id()
                .clone();
            let at = random.below(resources.len() as u64) as usize;
            let resource = resources[at].id().clone();
            if random.below(2) == 0 {
                Assignment::work(id, task, resource, 1 + random.below(10_000) as u32)
            } else {
                Assignment::share(id, task, resource, 1 + random.below(2_000) as u32)
            }
        })
        .collect();
    let plan = Plan::new(tasks, Vec::new()).unwrap();
    plan.with_resources(resources, assignments).unwrap()
}

#[test]
fn plv006_the_loads_add_up_to_the_work_assigned() {
    let mut random = Random(0x9e37_79b9_7f4a_7c15);
    let zone = Zone::new("Europe/Berlin").unwrap();
    for round in 0..ROUNDS {
        let plan = plan(&mut random);
        let shared = calendar(&mut random);
        let loads = Loads::new(&plan, &zone, &shared);
        let schedule = plan.schedule(&zone);
        let (from, to) = (first_day() - 5, first_day() + 100);
        for (at, resource) in plan.resources().iter().enumerate() {
            let calendar = resource.work_calendar().unwrap_or(&shared);
            let mut expected = 0;
            for (assignment, &[task, who]) in plan.assignments().iter().zip(plan.assigned()) {
                let milestone = plan.tasks()[task].is_milestone();
                let days = days_of(&schedule[task]).filter(|_| !milestone);
                let Some([first, end]) = days.filter(|_| who == at) else {
                    continue;
                };
                let worked = (first..end)
                    .filter(|&d| calendar.is_working(date(d)))
                    .count();
                expected += match assignment.units() {
                    Units::Work { minutes } => i64::from(minutes) * 1_000,
                    Units::Share { permille } => {
                        i64::from(permille) * i64::from(resource.capacity()) * worked as i64
                    }
                };
            }
            let whole = loads.bucket(&plan, at, from, to);
            assert_eq!(whole.load, expected, "round {round}, resource {at}");
            let by_day: i64 = (from..to)
                .map(|d| loads.bucket(&plan, at, d, d + 1).load)
                .sum();
            let by_cause: i64 = loads
                .causes(&plan, at, from, to)
                .iter()
                .map(|c| c.load)
                .sum();
            assert_eq!((by_day, by_cause), (expected, expected), "round {round}");
        }
    }
}

#[test]
fn plv041_packing_never_overlaps_and_takes_the_first_free_row() {
    let mut random = Random(0x2545_f491_4f6c_dd1d);
    let zone = Zone::utc();
    for round in 0..ROUNDS {
        let plan = plan(&mut random);
        let schedule = plan.schedule(&zone);
        let mut lanes = vec![
            Lane {
                title: String::new(),
                tasks: Vec::new(),
            };
            1 + random.below(3) as usize
        ];
        for task in plan.tasks() {
            let lane = random.below(lanes.len() as u64) as usize;
            lanes[lane].tasks.push(task.id().clone());
        }
        let room = [random.within(1, 9 * DAY_MS), random.within(1, 9 * DAY_MS)];
        let rows = pack(&plan, &schedule, &lanes, room);
        let mut placed: Vec<usize> = rows
            .iter()
            .flat_map(|r| r.marks.iter().map(|m| m.task))
            .collect();
        placed.sort_unstable();
        let timed: Vec<usize> = (0..plan.tasks().len())
            .filter(|&t| schedule[t].span.is_some())
            .collect();
        assert_eq!(placed, timed, "round {round}: each task once");
        for (at, row) in rows.iter().enumerate() {
            for pair in row.marks.windows(2) {
                assert!(pair[0].end_ms <= pair[1].start_ms, "round {round}: overlap");
            }
            for mark in &row.marks {
                let above = rows[..at].iter().filter(|r| r.lane == row.lane);
                for other in above {
                    let busy = other
                        .marks
                        .iter()
                        .any(|m| m.start_ms <= mark.start_ms && mark.start_ms < m.end_ms);
                    assert!(busy, "round {round}: a row above was free");
                }
            }
        }
    }
}

#[test]
fn plv032_plv033_every_task_of_a_shown_day_can_be_reached() {
    let mut random = Random(0xd1b5_4a32_d192_ed03);
    for round in 0..ROUNDS * 4 {
        let items: Vec<(i64, i64, usize)> = (0..random.below(30) as usize)
            .map(|what| {
                let first = random.within(-20, 20);
                let long = 1 + random.below(if what % 7 == 0 { 60 } else { 6 }) as i64;
                (first, first + long, what)
            })
            .collect();
        let start = week_start(random.within(-10, 10), random.below(7) as u8);
        let lanes = 1 + random.below(5) as usize;
        let spans = Spans::new(items.clone());
        let week = lay_week(&spans.overlapping(start, start + 7), start, lanes);
        for (column, day) in week.days.iter().enumerate() {
            let at = start + column as i64;
            // The list of the day is what covers it, whatever has a bar.
            let mut listed: Vec<usize> =
                spans.overlapping(at, at + 1).iter().map(|s| s.2).collect();
            assert_eq!(listed, day.all, "round {round}, day {column}");
            listed.sort_unstable();
            let covering: Vec<usize> = items
                .iter()
                .filter(|&&(first, end, _)| first <= at && at < end)
                .map(|&(.., what)| what)
                .collect();
            assert_eq!(listed, covering, "round {round}, day {column}");
            let drawn: Vec<usize> = week
                .bars
                .iter()
                .filter(|b| (b.column..b.column + b.length).contains(&(column as u8)))
                .map(|b| b.lane)
                .collect();
            assert_eq!(drawn.len() + day.hidden, day.all.len(), "round {round}");
            let mut own = drawn.clone();
            own.sort_unstable();
            own.dedup();
            assert_eq!(own.len(), drawn.len(), "round {round}: bars overlap");
            // With hidden ones the last line is left for their number.
            let room = if day.hidden > 0 { lanes - 1 } else { lanes };
            assert!(drawn.iter().all(|&l| l < room), "round {round}");
        }
    }
}

#[test]
fn plv005_working_days_are_those_that_walking_finds() {
    let mut random = Random(0x8cb9_2ba7_2f3d_8dd7);
    for round in 0..ROUNDS * 4 {
        let calendar = calendar(&mut random);
        let from = first_day() + random.within(-30, 90);
        let to = from + random.within(-3, 60);
        let walked = (from..to).filter(|&d| calendar.is_working(date(d))).count() as i64;
        assert_eq!(
            calendar.working_days(date(from), date(to)),
            walked,
            "round {round}"
        );
    }
}
