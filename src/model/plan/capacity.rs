//! Capacity analysis (`capacity-analysis`): for resources and groups of them, the capacity, load,
//! utilization and over-allocation of any range of days, with the tasks that cause it.
//!
//! The load is that of [`Loads`], so it agrees with the resource view. The capacity of a day may
//! differ: hours and exceptions of the calendar and allocations of the host change it. All sums
//! are whole numbers in thousandths of a minute. Over-allocation is found day by day and resource
//! by resource, and no sum over days or members takes it away.

use std::collections::HashSet;
use std::sync::Arc;

use super::{Cause, Loads, Plan, unique, week_start};
use crate::model::base::{Id, ModelError};
use crate::model::time::{Date, Weekday, WorkCalendar, Zone};

/// The most days of assignments that one analysis holds: each day that an assignment loads counts.
pub const MOST_LOAD_DAYS: usize = 2_000_000;
/// The most percent of an allocation.
const MOST_PERCENT: u32 = 1_000;

/// The days of a range up to which their capacity is added up one by one.
const FEW_DAYS: i64 = 21;

/// How much of its capacity a resource has for this plan during a period.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Allocation {
    /// The resource.
    pub resource: Id,
    /// The share of its capacity, 0 to 1,000 percent.
    pub percent: u32,
    /// The first day of the period.
    pub from: Date,
    /// The day after its last one.
    pub to: Date,
}

/// Resources that are looked at together.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    /// The identity.
    pub id: Id,
    /// The name.
    pub name: String,
    /// Its members.
    pub resources: Vec<Id>,
}

impl Group {
    /// A group of these resources.
    pub fn new(id: Id, name: impl Into<String>, resources: impl IntoIterator<Item = Id>) -> Group {
        Group {
            id,
            name: name.into(),
            resources: resources.into_iter().collect(),
        }
    }
}

/// What the host says about capacity.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CapacityRules {
    /// The calendar of the resources without one of their own.
    pub calendar: WorkCalendar,
    /// The periods in which a resource has less or more than all of its capacity. Those of one
    /// resource do not overlap; outside of them it has all of it.
    pub allocations: Vec<Allocation>,
    /// The groups, shown before the resources.
    pub groups: Vec<Group>,
}

/// Which row of an analysis.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum LineKey {
    /// A group of the rules.
    Group(Id),
    /// A resource of the plan.
    Resource(Id),
}

/// One row: a group or a resource.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    /// Which one.
    pub key: LineKey,
    /// The name of the group or resource.
    pub name: String,
    /// The positions of its resources in the plan.
    pub members: Vec<usize>,
}

impl Line {
    /// Whether it is a group of the rules.
    pub fn is_group(&self) -> bool {
        matches!(self.key, LineKey::Group(_))
    }
}

/// The length of a column of time.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Period {
    /// One day.
    Day,
    /// Seven days.
    #[default]
    Week,
    /// A month of the calendar.
    Month,
}

impl Period {
    /// The first day of the period that holds `day`, for weeks that start on the weekday `first`
    /// (0 is Monday).
    pub fn start(self, day: i64, first: u8) -> i64 {
        match self {
            Period::Day => day,
            Period::Week => week_start(day, first),
            Period::Month => {
                let date = Date::from_day_number(day);
                date.map_or(day, |d| day - i64::from(d.day()) + 1)
            }
        }
    }

    /// The first day of the period that is `by` periods after the one which starts at `start`.
    pub fn step(self, start: i64, by: i64) -> i64 {
        match self {
            Period::Day => start.saturating_add(by),
            Period::Week => start.saturating_add(by.saturating_mul(7)),
            Period::Month => {
                let Some(date) = Date::from_day_number(start) else {
                    return start;
                };
                let months = i64::from(date.year()) * 12 + i64::from(date.month() - 1);
                let months = months.saturating_add(by).clamp(-9999 * 12, 9999 * 12 + 11);
                let year = i16::try_from(months.div_euclid(12)).unwrap_or(0);
                let month = i8::try_from(months.rem_euclid(12) + 1).unwrap_or(1);
                Date::new(year, month, 1).map_or(start, Date::day_number)
            }
        }
    }
}

/// The capacity and load of a line over a range of days.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Figures {
    /// What can be worked, in thousandths of a minute.
    pub capacity: i64,
    /// The work, in thousandths of a minute.
    pub load: i64,
    /// By how much the over-allocated days of the members exceed their capacity, in thousandths
    /// of a minute. Room on other days or of other members is not set off against it.
    pub excess: i64,
    /// On how many days of the range a member is over-allocated.
    pub over_days: u32,
}

impl Figures {
    /// The load as a share of the capacity in thousandths, rounded down; `None` without
    /// capacity.
    pub fn permille(&self) -> Option<i64> {
        let share = self.load.saturating_mul(1_000).checked_div(self.capacity);
        share.filter(|_| self.capacity > 0)
    }

    /// Whether a member is over-allocated on one of the days.
    pub fn is_over(&self) -> bool {
        self.over_days > 0
    }

    /// Whether days are over-allocated although the sums of the range fit (`PLV-008`).
    pub fn is_hidden(&self) -> bool {
        self.is_over() && self.load / 1_000 <= self.capacity / 1_000
    }
}

/// One resource with more work than capacity on one day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OverDay {
    /// The day number.
    pub day: i64,
    /// The position of the resource in the plan.
    pub resource: usize,
    /// In thousandths of a minute.
    pub load: i64,
    /// In thousandths of a minute.
    pub capacity: i64,
}

/// What one assignment puts on one day.
#[derive(Clone, Copy, Debug)]
struct DayLoad {
    day: i64,
    assignment: usize,
    load: i64,
}

#[derive(Clone, Debug, Default)]
struct Held {
    calendar: WorkCalendar,
    minutes: u32,
    /// The allocations as first day, day after the last, percent; in order.
    allocations: Allocations,
    /// What loads the resource, by day and assignment.
    days: Vec<DayLoad>,
    over: Vec<OverDay>,
    without_days: usize,
    /// How many days its assignments have, days off included.
    counted: usize,
}

impl Held {
    /// The same resource with the work of a plan, at most `room` days of it.
    fn loaded(
        mut self,
        plan: &Plan,
        loads: &Loads,
        at: usize,
        room: &mut usize,
    ) -> Result<Held, ModelError> {
        let before = *room;
        self.days = day_loads(plan, loads, at, room)?;
        self.counted = before - *room;
        self.without_days = loads.without_days(at);
        self.find_over(at);
        Ok(self)
    }

    fn capacity(&self, day: i64) -> i64 {
        let Some(date) = Date::from_day_number(day) else {
            return 0;
        };
        if !self.calendar.is_working(date) {
            return 0;
        }
        let minutes = self.calendar.stated_minutes(date).unwrap_or(self.minutes);
        // A thousandth of a minute times percent / 100.
        i64::from(minutes) * i64::from(self.percent(day)) * 10
    }

    /// The capacity of the days from `from` up to and without `to`. A long range is added up by days
    /// of the week, for each stretch with the same allocation, and then by the dates that differ.
    fn capacity_of(&self, from: i64, to: i64) -> i64 {
        let [first, last] = [(-9999, 1, 1), (9999, 12, 31)].map(|(y, m, d)| {
            let date = Date::new(y, m, d);
            date.map_or(0, Date::day_number)
        });
        let (from, to) = (from.max(first), to.min(last + 1));
        if to <= from {
            return 0;
        }
        if to - from <= FEW_DAYS {
            return (from..to).map(|day| self.capacity(day)).sum();
        }
        // The capacity of each day of the week at 100 percent, from the day `from`.
        let week: [i64; 7] = std::array::from_fn(|at| {
            let date = Date::from_day_number(from + at as i64);
            date.map_or(0, |date| self.usual(date.weekday()))
        });
        let stretch = |a: i64, b: i64, percent: u32| {
            let days = b - a;
            let skipped = a - from;
            let sum = (0..7).map(|at| {
                let usual = week[((skipped + at) % 7) as usize];
                usual * ((days - at + 6).div_euclid(7)).max(0)
            });
            sum.sum::<i64>() * i64::from(percent)
        };
        let mut sum = 0;
        let mut next = from;
        let first = self.allocations.partition_point(|a| a.1 <= from);
        for &(a, b, percent) in &self.allocations[first..] {
            if a >= to {
                break;
            }
            let (a, b) = (a.max(from), b.min(to));
            sum += stretch(next, a, 100) + stretch(a, b, percent);
            next = b;
        }
        sum += stretch(next, to, 100);
        let ends = Date::from_day_number(from).zip(Date::from_day_number(to - 1));
        let special = ends.map(|(from, to)| self.calendar.special(from, to));
        for date in special.into_iter().flatten() {
            let day = date.day_number();
            sum += self.capacity(day) - self.usual(date.weekday()) * i64::from(self.percent(day));
        }
        sum
    }

    /// The capacity of a day of the week at one percent, in thousandths of a minute.
    fn usual(&self, day: Weekday) -> i64 {
        let minutes = self.calendar.usual_minutes(day, self.minutes);
        i64::from(minutes) * 10
    }

    /// The share of the resource that the plan may use on a day.
    fn percent(&self, day: i64) -> u32 {
        let at = self.allocations.partition_point(|a| a.0 <= day);
        let allocation = at.checked_sub(1).map(|at| self.allocations[at]);
        allocation.filter(|a| day < a.1).map_or(100, |a| a.2)
    }

    fn loads(&self, from: i64, to: i64) -> &[DayLoad] {
        let start = self.days.partition_point(|d| d.day < from);
        let end = self.days.partition_point(|d| d.day < to);
        &self.days[start..end.max(start)]
    }

    fn over(&self, from: i64, to: i64) -> &[OverDay] {
        let start = self.over.partition_point(|d| d.day < from);
        let end = self.over.partition_point(|d| d.day < to);
        &self.over[start..end.max(start)]
    }

    /// Finds the days on which the load, in whole minutes, exceeds the capacity (`PLV-007`).
    fn find_over(&mut self, resource: usize) {
        let mut over = Vec::new();
        for same in self.days.chunk_by(|a, b| a.day == b.day) {
            let day = same[0].day;
            let load = same.iter().map(|d| d.load).sum::<i64>();
            let capacity = self.capacity(day);
            if load / 1_000 * 1_000 > capacity {
                over.push(OverDay {
                    day,
                    resource,
                    load,
                    capacity,
                });
            }
        }
        self.over = over;
    }
}

/// The capacity and load of the resources of one plan.
#[derive(Clone, Debug, Default)]
pub struct Capacity {
    lines: Vec<Line>,
    /// Shared, so that the analysis of a changed plan keeps what did not change.
    held: Vec<Arc<Held>>,
}

/// The loads of assignments added up, in the order of the assignments.
fn causes_of(plan: &Plan, mut all: Vec<(usize, i64)>) -> Vec<Cause> {
    all.sort_unstable_by_key(|a| a.0);
    all.chunk_by(|a, b| a.0 == b.0)
        .map(|same| Cause {
            assignment: same[0].0,
            task: plan.assigned()[same[0].0][0],
            load: same.iter().map(|a| a.1).sum(),
        })
        .collect()
}

/// The allocations of one resource as first day, day after the last, percent; in order.
type Allocations = Vec<(i64, i64, u32)>;

/// The allocations of each resource as day numbers, checked.
fn allocations(plan: &Plan, rules: &CapacityRules) -> Result<Vec<Allocations>, ModelError> {
    let places = unique(plan.resources().iter().map(|r| r.id()))?;
    let mut out = vec![Vec::new(); places.len()];
    for (index, a) in rules.allocations.iter().enumerate() {
        let unknown = || ModelError::UnknownId {
            id: a.resource.clone(),
        };
        let at = *places.get(&a.resource).ok_or_else(unknown)?;
        if a.percent > MOST_PERCENT {
            return Err(ModelError::InvalidUnits { index });
        }
        if a.to <= a.from {
            return Err(ModelError::InvalidInterval { index });
        }
        out[at].push((a.from.day_number(), a.to.day_number(), a.percent, index));
    }
    out.into_iter()
        .map(|mut all| {
            all.sort_unstable();
            if let Some(pair) = all.windows(2).find(|pair| pair[1].0 < pair[0].1) {
                return Err(ModelError::InvalidInterval { index: pair[1].3 });
            }
            Ok(all.into_iter().map(|a| (a.0, a.1, a.2)).collect())
        })
        .collect()
}

/// The groups of the rules and then the resources of the plan.
fn lines(plan: &Plan, rules: &CapacityRules) -> Result<Vec<Line>, ModelError> {
    let places = unique(plan.resources().iter().map(|r| r.id()))?;
    unique(rules.groups.iter().map(|g| &g.id))?;
    let mut lines = Vec::new();
    for group in &rules.groups {
        let mut seen = HashSet::new();
        let members = group
            .resources
            .iter()
            .map(|id| {
                if !seen.insert(id) {
                    return Err(ModelError::DuplicateId { id: id.clone() });
                }
                let unknown = || ModelError::UnknownId { id: id.clone() };
                places.get(id).copied().ok_or_else(unknown)
            })
            .collect::<Result<Vec<_>, _>>()?;
        lines.push(Line {
            key: LineKey::Group(group.id.clone()),
            name: group.name.clone(),
            members,
        });
    }
    let resources = plan.resources().iter().enumerate();
    lines.extend(resources.map(|(at, r)| Line {
        key: LineKey::Resource(r.id().clone()),
        name: r.name().to_owned(),
        members: vec![at],
    }));
    Ok(lines)
}

/// Each day of each assignment of a resource with its load, at most `room` of them.
fn day_loads(
    plan: &Plan,
    loads: &Loads,
    resource: usize,
    room: &mut usize,
) -> Result<Vec<DayLoad>, ModelError> {
    let mut out = Vec::new();
    for (first, end, assignment) in loads.assigned_days(resource) {
        let days = usize::try_from(end - first).unwrap_or(usize::MAX);
        *room = room.checked_sub(days).ok_or(ModelError::LimitExceeded {
            limit: "capacity_load_days",
        })?;
        for day in first..end {
            let load = loads.on(plan, resource, assignment, day);
            if load > 0 {
                out.push(DayLoad {
                    day,
                    assignment,
                    load,
                });
            }
        }
    }
    out.sort_unstable_by_key(|d| (d.day, d.assignment));
    Ok(out)
}

impl Capacity {
    /// The analysis of `plan`, placed on the dates of `zone`, under `rules`.
    ///
    /// # Errors
    ///
    /// [`ModelError::UnknownId`] and [`ModelError::DuplicateId`] for groups and their members,
    /// [`ModelError::UnknownId`], [`ModelError::InvalidUnits`] (more than 1,000 percent) and
    /// [`ModelError::InvalidInterval`] (an empty period, or one that overlaps another of the
    /// resource) for allocations, and [`ModelError::LimitExceeded`] for assignments that load
    /// more than [`MOST_LOAD_DAYS`] days.
    pub fn new(plan: &Plan, zone: &Zone, rules: &CapacityRules) -> Result<Capacity, ModelError> {
        let lines = lines(plan, rules)?;
        let allocations = allocations(plan, rules)?;
        let loads = Loads::new(plan, zone, &rules.calendar);
        let mut room = MOST_LOAD_DAYS;
        let mut held = Vec::with_capacity(plan.resources().len());
        for ((at, resource), allocations) in plan.resources().iter().enumerate().zip(allocations) {
            let own = resource.work_calendar().unwrap_or(&rules.calendar);
            let one = Held {
                calendar: own.clone(),
                minutes: resource.capacity(),
                allocations,
                ..Held::default()
            };
            held.push(Arc::new(one.loaded(plan, &loads, at, &mut room)?));
        }
        Ok(Capacity { lines, held })
    }

    /// The analysis of a plan that differs from that of this one only for the resources `touched`, as
    /// `Plan::touched` names them.
    pub(crate) fn reworked(
        &self,
        plan: &Plan,
        (zone, rules): (&Zone, &CapacityRules),
        touched: &[usize],
    ) -> Result<Capacity, ModelError> {
        let loads = Loads::of(plan, zone, &rules.calendar, Some(touched));
        let all = self.held.iter().enumerate();
        let others = all.filter(|(at, _)| !touched.contains(at));
        let taken: usize = others.map(|(_, held)| held.counted).sum();
        let mut room = MOST_LOAD_DAYS.saturating_sub(taken);
        let mut out = self.clone();
        for &at in touched {
            if let Some(held) = out.held.get_mut(at) {
                let one = Held {
                    calendar: held.calendar.clone(),
                    minutes: held.minutes,
                    allocations: held.allocations.clone(),
                    ..Held::default()
                };
                *held = Arc::new(one.loaded(plan, &loads, at, &mut room)?);
            }
        }
        Ok(out)
    }

    /// The groups and then the resources.
    pub fn lines(&self) -> &[Line] {
        &self.lines
    }

    /// The position of the line with this key.
    pub fn line_of(&self, key: &LineKey) -> Option<usize> {
        self.lines.iter().position(|line| &line.key == key)
    }

    fn members(&self, line: usize) -> impl Iterator<Item = &Held> {
        let members = self.lines.get(line).map_or(&[][..], |l| &l.members);
        members.iter().map(|&at| &*self.held[at])
    }

    /// The capacity of the resource at `resource` on a day, in thousandths of a minute.
    pub fn day_capacity(&self, resource: usize, day: i64) -> i64 {
        self.held.get(resource).map_or(0, |held| held.capacity(day))
    }

    /// The figures of a line from day `from` up to and without day `to`. The work grows with
    /// the members and with what loads them there.
    pub fn figures(&self, line: usize, from: i64, to: i64) -> Figures {
        let mut out = Figures::default();
        let mut over_days = HashSet::new();
        for held in self.members(line) {
            out.capacity += held.capacity_of(from, to);
            out.load += held.loads(from, to).iter().map(|d| d.load).sum::<i64>();
            for over in held.over(from, to) {
                out.excess += over.load - over.capacity;
                over_days.insert(over.day);
            }
        }
        out.over_days = u32::try_from(over_days.len()).unwrap_or(u32::MAX);
        out
    }

    /// The days of the range on which members are over-allocated, by day and resource.
    pub fn over_days(&self, line: usize, from: i64, to: i64) -> Vec<OverDay> {
        let all = self.members(line).flat_map(|held| held.over(from, to));
        let mut all: Vec<OverDay> = all.copied().collect();
        all.sort_unstable_by_key(|d| (d.day, d.resource));
        all
    }

    /// The days on which a line is over-allocated, unsorted and maybe repeated for a group.
    pub fn all_over(&self, line: usize) -> impl Iterator<Item = i64> + '_ {
        self.members(line)
            .flat_map(|h| h.over.iter().map(|d| d.day))
    }

    /// The assignments that load a line in the range, each with its task and its load there, in
    /// the order of the assignments of the plan.
    pub fn causes(&self, plan: &Plan, line: usize, from: i64, to: i64) -> Vec<Cause> {
        let all = self.members(line).flat_map(|held| held.loads(from, to));
        causes_of(plan, all.map(|d| (d.assignment, d.load)).collect())
    }

    /// The causes of the over-allocation of a line in the range: what the assignments load on
    /// those days and resources that are over-allocated, and nothing else.
    pub fn over_causes(&self, plan: &Plan, line: usize, from: i64, to: i64) -> Vec<Cause> {
        let mut all = Vec::new();
        for held in self.members(line) {
            for over in held.over(from, to) {
                let day = held.loads(over.day, over.day + 1).iter();
                all.extend(day.map(|d| (d.assignment, d.load)));
            }
        }
        causes_of(plan, all)
    }

    /// How many assignments of the members of a line load nothing, their tasks having no days.
    pub fn without_days(&self, line: usize) -> usize {
        self.members(line).map(|h| h.without_days).sum()
    }

    /// The first day that loads anything.
    pub fn first_day(&self) -> Option<i64> {
        let firsts = self.held.iter().filter_map(|h| h.days.first());
        firsts.map(|d| d.day).min()
    }
}
