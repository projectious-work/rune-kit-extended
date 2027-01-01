//! How much work each resource has on each day (`PLV-004` to `PLV-010`). All sums are whole
//! numbers in thousandths of a minute, so that they add up exactly.

use super::{Plan, Spans, Units, days_of};
use crate::model::plot::Span;
use crate::model::time::{DAY_MS, Date, WorkCalendar, Zone};

/// The thousandths of a minute in a minute.
const FINE: i64 = 1_000;

/// The load and capacity of a day or of several.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Bucket {
    /// The work, in thousandths of a minute.
    pub load: i64,
    /// What can be worked, in thousandths of a minute.
    pub capacity: i64,
    /// On how many of the days there is more work than capacity.
    pub over_days: u32,
}

impl Bucket {
    /// Whether one of the days is over-allocated.
    pub fn is_over(&self) -> bool {
        self.over_days > 0
    }
}

/// What one assignment puts on a day or on several.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cause {
    /// The position of the assignment.
    pub assignment: usize,
    /// The position of its task.
    pub task: usize,
    /// In thousandths of a minute.
    pub load: i64,
}

/// One assignment on the days it loads.
#[derive(Clone, Debug)]
struct Placed {
    first: i64,
    /// Whether every day of the task counts, because none of them is a working day.
    every: bool,
    /// How many days it loads.
    days: i64,
    /// The days on which the task pauses from midnight to midnight: first day, day after the last.
    pauses: Vec<[i64; 2]>,
}

/// The work of the resources of one plan.
#[derive(Clone, Debug, Default)]
pub struct Loads {
    /// The calendar of each resource.
    calendars: Vec<WorkCalendar>,
    capacities: Vec<i64>,
    /// For each resource its assignments by the days of their tasks.
    spans: Vec<Spans>,
    placed: Vec<Option<Placed>>,
    without_days: Vec<usize>,
}

/// The date of a day number that came from a date.
fn date(day: i64) -> Option<Date> {
    Date::from_day_number(day)
}

/// The working days from day `from` up to and without day `to`.
fn working_days(calendar: &WorkCalendar, from: i64, to: i64) -> i64 {
    match (date(from), date(to)) {
        (Some(a), Some(b)) => calendar.working_days(a, b),
        _ => 0,
    }
}

/// The days that the pauses of a task take whole, within its days. Not all of its days: a task
/// works before and behind each pause.
fn paused_days(pauses: &[Span], [first, end]: [i64; 2]) -> Vec<[i64; 2]> {
    let whole = pauses.iter().map(|p| {
        let from = p.start_ms.div_euclid(DAY_MS) + i64::from(p.start_ms.rem_euclid(DAY_MS) > 0);
        [from.max(first), p.end_ms.div_euclid(DAY_MS).min(end)]
    });
    whole.filter(|[from, to]| from < to).collect()
}

impl Loads {
    /// The work of `plan`, placed on the dates of `zone`. `calendar` holds for the resources
    /// without one of their own.
    pub fn new(plan: &Plan, zone: &Zone, calendar: &WorkCalendar) -> Loads {
        Loads::of(plan, zone, calendar, None)
    }

    /// The work of a plan that differs from that of these loads only for the resources `touched`, as
    /// `Plan::touched` names them.
    pub(crate) fn reworked(
        &self,
        plan: &Plan,
        (zone, calendar): (&Zone, &WorkCalendar),
        touched: &[usize],
    ) -> Loads {
        let new = Loads::of(plan, zone, calendar, Some(touched));
        let mut out = self.clone();
        out.placed.resize(new.placed.len(), None);
        for (at, placed) in new.placed.into_iter().enumerate() {
            if touched.binary_search(&plan.assigned()[at][1]).is_ok() {
                out.placed[at] = placed;
            }
        }
        for (at, spans) in new.spans.into_iter().enumerate() {
            if touched.contains(&at) {
                out.spans[at] = spans;
                out.without_days[at] = new.without_days[at];
            }
        }
        out
    }

    /// The work of all resources, or only that of some, whose positions are in order.
    pub(super) fn of(
        plan: &Plan,
        zone: &Zone,
        calendar: &WorkCalendar,
        only: Option<&[usize]>,
    ) -> Loads {
        let schedule = plan.schedule(zone);
        let calendars: Vec<WorkCalendar> = plan
            .resources()
            .iter()
            .map(|r| r.work_calendar().unwrap_or(calendar).clone())
            .collect();
        let capacities = plan.resources().iter();
        let capacities = capacities.map(|r| i64::from(r.capacity())).collect();
        let mut items = vec![Vec::new(); calendars.len()];
        let mut without_days = vec![0; calendars.len()];
        let mut placed = vec![None; plan.assignments().len()];
        for (at, &[task, resource]) in plan.assigned().iter().enumerate() {
            if only.is_some_and(|only| only.binary_search(&resource).is_err()) {
                continue;
            }
            let scheduled = &schedule[task];
            let days = days_of(scheduled).filter(|_| scheduled.kind != super::Kind::Milestone);
            let Some([first, end]) = days else {
                without_days[resource] += 1;
                continue;
            };
            let calendar = &calendars[resource];
            let pauses = paused_days(&plan.pauses_of(task, zone), [first, end]);
            let paused = |count: &dyn Fn(i64, i64) -> i64| -> i64 {
                pauses.iter().map(|&[from, to]| count(from, to)).sum()
            };
            let days_in = |from, to| working_days(calendar, from, to);
            let working = days_in(first, end) - paused(&days_in);
            let every = working == 0;
            let all = end - first - paused(&|from, to| to - from);
            placed[at] = Some(Placed {
                first,
                every,
                days: if every { all } else { working },
                pauses,
            });
            items[resource].push((first, end, at));
        }
        Loads {
            calendars,
            capacities,
            spans: items.into_iter().map(Spans::new).collect(),
            placed,
            without_days,
        }
    }

    /// How many assignments of a resource load nothing, their task having no days.
    pub fn without_days(&self, resource: usize) -> usize {
        self.without_days.get(resource).copied().unwrap_or(0)
    }

    /// The first day that any assignment loads.
    pub fn first_day(&self) -> Option<i64> {
        let firsts = self.spans.iter().filter_map(Spans::extent);
        firsts.map(|e| e[0]).min()
    }

    fn working(&self, resource: usize, day: i64) -> bool {
        date(day).is_some_and(|d| self.calendars[resource].is_working(d))
    }

    /// The assignments of a resource that have days: first day, day after the last, position.
    pub(super) fn assigned_days(&self, resource: usize) -> Vec<(i64, i64, usize)> {
        let spans = self.spans.get(resource);
        spans.map_or_else(Vec::new, |s| s.overlapping(i64::MIN, i64::MAX))
    }

    /// What an assignment puts on one day of its task.
    pub(super) fn on(&self, plan: &Plan, resource: usize, assignment: usize, day: i64) -> i64 {
        let Some(placed) = &self.placed[assignment] else {
            return 0;
        };
        if placed.pauses.iter().any(|p| (p[0]..p[1]).contains(&day)) {
            return 0;
        }
        if !placed.every && !self.working(resource, day) {
            return 0;
        }
        match plan.assignments()[assignment].units() {
            // A share of days without capacity is nothing.
            Units::Share { .. } if placed.every => 0,
            Units::Share { permille } => i64::from(permille) * self.capacities[resource],
            Units::Work { minutes } => {
                let count = |from: i64, to: i64| {
                    if placed.every {
                        to - from
                    } else {
                        working_days(&self.calendars[resource], from, to)
                    }
                };
                // Pauses that begin later end later too.
                let gone = placed.pauses.iter().take_while(|p| p[1] <= day);
                let gone: i64 = gone.map(|p| count(p[0], p[1])).sum();
                let before = count(placed.first, day) - gone;
                let total = i64::from(minutes) * FINE;
                (before + 1) * total / placed.days - before * total / placed.days
            }
        }
    }

    /// The load and capacity of a resource from day `from` up to and without day `to`.
    pub fn bucket(&self, plan: &Plan, resource: usize, from: i64, to: i64) -> Bucket {
        let mut out = Bucket::default();
        let Some(spans) = self.spans.get(resource) else {
            return out;
        };
        let near = spans.overlapping(from, to);
        for day in from..to {
            let capacity = if self.working(resource, day) {
                self.capacities[resource]
            } else {
                0
            };
            let load: i64 = near
                .iter()
                .filter(|&&(first, end, _)| first <= day && day < end)
                .map(|&(.., at)| self.on(plan, resource, at, day))
                .sum();
            out.load += load;
            out.capacity += capacity * FINE;
            out.over_days += u32::from(load / FINE > capacity);
        }
        out
    }

    /// The assignments that load a resource from day `from` up to and without day `to`, in the
    /// order of their start.
    pub fn causes(&self, plan: &Plan, resource: usize, from: i64, to: i64) -> Vec<Cause> {
        let Some(spans) = self.spans.get(resource) else {
            return Vec::new();
        };
        let near = spans.overlapping(from, to).into_iter();
        near.filter_map(|(first, end, at)| {
            let days = from.max(first)..to.min(end);
            let load = days.map(|day| self.on(plan, resource, at, day)).sum();
            let task = plan.assigned()[at][0];
            (load > 0).then_some(Cause {
                assignment: at,
                task,
                load,
            })
        })
        .collect()
    }
}
