//! Reads the XML format of Project.

use std::collections::{HashMap, HashSet};

use roxmltree::{Document, Node, ParsingOptions};

use super::detail::{Run, pauses, with_rules};
use super::times::{after_day, border, ends_of, read_clock, read_time, starts_day};
use super::{
    ExchangeError, ExchangeLimits, HOURS, LossKind, Losses, MOST_LEVELS, ReadProject, guard,
};
use crate::model::base::{Id, ModelError};
use crate::model::plan::{
    Assignment, Baseline, Dependency, DependencyKind, MOST_PAUSES, Plan, Planned, Resource, Task,
    Timing,
};
use crate::model::time::{DAY_MS, Date, Instant, Weekday, WorkCalendar, WorkInterval, Zone};

/// The longest lag of a dependency in minutes: ten years.
const MOST_LAG: i64 = 3_650 * 24 * 60;
/// The most days that one exception of a calendar may span.
const MOST_DAYS: i64 = 3_660;
/// The most exceptions of all calendars, with those that they take from others.
const MOST_EXCEPTIONS: usize = 500_000;
/// The most exceptions in the calendars of all resources: each resource holds its own copy.
const MOST_COPIED: usize = 1_000_000;

/// The child element with this name, whatever its namespace: older files have another one.
pub(super) fn child<'a, 'b>(node: Node<'a, 'b>, name: &str) -> Option<Node<'a, 'b>> {
    node.children()
        .find(|c| c.is_element() && c.tag_name().name() == name)
}

pub(super) fn children<'a, 'b: 'a>(
    node: Option<Node<'a, 'b>>,
    name: &'static str,
) -> impl Iterator<Item = Node<'a, 'b>> {
    let all = node.into_iter().flat_map(|n| n.children());
    all.filter(move |c| c.is_element() && c.tag_name().name() == name)
}

pub(super) fn value<'a>(node: Node<'a, '_>, name: &str) -> Option<&'a str> {
    let text = child(node, name)?.text()?.trim();
    (!text.is_empty()).then_some(text)
}

pub(super) fn number(node: Node<'_, '_>, name: &str) -> Option<i64> {
    value(node, name)?.parse().ok()
}

fn real(node: Node<'_, '_>, name: &str) -> Option<f64> {
    let real: f64 = value(node, name)?.parse().ok()?;
    real.is_finite().then_some(real)
}

fn flag(node: Node<'_, '_>, name: &str) -> bool {
    matches!(value(node, name), Some("1" | "true"))
}

/// The plan of a file that Project saved as XML, with its times on the clock of `zone`: the file
/// has none of its own.
///
/// It takes a while for a large file, so a host may call it on a thread of its own.
///
/// # Errors
///
/// [`ExchangeError::Xml`] and [`ExchangeError::NotAProject`] for other text, and
/// [`ExchangeError::Model`] beyond the limits and for a number that two tasks share.
pub fn read_project(
    text: &str,
    zone: &Zone,
    limits: ExchangeLimits,
) -> Result<ReadProject, ExchangeError> {
    let refuse = |limit| ExchangeError::Model(ModelError::LimitExceeded { limit });
    if text.len() > limits.bytes {
        return Err(refuse("exchange_bytes"));
    }
    if let Some(at) = guard::refused(text) {
        let line = guard::line_of(text, at);
        return Err(ExchangeError::Xml { line });
    }
    let options = ParsingOptions {
        allow_dtd: false,
        nodes_limit: 20_000_000,
        ..ParsingOptions::default()
    };
    let document = Document::parse_with_options(text, options).map_err(|error| {
        let line = error.pos().row as usize;
        ExchangeError::Xml { line }
    })?;
    let project = document.root_element();
    if project.tag_name().name() != "Project" {
        return Err(ExchangeError::NotAProject);
    }
    for (list, item) in [
        ("Tasks", "Task"),
        ("Resources", "Resource"),
        ("Assignments", "Assignment"),
        ("Calendars", "Calendar"),
    ] {
        if children(child(project, list), item).count() > limits.items {
            return Err(refuse("exchange_items"));
        }
    }
    let mut reader = Reader {
        project,
        zone,
        limits,
        losses: Losses::default(),
        minutes_per_day: number(project, "MinutesPerDay")
            .filter(|m| (1..=1440).contains(m))
            .unwrap_or(480),
        calendars: HashMap::new(),
        pauses: HashMap::new(),
    };
    reader.calendars = reader.read_calendars();
    let calendar = reader.calendar(number(project, "CalendarUID"));
    let known = |uid| reader.calendars.get(&uid).map(|known| &known.calendar);
    reader.pauses = pauses(project, &calendar, known);
    let (tasks, baseline) = reader.tasks(&calendar)?;
    let links = reader.links(&tasks)?;
    let plan = Plan::new(tasks, links)?;
    let plan = reader.resources(plan, &calendar)?;
    let name = value(project, "Title").or_else(|| value(project, "Name"));
    Ok(ReadProject {
        name: name.unwrap_or_default().to_owned(),
        plan,
        calendar,
        baseline,
        losses: reader.losses.list(),
    })
}

struct Reader<'a, 'b> {
    project: Node<'a, 'b>,
    zone: &'a Zone,
    limits: ExchangeLimits,
    losses: Losses,
    minutes_per_day: i64,
    calendars: HashMap<i64, Known>,
    /// The pauses of the tasks that have some; `None` where they could not be found out.
    pauses: HashMap<i64, Option<Vec<Run>>>,
}

/// A calendar and how many exceptions it has.
struct Known {
    calendar: WorkCalendar,
    exceptions: usize,
}

/// What a file says about the hours of a day.
fn intervals(node: Node<'_, '_>) -> Vec<WorkInterval> {
    let times = children(child(node, "WorkingTimes"), "WorkingTime").filter_map(|time| {
        let minute = |name| Some((read_clock(value(time, name)?)? / 60_000) as u16);
        let (start, end) = (minute("FromTime")?, minute("ToTime")?);
        // Midnight at the end is the end of the day.
        let interval = WorkInterval::new(start, if end == 0 { 1440 } else { end });
        (interval.start < interval.end).then_some(interval)
    });
    let mut all: Vec<WorkInterval> = times.take(10).collect();
    all.sort_unstable();
    // Hours that touch or overlap are one.
    let mut out: Vec<WorkInterval> = Vec::new();
    for next in all {
        match out.last_mut() {
            Some(last) if next.start <= last.end => last.end = last.end.max(next.end),
            _ => out.push(next),
        }
    }
    out
}

/// The calendar with the hours of one more date. They come from [`intervals`] or a calendar, so
/// they are in order.
fn with_exception(calendar: WorkCalendar, date: Date, own: &[WorkInterval]) -> WorkCalendar {
    calendar.exception(date, own).unwrap_or_else(|_| standard())
}

/// The calendar that a file has unless it says otherwise.
fn standard() -> WorkCalendar {
    let plain = WorkCalendar::default();
    plain.clone().hours(&HOURS).unwrap_or(plain)
}

impl<'a, 'b: 'a> Reader<'a, 'b> {
    fn calendar(&self, uid: Option<i64>) -> WorkCalendar {
        let known = uid.and_then(|uid| self.calendars.get(&uid));
        known.map_or_else(standard, |known| known.calendar.clone())
    }

    fn read_calendars(&mut self) -> HashMap<i64, Known> {
        let nodes: Vec<_> = children(child(self.project, "Calendars"), "Calendar")
            .filter_map(|node| Some((number(node, "UID")?, node)))
            .collect();
        let mut out: HashMap<i64, Known> = HashMap::new();
        let mut days = 0;
        // A calendar builds on another one that builds on none.
        for based in [false, true] {
            for &(uid, node) in &nodes {
                let base = number(node, "BaseCalendarUID").filter(|&b| b >= 0 && b != uid);
                if base.is_some() == based {
                    let base = base.and_then(|b| out.get(&b));
                    let calendar = self.read_calendar(node, base, &mut days);
                    let exceptions = calendar.exceptions().count();
                    let known = Known {
                        calendar,
                        exceptions,
                    };
                    out.insert(uid, known);
                }
            }
        }
        out
    }

    fn read_calendar(
        &mut self,
        node: Node<'_, '_>,
        base: Option<&Known>,
        days: &mut usize,
    ) -> WorkCalendar {
        let plain = standard();
        let (base, inherited) = base.map_or((&plain, 0), |b| (&b.calendar, b.exceptions));
        let mut works = Weekday::ALL.map(|day| base.works_on(day));
        let mut hours = Weekday::ALL.map(|day| base.intervals_of(day).to_vec());
        let mut single = Vec::new();
        for day in children(child(node, "WeekDays"), "WeekDay") {
            match number(day, "DayType") {
                // Sunday is the first day.
                Some(at @ 1..=7) => {
                    let at = (at as usize + 5) % 7;
                    works[at] = flag(day, "DayWorking");
                    let own = intervals(day);
                    if !own.is_empty() {
                        hours[at] = own;
                    }
                }
                _ => single.push(day),
            }
        }
        single.extend(children(child(node, "Exceptions"), "Exception"));
        let worked: Vec<Weekday> = Weekday::ALL
            .into_iter()
            .filter(|&day| works[day as usize])
            .collect();
        let mut out = WorkCalendar::new(&worked);
        for &day in &worked {
            let own = &hours[day as usize];
            let own = if own.is_empty() { &HOURS[..] } else { own };
            out = out.hours_on(day, own).unwrap_or_else(|_| standard());
        }
        if *days + inherited <= MOST_EXCEPTIONS {
            *days += inherited;
            for (date, own) in base.exceptions() {
                out = with_exception(out, date, own);
            }
        } else {
            self.losses.add(LossKind::CalendarException, None);
        }
        self.exceptions(out, &single, days)
    }

    fn exceptions(
        &mut self,
        calendar: WorkCalendar,
        nodes: &[Node<'_, '_>],
        days: &mut usize,
    ) -> WorkCalendar {
        let mut out = calendar;
        for &node in nodes {
            let day = |name| {
                let period = child(node, "TimePeriod")?;
                Some(read_time(value(period, name)?)?.div_euclid(DAY_MS))
            };
            // Type 1 is a run of days; the others come again by a rule.
            let repeated = number(node, "Type").is_some_and(|t| t != 1)
                || number(node, "Period").is_some_and(|p| p > 1);
            let (Some(from), Some(to)) = (day("FromDate"), day("ToDate")) else {
                self.losses.add(LossKind::CalendarException, None);
                continue;
            };
            let own = intervals(node);
            let working = flag(node, "DayWorking");
            let count = to - from + 1;
            let fits = (1..=MOST_DAYS).contains(&count);
            if repeated || !fits || *days + count as usize > MOST_EXCEPTIONS {
                self.losses.add(LossKind::CalendarException, None);
                continue;
            }
            *days += count as usize;
            let own = match (working, own.is_empty()) {
                (false, _) => Vec::new(),
                (true, true) => HOURS.to_vec(),
                (true, false) => own,
            };
            for date in (from..=to).filter_map(Date::from_day_number) {
                out = with_exception(out, date, &own);
            }
        }
        out
    }

    fn instant(&self, wall: i64) -> Option<Instant> {
        self.zone.instant_of_wall(wall)
    }

    /// The tasks in the order of the file, and the dates of the first baseline.
    fn tasks(
        &mut self,
        calendar: &WorkCalendar,
    ) -> Result<(Vec<Task>, Option<Baseline>), ModelError> {
        let mut out = Vec::new();
        let mut planned = Vec::new();
        // The last task of each level.
        let mut above: Vec<(i64, Id)> = Vec::new();
        for node in children(child(self.project, "Tasks"), "Task") {
            let Some(uid) = number(node, "UID") else {
                continue;
            };
            // Number 0 is the project itself, and an empty line has no task.
            if uid == 0 || flag(node, "IsNull") {
                continue;
            }
            let id = Id::new(uid.to_string());
            if value(node, "Active") == Some("0") {
                self.losses.add(LossKind::Inactive, Some(&id));
                continue;
            }
            self.left_out(node, &id);
            let level = number(node, "OutlineLevel").unwrap_or(1);
            while above.last().is_some_and(|(of, _)| *of >= level) {
                above.pop();
            }
            if above.len() >= MOST_LEVELS {
                above.truncate(MOST_LEVELS - 1);
                self.losses.add(LossKind::Depth, Some(&id));
            }
            let task = self.task(node, &id, calendar);
            let task = self.paused(task, uid, calendar);
            let mut task = with_rules(task, node, calendar, &mut self.losses);
            if let Some((_, parent)) = above.last() {
                task = task.parent(parent.clone());
            }
            above.push((level, id.clone()));
            // A plan computes the progress of a summary from its parts.
            let done = real(node, "PercentComplete").filter(|_| !flag(node, "Summary"));
            let done = done.unwrap_or(0.0);
            out.push(task.progress((done / 100.0).clamp(0.0, 1.0)));
            planned.extend(self.planned(node, &id, calendar));
        }
        let baseline = if planned.is_empty() {
            None
        } else {
            Some(Baseline::new("Baseline", planned)?)
        };
        Ok((out, baseline))
    }

    /// Counts what a plan has no place for.
    fn left_out(&mut self, node: Node<'_, '_>, id: &Id) {
        let costs = ["FixedCost", "Cost", "ActualCost"];
        let losses = [
            (
                LossKind::Cost,
                costs
                    .iter()
                    .any(|c| real(node, c).is_some_and(|c| c != 0.0)),
            ),
            (LossKind::Notes, value(node, "Notes").is_some()),
        ];
        for (kind, _) in losses.into_iter().filter(|l| l.1) {
            self.losses.add(kind, Some(id));
        }
    }

    fn task(&mut self, node: Node<'_, '_>, id: &Id, calendar: &WorkCalendar) -> Task {
        let title = value(node, "Name").unwrap_or_default();
        if flag(node, "Summary") {
            return Task::group(id.clone(), title);
        }
        let time = |name| value(node, name).map(read_time);
        let (start, end) = (time("Start"), time("Finish"));
        if start.is_none() && end.is_none() {
            return Task::group(id.clone(), title);
        }
        let marked = flag(node, "Milestone");
        let spans = start.flatten().zip(end.flatten());
        let task = spans.and_then(|(start, end)| {
            if start == end {
                return Some(if starts_day(calendar, start) {
                    let day = Date::from_day_number(start.div_euclid(DAY_MS))?;
                    Task::milestone(id.clone(), title, day)
                } else {
                    Task::timed_milestone(id.clone(), title, self.instant(start)?)
                });
            }
            Some(match self.days(start, end, calendar) {
                Some([start, end]) => Task::days(id.clone(), title, start, end),
                None => {
                    let (from, to) = (self.instant(start)?, self.instant(end)?);
                    (from < to).then(|| Task::timed(id.clone(), title, from, to))?
                }
            })
        });
        match task {
            Some(task) => {
                if marked && !task.is_milestone() {
                    self.losses.add(LossKind::LongMilestone, Some(id));
                }
                task
            }
            None => {
                self.losses.add(LossKind::Dates, Some(id));
                Task::group(id.clone(), title)
            }
        }
    }

    /// The task with its pauses. One of days whose pauses are none of whole days becomes one with
    /// times.
    fn paused(&mut self, task: Task, uid: i64, calendar: &WorkCalendar) -> Task {
        let Some(pauses) = self.pauses.remove(&uid) else {
            return task;
        };
        let found = pauses
            .filter(|all| all.len() <= MOST_PAUSES)
            .and_then(|all| {
                let of_days = |all| days_paused(&task, all, calendar);
                of_days(&all).or_else(|| self.times_paused(&task, &all, calendar))
            });
        found.unwrap_or_else(|| {
            self.losses.add(LossKind::Pause, Some(task.id()));
            task
        })
    }

    fn times_paused(&self, task: &Task, pauses: &[Run], calendar: &WorkCalendar) -> Option<Task> {
        let [start, end] = match task.timing()? {
            Timing::Times { start, end } => [start, end],
            Timing::Days { start, end } => {
                let last = end.day_number() - 1;
                let first = start.day_number();
                let from = first * DAY_MS + ends_of(calendar, first)[0];
                [
                    self.instant(from)?,
                    self.instant(last * DAY_MS + ends_of(calendar, last)[1])?,
                ]
            }
        };
        let all = pauses
            .iter()
            .map(|&[from, to]| Some([self.instant(from)?, self.instant(to)?]))
            .collect::<Option<Vec<_>>>()?;
        within([start, end], &all).then_some(())?;
        let pauses = all
            .into_iter()
            .map(|[start, end]| Timing::Times { start, end });
        Some(Task::timed(task.id().clone(), task.title(), start, end).pauses(pauses))
    }

    /// The first day and the day after the last one of a time that takes whole days.
    fn days(&self, start: i64, end: i64, calendar: &WorkCalendar) -> Option<[Date; 2]> {
        let first = starts_day(calendar, start).then(|| start.div_euclid(DAY_MS))?;
        let after = after_day(calendar, end).filter(|&after| after > first)?;
        Some([Date::from_day_number(first)?, Date::from_day_number(after)?])
    }

    fn planned(&mut self, node: Node<'_, '_>, id: &Id, calendar: &WorkCalendar) -> Option<Planned> {
        let all: Vec<_> = children(Some(node), "Baseline").collect();
        let first = |b: &&Node<'_, '_>| number(**b, "Number").unwrap_or(0) == 0;
        if all.iter().any(|b| !first(&b)) {
            self.losses.add(LossKind::Baselines, Some(id));
        }
        let found = *all.iter().find(first)?;
        let start = read_time(value(found, "Start")?)?;
        let end = read_time(value(found, "Finish")?)?;
        if start == end {
            return Some(if starts_day(calendar, start) {
                let day = Date::from_day_number(start.div_euclid(DAY_MS))?;
                Planned::milestone(id.clone(), day)
            } else {
                Planned::timed_milestone(id.clone(), self.instant(start)?)
            });
        }
        if let Some([start, end]) = self.days(start, end, calendar) {
            return Some(Planned::days(id.clone(), start, end));
        }
        let (from, to) = (self.instant(start)?, self.instant(end)?);
        (from < to).then(|| Planned::timed(id.clone(), from, to))
    }

    /// The links between tasks that the plan has. Those that close a circle are left out.
    fn links(&mut self, tasks: &[Task]) -> Result<Vec<Dependency>, ModelError> {
        let places: HashMap<&Id, usize> =
            tasks.iter().zip(0..).map(|(t, at)| (t.id(), at)).collect();
        let mut out = Vec::new();
        let mut ends = Vec::new();
        for node in children(child(self.project, "Tasks"), "Task") {
            let Some(to) = number(node, "UID").map(|uid| Id::new(uid.to_string())) else {
                continue;
            };
            let Some(&to_at) = places.get(&to) else {
                continue;
            };
            for link in children(Some(node), "PredecessorLink") {
                if out.len() >= self.limits.items {
                    let limit = "exchange_items";
                    return Err(ModelError::LimitExceeded { limit });
                }
                let from = number(link, "PredecessorUID").map(|uid| Id::new(uid.to_string()));
                let found = from.and_then(|from| Some((*places.get(&from)?, from)));
                let Some((from_at, from)) = found.filter(|_| !flag(link, "CrossProject")) else {
                    self.losses.add(LossKind::Link, Some(&to));
                    continue;
                };
                let kind = match number(link, "Type") {
                    Some(0) => DependencyKind::FinishToFinish,
                    Some(2) => DependencyKind::StartToFinish,
                    Some(3) => DependencyKind::StartToStart,
                    _ => DependencyKind::FinishToStart,
                };
                let id = Id::new(format!("link-{}", out.len() + 1));
                let lag = self.lag(link, &to);
                let link = Dependency::new(id, from, to.clone()).kind(kind);
                out.push(link.lag_minutes(lag));
                ends.push([from_at, to_at]);
            }
        }
        let closing = closing(tasks.len(), &ends);
        for (link, _) in out.iter().zip(&closing).filter(|(_, closes)| **closes) {
            self.losses.add(LossKind::Link, Some(link.to()));
        }
        let kept = out.into_iter().zip(closing).filter(|(_, closes)| !closes);
        Ok(kept.map(|(link, _)| link).collect())
    }

    fn lag(&mut self, link: Node<'_, '_>, to: &Id) -> i64 {
        let tenths = number(link, "LinkLag").unwrap_or(0);
        if tenths == 0 {
            return 0;
        }
        // The formats from 35 on are those from 3 on with a question mark.
        let format = number(link, "LagFormat").unwrap_or(7);
        let format = if format >= 35 { format - 32 } else { format };
        let minutes = tenths / 10;
        if matches!(format, 19 | 20) || minutes.saturating_abs() > MOST_LAG {
            self.losses.add(LossKind::Lag, Some(to));
            return 0;
        }
        // The formats with an even number count all time, not only that of work.
        if format % 2 == 0 {
            return minutes;
        }
        self.losses.add(LossKind::WorkingLag, Some(to));
        let days = minutes / self.minutes_per_day * 1440;
        if minutes % self.minutes_per_day == 0 && days.abs() <= MOST_LAG {
            days
        } else {
            minutes
        }
    }

    fn resources(&mut self, plan: Plan, project: &WorkCalendar) -> Result<Plan, ModelError> {
        let mut out = Vec::new();
        // How much of Project's whole a resource can give.
        let mut most = HashMap::new();
        // Which calendars differ from that of the project: comparing them takes as long as they are.
        let own: HashMap<i64, bool> = self
            .calendars
            .iter()
            .map(|(&uid, known)| (uid, known.calendar != *project))
            .collect();
        let mut copied = 0;
        for node in children(child(self.project, "Resources"), "Resource") {
            let Some(uid) = number(node, "UID").filter(|&uid| uid != 0) else {
                continue;
            };
            let id = Id::new(uid.to_string());
            if flag(node, "IsNull") {
                continue;
            }
            if number(node, "Type").is_some_and(|kind| kind != 1) {
                self.losses.add(LossKind::Material, Some(&id));
                continue;
            }
            let units = real(node, "MaxUnits").filter(|u| *u > 0.0).unwrap_or(1.0);
            // A day has no more minutes; a team of several people is as much as fits.
            let minutes = (units * self.minutes_per_day as f64)
                .round()
                .clamp(1.0, 1440.0);
            let name = value(node, "Name").unwrap_or_default();
            let mut resource = Resource::new(id.clone(), name, minutes as u32);
            let uid = number(node, "CalendarUID").filter(|uid| own.get(uid) == Some(&true));
            if let Some(known) = uid.and_then(|uid| self.calendars.get(&uid)) {
                if copied + known.exceptions <= MOST_COPIED {
                    copied += known.exceptions;
                    resource = resource.calendar(known.calendar.clone());
                } else {
                    self.losses.add(LossKind::CalendarException, Some(&id));
                }
            }
            out.push(resource);
            most.insert(id, minutes / self.minutes_per_day as f64);
        }
        let mut assignments = Vec::new();
        let mut seen = HashSet::new();
        for (at, node) in children(child(self.project, "Assignments"), "Assignment").enumerate() {
            let id = |name| number(node, name).map(|uid| Id::new(uid.to_string()));
            let (task, resource) = (id("TaskUID"), id("ResourceUID"));
            // Project writes one without a resource for each task that nobody has.
            if number(node, "ResourceUID").is_none_or(|uid| uid <= 0) {
                continue;
            }
            let units = real(node, "Units").unwrap_or(1.0);
            let share = resource
                .as_ref()
                .and_then(|r| most.get(r))
                .map(|most| (units / most * 1000.0).round())
                .filter(|share| (1.0..=10_000.0).contains(share));
            let known = task.clone().filter(|t| plan.task(t).is_some());
            let (Some(task_id), Some(resource), Some(share)) = (known, resource, share) else {
                self.losses.add(LossKind::Assignment, task.as_ref());
                continue;
            };
            let own =
                number(node, "UID").map_or_else(|| format!("row-{at}"), |uid| uid.to_string());
            let id = Id::new(own);
            if !seen.insert(id.clone()) {
                self.losses.add(LossKind::Assignment, Some(&task_id));
                continue;
            }
            assignments.push(Assignment::share(id, task_id, resource, share as u32));
        }
        plan.with_resources(out, assignments)
    }
}

/// Whether the pauses stand within the time in order, with work around each of them.
fn within<T: PartialOrd + Copy>([start, end]: [T; 2], pauses: &[[T; 2]]) -> bool {
    let all: Vec<T> = [start]
        .into_iter()
        .chain(pauses.iter().flatten().copied())
        .chain([end])
        .collect();
    all.is_sorted_by(|a, b| a < b)
}

/// A task of days with pauses of whole days, if they are that.
fn days_paused(task: &Task, pauses: &[Run], calendar: &WorkCalendar) -> Option<Task> {
    let Some(Timing::Days { start, end }) = task.timing() else {
        return None;
    };
    let day = |wall| Date::from_day_number(border(calendar, wall)?);
    let all = pauses
        .iter()
        .map(|&[from, to]| Some([day(from)?, day(to)?]))
        .collect::<Option<Vec<_>>>()?;
    let pauses = all.iter().map(|&[start, end]| Timing::Days { start, end });
    within([start, end], &all).then(|| task.clone().pauses(pauses))
}

/// Which of the links close a circle, so that the others form none: those to a task from which a
/// walk along the links, begun at the first task, still stands.
fn closing(tasks: usize, links: &[[usize; 2]]) -> Vec<bool> {
    let mut leaving = vec![Vec::new(); tasks];
    for (at, &[from, to]) in links.iter().enumerate() {
        leaving[from].push((at, to));
    }
    let mut out = vec![false; links.len()];
    // 0 for not seen, 1 for on the way, 2 for done.
    let mut seen = vec![0_u8; tasks];
    for first in 0..tasks {
        if seen[first] != 0 {
            continue;
        }
        seen[first] = 1;
        let mut way = vec![(first, 0)];
        while let Some((task, next)) = way.last_mut() {
            let Some(&(link, to)) = leaving[*task].get(*next) else {
                seen[*task] = 2;
                way.pop();
                continue;
            };
            *next += 1;
            match seen[to] {
                0 => {
                    seen[to] = 1;
                    way.push((to, 0));
                }
                1 => out[link] = true,
                _ => {}
            }
        }
    }
    out
}
