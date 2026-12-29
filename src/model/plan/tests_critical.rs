//! The critical path (`critical-path`): small plans worked out by hand, invariants over random
//! plans, and a slow calculation that steps day by day.

use super::{
    CriticalPath, Dependency, DependencyKind, Plan, SlackLevel, SlackRules, Task, TaskSlack,
};
use crate::model::base::{Id, ModelError};
use crate::model::plot::Span;
use crate::model::time::{DAY_MS, Date, Instant, WorkCalendar, Zone};

use DependencyKind::{FinishToFinish, FinishToStart, StartToFinish, StartToStart};

const DAY: i64 = 24 * 60;

fn id(prefix: &str, at: usize) -> Id {
    Id::new(format!("{prefix}{at}"))
}

/// A day of March 2026; the 2nd is a Monday. Above 31 it goes on into April.
fn march(day: i64) -> Date {
    let first = Date::new(2026, 3, 1).unwrap().day_number();
    Date::from_day_number(first + day - 1).unwrap()
}

fn midnight(day: i64) -> i64 {
    march(day).day_number() * DAY_MS
}

fn days(from: i64, to: i64) -> Span {
    Span {
        start_ms: midnight(from),
        end_ms: midnight(to),
    }
}

fn task(at: usize, from: i64, to: i64) -> Task {
    Task::days(id("t", at), format!("T{at}"), march(from), march(to))
}

fn link(at: usize, from: usize, to: usize, kind: DependencyKind, lag_days: i64) -> Dependency {
    Dependency::new(id("d", at), id("t", from), id("t", to))
        .kind(kind)
        .lag_minutes(lag_days * DAY)
}

fn solve(tasks: Vec<Task>, links: Vec<Dependency>, rules: &SlackRules) -> CriticalPath {
    let plan = Plan::new(tasks, links).unwrap();
    plan.critical_path(&Zone::utc(), rules).unwrap()
}

fn of(path: &CriticalPath, at: usize) -> TaskSlack {
    path.tasks()[at].unwrap()
}

/// Total and free slack in days of each task.
fn slack(path: &CriticalPath) -> Vec<(i64, i64)> {
    let days = |m: Option<i64>| m.map_or(-1, |m| m / DAY);
    let each = path.tasks().iter().map(|t| t.unwrap());
    each.map(|t| (days(t.total_minutes), days(t.free_minutes)))
        .collect()
}

#[test]
fn crp020_a_join_worked_out_by_hand() {
    // Working days are counted from Monday, 2 March (day 0).
    // t0 takes 3 days, t1 takes 2, t2 takes 1 and follows both.
    // Forward: t0 0..3, t1 0..2, t2 max(3, 2)..4. The end is 4 (after Thursday).
    // Back: t2 3..4; t0 and t1 must finish by 3: t0 0..3, t1 1..3.
    // Slack: t0 0, t1 1 (free 3 - 2 = 1), t2 0.
    let tasks = vec![task(0, 2, 5), task(1, 2, 4), task(2, 2, 3)];
    let links = vec![
        link(0, 0, 2, FinishToStart, 0),
        link(1, 1, 2, FinishToStart, 0),
    ];
    let path = solve(tasks, links, &SlackRules::default());
    assert_eq!(slack(&path), [(0, 0), (1, 1), (0, 0)]);
    assert_eq!(of(&path, 2).early, days(5, 6));
    assert_eq!(of(&path, 1).late, days(3, 5));
    assert_eq!(path.end_ms(), Some(midnight(6)));
    assert_eq!(path.critical_links(), [id("d", 0)]);
    // The dates of t2 start before t0 and t1 end.
    assert_eq!(path.contradicted(), [id("d", 0), id("d", 1)]);
    assert_eq!(of(&path, 1).level, SlackLevel::Slack);
}

#[test]
fn crp021_the_four_types_with_lags_and_leads_by_hand() {
    // t0 takes 5 days (0..5). The others are given on day 0.
    // t1 (2 days) SS +2: starts at 0 + 2 -> 2..4.
    // t2 (2 days) FF -1: finishes at 5 - 1 = 4 -> 2..4.
    // t3 (1 day)  SF +6: finishes at 0 + 6 = 6 -> 5..6.
    // t4 (3 days) FS -2: starts at 5 - 2 = 3 -> 3..6.
    // The end is 6. Back: t1, t2 finish by 6 (slack 2), t3 and t4 by 6 (slack 0).
    // t0: SS wants start <= 4 - 2 = 2; FF finish <= 6 + 1 = 7; SF start <= 6 - 6 = 0;
    // FS finish <= 3 + 2 = 5. So it must be 0..5: slack 0. Its free slack is 0 by SS.
    let tasks = vec![
        task(0, 2, 9),
        task(1, 2, 4),
        task(2, 2, 4),
        task(3, 2, 3),
        task(4, 2, 5),
    ];
    let links = vec![
        link(0, 0, 1, StartToStart, 2),
        link(1, 0, 2, FinishToFinish, -1),
        link(2, 0, 3, StartToFinish, 6),
        link(3, 0, 4, FinishToStart, -2),
    ];
    let path = solve(tasks, links, &SlackRules::default());
    assert_eq!(slack(&path), [(0, 0), (2, 2), (2, 2), (0, 0), (0, 0)]);
    assert_eq!(of(&path, 1).early, days(4, 6));
    assert_eq!(of(&path, 2).early, days(4, 6));
    assert_eq!(of(&path, 3).early, days(9, 10));
    assert_eq!(of(&path, 4).early, days(5, 10));
    assert_eq!(path.end_ms(), Some(midnight(10)));
    assert_eq!(path.critical_links(), [id("d", 2), id("d", 3)]);
}

#[test]
fn crp011_weekends_and_holidays_take_no_time_also_for_lags() {
    // Monday 9 March is a holiday. t0: Thursday and Friday (5th, 6th). t1, one day, is given on
    // Friday and follows with a lag of one working day: t0 ends after Friday, the lag is Tuesday
    // 10th, so t1 is Wednesday 11th. The milestone t2 follows at the start of Thursday 12th.
    let calendar = WorkCalendar::default().holiday(march(9));
    let rules = SlackRules {
        calendar,
        ..SlackRules::default()
    };
    let tasks = vec![
        task(0, 5, 7),
        task(1, 6, 7),
        Task::milestone(id("t", 2), "M", march(6)),
    ];
    let links = vec![
        link(0, 0, 1, FinishToStart, 1),
        link(1, 1, 2, FinishToStart, 0),
    ];
    let path = solve(tasks, links, &rules);
    assert_eq!(of(&path, 0).early, days(5, 7));
    assert_eq!(of(&path, 1).early, days(11, 12));
    assert_eq!(of(&path, 2).early, days(12, 12));
    assert_eq!(path.end_ms(), Some(midnight(12)));
    assert_eq!(slack(&path), [(0, 0), (0, 0), (0, 0)]);
    assert_eq!(path.contradicted(), [id("d", 0), id("d", 1)]);
}

#[test]
fn crp012_a_given_start_is_the_earliest_one_and_chains_share_one_end() {
    // Chain A: t0 (Monday) then t1, given a week later (Monday 9th): the gap is slack of t0.
    // Chain B: t2 alone, Monday and Tuesday. The end is after Monday 9th (day 6).
    // t0: must finish by day 5, finishes at 1: slack 4. t2: finishes at 2, end 6: slack 4.
    let tasks = vec![task(0, 2, 3), task(1, 9, 10), task(2, 2, 4)];
    let links = vec![link(0, 0, 1, FinishToStart, 0)];
    let rules = SlackRules {
        near_minutes: 4 * 24 * 60,
        ..SlackRules::default()
    };
    let path = solve(tasks, links, &rules);
    assert_eq!(slack(&path), [(4, 4), (0, 0), (4, 4)]);
    assert_eq!(of(&path, 0).level, SlackLevel::NearlyCritical);
    assert_eq!(of(&path, 1).level, SlackLevel::Critical);
    assert!(path.critical_links().is_empty());
    assert!(path.contradicted().is_empty());
}

#[test]
fn crp013_finished_tasks_are_facts_and_as_of_moves_the_rest() {
    // As of Monday 9th. t0 is done: it stays. t1 (Mon 2nd to Fri 6th, 5 days) is 60 % done: 2
    // days are left, on the 9th and 10th. t2 (1 day, not started, given on the 3rd) starts on the
    // 9th, has until the end of the 10th: slack 1. Without the day, progress does not count.
    let tasks = vec![
        task(0, 2, 4).progress(1.0),
        task(1, 2, 7).progress(0.6),
        task(2, 3, 4),
    ];
    let links = vec![link(0, 0, 1, FinishToStart, 0)];
    let rules = SlackRules {
        as_of: Some(march(9)),
        ..SlackRules::default()
    };
    let path = solve(tasks.clone(), links.clone(), &rules);
    assert_eq!(slack(&path), [(-1, -1), (0, 0), (1, 1)]);
    assert_eq!(of(&path, 0).level, SlackLevel::Finished);
    assert_eq!(of(&path, 0).late, days(2, 4));
    assert_eq!(of(&path, 1).early, days(2, 11));
    assert_eq!(of(&path, 2).early, days(9, 10));
    // Done, so the link drives nothing, though the dates still do not keep it.
    assert!(path.critical_links().is_empty());
    assert_eq!(path.contradicted(), [id("d", 0)]);

    let path = solve(tasks, links, &SlackRules::default());
    // t1 follows t0: Wednesday 4th and 5 days, to the end of Tuesday 10th.
    assert_eq!(of(&path, 1).early, days(4, 11));
    assert_eq!(of(&path, 2).early, days(3, 4));
}

/// `top` with the parts t1 (2 days) and t2 (1 day); t3 before it, t4 after it.
fn grouped(links: Vec<Dependency>) -> Result<CriticalPath, ModelError> {
    let tasks = vec![
        Task::group(id("t", 0), "top"),
        task(1, 2, 4).parent(id("t", 0)),
        task(2, 2, 3).parent(id("t", 0)),
        task(3, 2, 3),
        task(4, 2, 3),
    ];
    let plan = Plan::new(tasks, links).unwrap();
    plan.critical_path(&Zone::utc(), &SlackRules::default())
}

#[test]
fn crp030_a_summary_holds_back_its_parts_and_waits_for_all_of_them() {
    // t3 (day 0..1) before the summary: t1 1..3, t2 1..2. t4 after the summary: 3..4.
    // t2 has one day of slack; the summary shows the least slack of its parts.
    let path = grouped(vec![
        link(0, 3, 0, FinishToStart, 0),
        link(1, 0, 4, FinishToStart, 0),
    ])
    .unwrap();
    assert_eq!(slack(&path), [(0, -1), (0, 0), (1, 1), (0, 0), (0, 0)]);
    assert_eq!(of(&path, 0).early, days(3, 5));
    assert_eq!(of(&path, 4).early, days(5, 6));
    assert_eq!(path.critical_links(), [id("d", 0), id("d", 1)]);
}

#[test]
fn crp031_what_a_summary_cannot_say_is_reported_and_cycles_are_refused() {
    let path = grouped(vec![
        link(0, 3, 0, FinishToFinish, 9),
        link(1, 0, 4, StartToStart, 9),
        link(2, 1, 0, FinishToStart, 9),
    ])
    .unwrap();
    assert_eq!(path.ignored(), [id("d", 0), id("d", 1), id("d", 2)]);
    assert_eq!(path.end_ms(), Some(midnight(4)));
    // t4 waits for the whole summary and one of its parts waits for t4.
    let cycle = grouped(vec![
        link(0, 0, 4, FinishToStart, 0),
        link(1, 4, 2, FinishToStart, 0),
    ]);
    let Err(ModelError::DependencyCycle { mut ids }) = cycle else {
        panic!("{cycle:?}");
    };
    ids.sort();
    assert_eq!(ids, [id("t", 0), id("t", 2), id("t", 4)]);
}

#[test]
fn crp022_a_summary_that_is_done_does_not_limit_what_comes_before_it() {
    // t0 (2 days) is followed by a summary whose only part is finished: nothing there can move,
    // so t0 has no slack because it ends the plan, not less than none.
    let tasks = vec![
        task(0, 2, 4),
        Task::group(id("t", 1), "done"),
        task(2, 2, 3).parent(id("t", 1)).progress(1.0),
    ];
    let links = vec![link(0, 0, 1, FinishToStart, 0)];
    let path = solve(tasks, links, &SlackRules::default());
    assert_eq!(of(&path, 0).total_minutes, Some(0));
    assert!(path.critical_links().is_empty());
    // Nor does anything that is done drive what follows it.
    let tasks = vec![
        Task::group(id("t", 0), "done"),
        task(1, 2, 4).parent(id("t", 0)).progress(1.0),
        task(2, 4, 5),
    ];
    let links = vec![link(0, 0, 2, FinishToStart, 0)];
    let path = solve(tasks, links, &SlackRules::default());
    assert_eq!(of(&path, 2).total_minutes, Some(0));
    assert!(path.critical_links().is_empty());
}

#[test]
fn crp032_tasks_without_a_time_are_left_out() {
    let tasks = vec![
        task(0, 2, 3),
        Task::group(id("t", 1), "open"),
        Task::group(id("t", 2), "empty"),
        Task::group(id("t", 3), "part").parent(id("t", 2)),
    ];
    let links = vec![
        link(0, 0, 1, FinishToStart, 0),
        link(1, 0, 2, FinishToStart, 0),
    ];
    let path = solve(tasks, links, &SlackRules::default());
    assert_eq!(path.tasks()[1..], [None, None, None]);
    assert_eq!(path.ignored(), [id("d", 0), id("d", 1)]);
    assert_eq!(of(&path, 0).total_minutes, Some(0));
    assert_eq!(
        solve(Vec::new(), Vec::new(), &SlackRules::default()).end_ms(),
        None
    );
}

#[test]
fn crp014_timed_tasks_count_wall_clock_time_of_working_days() {
    // Berlin changes its clock on Sunday 29 March. t0 runs from Friday noon to Monday noon there:
    // half a Friday and half a Monday, one day of working time. t1, one hour, follows after 30
    // minutes; t2, one hour, is due Monday at 9 and so has slack until t1 ends at 13:30.
    let at = |text| Instant::parse(text).unwrap();
    let timed = |n, from, to| Task::timed(id("t", n), "T", at(from), at(to));
    let tasks = vec![
        timed(0, "2026-03-27T11:00:00Z", "2026-03-30T10:00:00Z"),
        timed(1, "2026-03-27T11:00:00Z", "2026-03-27T12:00:00Z"),
        timed(2, "2026-03-30T07:00:00Z", "2026-03-30T08:00:00Z"),
    ];
    let link = Dependency::new(id("d", 0), id("t", 0), id("t", 1)).lag_minutes(30);
    let plan = Plan::new(tasks, vec![link]).unwrap();
    let zone = Zone::new("Europe/Berlin").unwrap();
    let path = plan.critical_path(&zone, &SlackRules::default()).unwrap();
    let minute = |m: i64| midnight(30) + m * 60_000;
    assert_eq!(
        of(&path, 1).early,
        Span {
            start_ms: minute(12 * 60 + 30),
            end_ms: minute(13 * 60 + 30)
        }
    );
    assert_eq!(of(&path, 2).total_minutes, Some(3 * 60 + 30));
    assert_eq!(of(&path, 0).total_minutes, Some(0));
    assert_eq!(path.critical_links(), [id("d", 0)]);
}

#[test]
fn crp040_a_calendar_without_work_and_times_beyond_the_calendar_are_refused() {
    let plan = Plan::new(vec![task(0, 2, 3)], Vec::new()).unwrap();
    let rules = SlackRules {
        calendar: WorkCalendar::new(&[]),
        ..SlackRules::default()
    };
    let refused = plan.critical_path(&Zone::utc(), &rules);
    assert_eq!(refused, Err(ModelError::InvalidDomain));

    // 1,000 lags of 3,650 days reach past the year 9999.
    let tasks = (0..1_001).map(|n| task(n, 2, 3)).collect();
    let links = (0..1_000)
        .map(|n| link(n, n, n + 1, FinishToStart, 3_650))
        .collect();
    let plan = Plan::new(tasks, links).unwrap();
    let refused = plan.critical_path(&Zone::utc(), &SlackRules::default());
    assert_eq!(refused, Err(ModelError::Overflow));
}

#[test]
fn crp041_ten_thousand_tasks_in_one_chain_and_crosswise() {
    let count = 10_000;
    let tasks = (0..count).map(|n| task(n, 2, 3)).collect();
    let mut links: Vec<Dependency> = (1..count)
        .map(|n| link(n, n - 1, n, FinishToStart, 0))
        .collect();
    links.extend((100..count).map(|n| link(count + n, n - 100, n, StartToStart, 1)));
    // Many holidays, so that a scan of them for every task would be felt.
    let calendar = (0..5_000).fold(WorkCalendar::default(), |c, n| c.holiday(march(3 + 2 * n)));
    let rules = SlackRules {
        calendar: calendar.clone(),
        ..SlackRules::default()
    };
    let path = solve(tasks, links, &rules);
    assert_eq!(path.critical_links().len(), count - 1);
    assert!(
        path.tasks()
            .iter()
            .all(|t| t.unwrap().total_minutes == Some(0))
    );
    let last = of(&path, count - 1).early;
    let day = |ms: i64| Date::from_day_number(ms / DAY_MS).unwrap();
    assert_eq!(
        calendar.working_days(march(2), day(last.end_ms)),
        count as i64
    );
}

// Random plans, and the slow way.

/// A fixed stream of numbers, so that the same plans are tried each time.
fn random(seed: &mut u64, below: usize) -> usize {
    *seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
    usize::try_from(*seed >> 33).unwrap() % below
}

/// A plan of days: blocks of tasks, some under a summary, links only forward, so no cycle.
struct Random {
    calendar: WorkCalendar,
    /// The working days from the day before the plan on.
    worked: Vec<Date>,
    as_of: Option<usize>,
    /// For each task: summary or not, parent, start and length in working days, progress.
    tasks: Vec<(bool, Option<usize>, usize, usize, f64)>,
    links: Vec<(usize, usize, DependencyKind, i64)>,
}

impl Random {
    fn new(seed: &mut u64) -> Random {
        let mut calendar = WorkCalendar::default();
        for _ in 0..random(seed, 6) {
            calendar = calendar.holiday(march(2 + random(seed, 30) as i64));
        }
        let worked = (2..800)
            .map(march)
            .filter(|&d| calendar.is_working(d))
            .collect();
        let as_of = (random(seed, 3) == 0).then(|| random(seed, 8));
        let mut tasks = Vec::new();
        let mut block = Vec::new();
        for number in 0..2 + random(seed, 4) {
            let size = 1 + random(seed, 3);
            let summary = (size > 1 && random(seed, 2) == 0).then_some(tasks.len());
            if summary.is_some() {
                tasks.push((true, None, 0, 0, 0.0));
                block.push(number);
            }
            for _ in 0..size {
                let progress = [0.0, 0.0, 0.0, 0.0, 0.5, 1.0][random(seed, 6)];
                let length = random(seed, 5);
                tasks.push((false, summary, random(seed, 12), length, progress));
                block.push(number);
            }
        }
        let mut links = Vec::new();
        for _ in 0..random(seed, 2 * tasks.len()) {
            let (a, b) = (random(seed, tasks.len()), random(seed, tasks.len()));
            let (a, b) = (a.min(b), a.max(b));
            let inside = tasks[a].0 || tasks[b].0;
            if a == b || (inside && block[a] == block[b]) {
                continue;
            }
            let kind = [FinishToStart, StartToStart, FinishToFinish, StartToFinish];
            let kind = kind[random(seed, 4)];
            links.push((a, b, kind, random(seed, 7) as i64 - 3));
        }
        Random {
            calendar,
            worked,
            as_of,
            tasks,
            links,
        }
    }

    fn plan(&self) -> Plan {
        let tasks = self.tasks.iter().enumerate();
        let tasks = tasks.map(|(n, &(summary, parent, start, length, progress))| {
            if summary {
                return Task::group(id("t", n), "S");
            }
            let from = self.worked[start];
            let task = if length == 0 {
                Task::milestone(id("t", n), "M", from)
            } else {
                let last = self.worked[start + length - 1].day_number();
                let end = Date::from_day_number(last + 1).unwrap();
                Task::days(id("t", n), "T", from, end)
            };
            let task = task.progress(progress);
            parent.map_or(task.clone(), |p| task.parent(id("t", p)))
        });
        let links = self.links.iter().enumerate();
        let links = links.map(|(n, &(a, b, kind, lag))| link(n, a, b, kind, lag));
        Plan::new(tasks.collect(), links.collect()).unwrap()
    }

    fn solve(&self) -> CriticalPath {
        let rules = SlackRules {
            calendar: self.calendar.clone(),
            as_of: self.as_of.map(|at| self.worked[at]),
            near_minutes: 0,
        };
        self.plan().critical_path(&Zone::utc(), &rules).unwrap()
    }

    /// Earliest start and finish in working days, and the end, by stepping until nothing moves.
    /// `held` delays one task: its start may not be earlier than it was plus the days given.
    fn slow(&self, held: Option<(usize, i64)>) -> (Vec<[i64; 2]>, i64) {
        let mut at = vec![[-1000_i64, -1000]; self.tasks.len()];
        for _ in 0..self.tasks.len() + 2 {
            for n in 0..self.tasks.len() {
                at[n] = self.slow_task(&at, n, held);
            }
        }
        let leaves = at.iter().zip(&self.tasks).filter(|(_, t)| !t.0);
        let end = leaves.map(|(a, _)| a[1]).max().unwrap();
        (at, end)
    }

    fn slow_task(&self, at: &[[i64; 2]], n: usize, held: Option<(usize, i64)>) -> [i64; 2] {
        let (summary, parent, start, length, progress) = self.tasks[n];
        let (mut given, length) = (start as i64, length as i64);
        let held = held.filter(|h| h.0 == n).map_or(0, |h| h.1);
        if !summary && progress >= 1.0 {
            return [given, given + length];
        }
        let started = self.as_of.is_some() && progress > 0.0 && length > 0;
        let bounds = |side: usize| {
            let into = self.links.iter().filter(|l| {
                let [first, second] = sides(l.2);
                l.1 == n
                    && second == side
                    && !(self.tasks[l.0].0 && first == 0)
                    && !(summary && side == 1)
            });
            into.map(|l| at[l.0][sides(l.2)[0]] + l.3).max()
        };
        if summary {
            let gate = bounds(0).unwrap_or(-1000);
            let parts = (0..self.tasks.len()).filter(|&c| self.tasks[c].1 == Some(n));
            return [gate, parts.map(|c| at[c][1]).max().unwrap()];
        }
        let gate = parent.map_or(-1000, |p| at[p][0]);
        if started {
            let left = (length as f64 * (1.0 - progress)).ceil() as i64;
            let base = given.max(self.as_of.unwrap() as i64) + left;
            let finish = base.max(bounds(1).unwrap_or(-1000));
            return [given, finish + held];
        }
        given = given.max(self.as_of.map_or(0, |a| a as i64));
        let mut start = given.max(gate).max(bounds(0).unwrap_or(-1000));
        while bounds(1).is_some_and(|b| start + length < b) {
            start += 1;
        }
        [start + held, start + held + length]
    }

    /// Total and free slack in working days by delaying the task until something moves.
    fn slow_slack(&self, n: usize) -> (i64, i64) {
        let (before, end) = self.slow(None);
        let moved = |k: i64| {
            let (after, new_end) = self.slow(Some((n, k)));
            let others =
                (0..self.tasks.len()).any(|m| m != n && !self.tasks[m].0 && after[m] != before[m]);
            (new_end != end, others || new_end != end)
        };
        let total = (1..).find(|&k| moved(k).0).unwrap() - 1;
        let free = (1..).find(|&k| moved(k).1).unwrap() - 1;
        (total, free)
    }

    /// The number of a working day from the start of the plan; `end` counts an excluded end.
    fn number(&self, ms: i64) -> i64 {
        let day = Date::from_day_number(ms / DAY_MS).unwrap();
        self.calendar.working_days(march(2), day)
    }
}

/// Which sides a type joins: 0 the start, 1 the finish.
fn sides(kind: DependencyKind) -> [usize; 2] {
    match kind {
        FinishToStart => [1, 0],
        StartToStart => [0, 0],
        FinishToFinish => [1, 1],
        StartToFinish => [0, 1],
    }
}

#[test]
fn crp020_random_plans_agree_with_the_slow_way() {
    let mut seed = 31;
    for round in 0..600 {
        let random = Random::new(&mut seed);
        let path = random.solve();
        let (early, end) = random.slow(None);
        for (n, &(summary, _, _, length, progress)) in random.tasks.iter().enumerate() {
            if summary || progress >= 1.0 {
                continue;
            }
            let found = of(&path, n);
            let what = format!(
                "round {round}, task {n}: {:?} {:?}",
                random.tasks, random.links
            );
            let as_of = random.as_of;
            let started = as_of.is_some() && progress > 0.0 && length > 0;
            if !started && length > 0 {
                assert_eq!(
                    random.number(found.early.start_ms),
                    early[n][0],
                    "{what} {as_of:?}"
                );
            }
            if length > 0 {
                assert_eq!(
                    random.number(found.early.end_ms),
                    early[n][1],
                    "{what} {as_of:?}"
                );
            }
            let (total, free) = random.slow_slack(n);
            assert_eq!(found.total_minutes, Some(total * DAY), "{what} {as_of:?}");
            assert_eq!(found.free_minutes, Some(free * DAY), "{what} {as_of:?}");
            assert!(total >= free && free >= 0, "{what}");
        }
        // The end, as working days: a milestone at the very end stands a day later.
        let shown = random.number(path.end_ms().unwrap());
        assert!(shown == end, "round {round}: {shown} and {end}");
    }
}

#[test]
fn crp022_a_delay_moves_the_end_only_beyond_the_slack() {
    let mut seed = 2026;
    let mut tried = 0;
    for round in 0..200 {
        let mut random = Random::new(&mut seed);
        random.as_of = None;
        let path = random.solve();
        let end = |p: &CriticalPath, r: &Random| {
            let ends = p.tasks().iter().flatten().zip(&r.tasks);
            ends.map(|(t, _)| r.number(t.early.end_ms)).max().unwrap()
        };
        let before = end(&path, &random);
        for n in 0..random.tasks.len() {
            let (summary, _, start, length, progress) = random.tasks[n];
            if summary || progress >= 1.0 || length == 0 {
                continue;
            }
            let found = of(&path, n);
            let slack = found.total_minutes.unwrap() / DAY;
            let early = random.number(found.early.start_ms);
            for delay in 0..=slack + 1 {
                random.tasks[n].2 = usize::try_from(early + delay).unwrap();
                let after = end(&random.solve(), &random);
                let more = i64::from(delay > slack);
                assert_eq!(
                    after,
                    before + more,
                    "round {round}, task {n}, delay {delay}"
                );
                tried += 1;
            }
            random.tasks[n].2 = start;
        }
    }
    assert!(tried > 500, "{tried}");
}
