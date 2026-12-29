//! How much work each resource has on each day (`PLV-004` to `PLV-010`). All sums are whole
//! numbers in thousandths of a minute, so that they add up exactly.

use super::{Plan, Spans, Units, days_of};
use crate::model::time::{Date, WorkCalendar, Zone};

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
#[derive(Clone, Copy, Debug)]
struct Placed {
    first: i64,
    /// Whether every day of the task counts, because none of them is a working day.
    every: bool,
    /// How many days it loads.
    days: i64,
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

impl Loads {
    /// The work of `plan`, placed on the dates of `zone`. `calendar` holds for the resources
    /// without one of their own.
    pub fn new(plan: &Plan, zone: &Zone, calendar: &WorkCalendar) -> Loads {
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
            let scheduled = &schedule[task];
            let days = days_of(scheduled).filter(|_| scheduled.kind != super::Kind::Milestone);
            let Some([first, end]) = days else {
                without_days[resource] += 1;
                continue;
            };
            let working = match (date(first), date(end)) {
                (Some(a), Some(b)) => calendars[resource].working_days(a, b),
                _ => 0,
            };
            let every = working == 0;
            placed[at] = Some(Placed {
                first,
                every,
                days: if every { end - first } else { working },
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
        let Some(placed) = self.placed[assignment] else {
            return 0;
        };
        if !placed.every && !self.working(resource, day) {
            return 0;
        }
        match plan.assignments()[assignment].units() {
            // A share of days without capacity is nothing.
            Units::Share { .. } if placed.every => 0,
            Units::Share { permille } => i64::from(permille) * self.capacities[resource],
            Units::Work { minutes } => {
                let before = if placed.every {
                    day - placed.first
                } else {
                    match (date(placed.first), date(day)) {
                        (Some(a), Some(b)) => self.calendars[resource].working_days(a, b),
                        _ => return 0,
                    }
                };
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
