//! Writes the XML format of Project.

use std::collections::{HashMap, HashSet};
use std::fmt::Write;

use super::detail::{Run, has_work};
use super::times::{clock, ends_of, write_time};
use super::{HOURS, Loss, LossKind, Losses, MOST_LEVELS};
use crate::model::base::Id;
use crate::model::export::xml;
use crate::model::plan::{
    Baseline, ConstraintKind, DependencyKind, Kind, Plan, Scheduled, Task, Timing, Units,
};
use crate::model::time::{DAY_MS, Date, Weekday, WorkCalendar, WorkInterval, Zone};

/// The days that Project knows: from 1984-01-01 to 2149-12-31.
const DAYS: std::ops::RangeInclusive<i64> = 5_113..=65_744;
const MINUTE_MS: i64 = 60_000;
/// The number of the resource of an assignment that nobody has.
const NOBODY: i32 = -65_535;

/// What is written besides the plan.
#[derive(Clone, Copy, Debug)]
pub struct WriteProject<'a> {
    /// The title of the project.
    pub name: &'a str,
    /// Where the times of the plan are told; the file says them without a zone.
    pub zone: &'a Zone,
    /// The calendar of the project.
    pub calendar: &'a WorkCalendar,
    /// Planned dates that become the first baseline.
    pub baseline: Option<&'a Baseline>,
}

/// The text of an XML file that Project opens, and what it does not tell of the plan.
///
/// Every task is written as "manually scheduled", so that Project keeps its dates. The numbers of
/// tasks and resources are their identities where all of those are numbers, and count from 1
/// otherwise.
pub fn write_project(plan: &Plan, with: WriteProject<'_>) -> (String, Vec<Loss>) {
    let mut writer = Writer {
        out: String::from("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n"),
        losses: Losses::default(),
        zone: with.zone,
        original: with.calendar,
        calendar: with.calendar.clone(),
        own: HashMap::new(),
        runs: HashMap::new(),
    };
    writer.calendar = writer.stated(with.calendar);
    writer.project(plan, &with);
    (writer.out, writer.losses.list())
}

struct Writer<'a> {
    out: String,
    losses: Losses,
    zone: &'a Zone,
    /// The calendar of the project as the host gave it.
    original: &'a WorkCalendar,
    /// The same with hours for every working day.
    calendar: WorkCalendar,
    /// The same of the resources that have an own one, by their position.
    own: HashMap<usize, WorkCalendar>,
    /// When the tasks with pauses are worked on, by their position.
    runs: HashMap<usize, Vec<Run>>,
}

/// The numbers of these items: their own if all have one and no two the same.
fn numbers<'a>(ids: impl Iterator<Item = &'a Id> + Clone) -> HashMap<&'a Id, u32> {
    let own = |id: &'a Id| {
        let number: u32 = id.as_str().parse().ok()?;
        // Written another way, the identity would not come back. Project counts in 31 bits.
        let same = number.to_string() == id.as_str();
        (same && (1..=i32::MAX as u32).contains(&number)).then_some((id, number))
    };
    let all: Option<HashMap<&Id, u32>> = ids.clone().map(own).collect();
    all.unwrap_or_else(|| ids.zip(1..).collect())
}

impl Writer<'_> {
    /// The calendar with hours on every working day.
    fn stated(&mut self, calendar: &WorkCalendar) -> WorkCalendar {
        let mut out = calendar.clone();
        let mut assumed = false;
        for day in Weekday::ALL {
            // A whole day is what a calendar has that states no hours.
            let whole = calendar.intervals_of(day) == [WorkInterval::new(0, 1440)];
            if whole && !calendar.has_hours() {
                assumed = true;
                out = out.hours_on(day, &HOURS).unwrap_or_default();
            }
        }
        if assumed {
            self.losses.add(LossKind::AssumedHours, None);
        }
        out
    }

    fn open(&mut self, name: &str) {
        let _ = write!(self.out, "<{name}>");
    }

    fn close(&mut self, name: &str) {
        let _ = writeln!(self.out, "</{name}>");
    }

    fn words(&mut self, name: &str, value: &str) {
        let _ = write!(self.out, "<{name}>");
        xml::text(&mut self.out, value);
        let _ = write!(self.out, "</{name}>");
    }

    fn value(&mut self, name: &str, value: impl std::fmt::Display) {
        let _ = write!(self.out, "<{name}>{value}</{name}>");
    }

    fn time(&mut self, name: &str, wall: i64) {
        self.value(name, write_time(wall));
    }

    fn project(&mut self, plan: &Plan, with: &WriteProject<'_>) {
        let schedule = plan.schedule(self.zone);
        let spans = schedule.iter().filter_map(|s| s.span);
        let first = spans.clone().map(|s| s.start_ms).min();
        let last = spans.map(|s| s.end_ms).max();
        self.out
            .push_str("<Project xmlns=\"http://schemas.microsoft.com/project\">\n");
        self.value("SaveVersion", 14);
        self.words("Name", with.name);
        self.words("Title", with.name);
        self.value("ScheduleFromStart", 1);
        if let (Some(first), Some(last)) = (first, last) {
            self.time("StartDate", first);
            self.time("FinishDate", last);
        }
        let hours = Weekday::ALL.map(|day| self.calendar.intervals_of(day).to_vec());
        let minutes = |own: &Vec<WorkInterval>| own.iter().map(|i| i.minutes()).sum::<u32>();
        let week: u32 = hours.iter().map(minutes).sum();
        let working = hours.iter().filter(|own| !own.is_empty()).count() as u32;
        let day = week.checked_div(working).filter(|m| *m > 0).unwrap_or(480);
        let start = hours
            .iter()
            .flatten()
            .next()
            .map_or(480, |i| i64::from(i.start));
        self.value("CalendarUID", 1);
        self.value("DefaultStartTime", clock(start, 0));
        self.value("MinutesPerDay", day);
        self.value("MinutesPerWeek", week.max(day));
        self.value("NewTasksAreManual", 1);
        self.out.push('\n');
        self.calendars(plan);
        self.runs = self.all_runs(plan, &schedule);
        self.tasks(plan, &schedule, with.baseline);
        self.resources(plan, &schedule, day);
        self.close("Project");
    }

    fn calendars(&mut self, plan: &Plan) {
        self.open("Calendars");
        let main = self.calendar.clone();
        self.one_calendar(1, "Standard", &main);
        // Those of the resources follow in their order.
        for (at, resource) in plan.resources().iter().enumerate() {
            if let Some(own) = resource.work_calendar().filter(|own| *own != self.original) {
                let own = self.stated(own);
                self.one_calendar(at + 2, resource.name(), &own);
                self.own.insert(at, own);
            }
        }
        self.close("Calendars");
    }

    fn one_calendar(&mut self, uid: usize, name: &str, calendar: &WorkCalendar) {
        self.open("Calendar");
        self.value("UID", uid);
        self.words("Name", name);
        self.value("IsBaseCalendar", 1);
        self.value("BaseCalendarUID", -1);
        self.open("WeekDays");
        for day in Weekday::ALL {
            let hours = calendar.intervals_of(day);
            self.open("WeekDay");
            self.value("DayType", (day as usize + 1) % 7 + 1);
            self.hours(hours);
            self.close("WeekDay");
        }
        self.close("WeekDays");
        let hours = calendar.exceptions();
        let mut all: Vec<(Date, Vec<WorkInterval>)> =
            hours.map(|(date, own)| (date, own.to_vec())).collect();
        let known: HashSet<Date> = all.iter().map(|e| e.0).collect();
        let holidays = calendar.holidays().filter(|date| !known.contains(date));
        all.extend(holidays.map(|date| (date, Vec::new())));
        all.sort_unstable_by_key(|e| e.0);
        if !all.is_empty() {
            self.open("Exceptions");
            for (date, hours) in all {
                self.exception(date, &hours);
            }
            self.close("Exceptions");
        }
        self.close("Calendar");
    }

    fn exception(&mut self, date: Date, hours: &[WorkInterval]) {
        // Project has five times of work a day at most.
        if hours.len() > 5 || !DAYS.contains(&date.day_number()) {
            self.losses.add(LossKind::WrittenException, None);
            return;
        }
        self.open("Exception");
        self.value("EnteredByOccurrences", 0);
        self.open("TimePeriod");
        self.time("FromDate", date.day_number() * DAY_MS);
        self.time("ToDate", (date.day_number() + 1) * DAY_MS - MINUTE_MS);
        self.close("TimePeriod");
        self.value("Occurrences", 1);
        self.words("Name", &date.to_string());
        self.value("Type", 1);
        self.hours(hours);
        self.close("Exception");
    }

    fn hours(&mut self, hours: &[WorkInterval]) {
        self.value("DayWorking", u8::from(!hours.is_empty()));
        if hours.is_empty() {
            return;
        }
        self.open("WorkingTimes");
        for hours in hours {
            self.open("WorkingTime");
            self.value("FromTime", clock(hours.start.into(), 0));
            self.value("ToTime", clock(hours.end.into(), 0));
            self.close("WorkingTime");
        }
        self.close("WorkingTimes");
    }

    fn tasks(&mut self, plan: &Plan, schedule: &[Scheduled], baseline: Option<&Baseline>) {
        let uids = numbers(plan.tasks().iter().map(|t| t.id()));
        let planned = baseline.map(|b| b.schedule(plan, self.zone));
        let mut numbers: Vec<usize> = Vec::new();
        self.open("Tasks");
        for (row, &at) in plan.order().iter().enumerate() {
            let task = &plan.tasks()[at];
            let mut depth = plan.depth_of(at);
            if depth >= MOST_LEVELS {
                depth = MOST_LEVELS - 1;
                self.losses.add(LossKind::Depth, Some(task.id()));
            }
            // The place among the tasks of each level, such as 2.1.3.
            numbers.truncate(depth + 1);
            match numbers.get_mut(depth) {
                Some(last) => *last += 1,
                None => numbers.push(1),
            }
            let outline: Vec<String> = numbers.iter().map(usize::to_string).collect();
            let outline = outline.join(".");
            let own = &schedule[at];
            self.open("Task");
            self.value("UID", uids.get(task.id()).copied().unwrap_or_default());
            self.value("ID", row + 1);
            self.words("Name", task.title());
            self.value("Active", 1);
            self.value("Manual", 1);
            self.value("Type", 1);
            self.value("IsNull", 0);
            self.value("WBS", &outline);
            self.value("OutlineNumber", &outline);
            self.value("OutlineLevel", depth + 1);
            self.dates(own, task.id(), self.runs.get(&at).cloned());
            self.value("Milestone", u8::from(own.kind == Kind::Milestone));
            self.value("Summary", u8::from(own.kind == Kind::Summary));
            let percent = (own.progress * 100.0).round().clamp(0.0, 100.0);
            self.value("PercentComplete", percent);
            self.rules(task, own.kind);
            for &link in plan.incoming(at) {
                let from = &plan.tasks()[plan.links()[link][0]];
                let uid = uids.get(from.id()).copied().unwrap_or_default();
                self.link(&plan.dependencies()[link], uid);
            }
            let planned = planned.as_ref().and_then(|p| p.get(at)?.as_ref());
            if let Some([start, end]) = planned.and_then(|p| self.ends(p)) {
                self.open("Baseline");
                self.value("Number", 0);
                self.time("Start", start);
                self.time("Finish", end);
                self.close("Baseline");
            }
            self.close("Task");
        }
        self.close("Tasks");
    }

    /// The start and the end as Project says them.
    fn ends(&self, task: &Scheduled) -> Option<[i64; 2]> {
        let span = task.span?;
        if task.timed || task.kind == Kind::Milestone {
            return Some([span.start_ms, span.end_ms]);
        }
        let day = |ms: i64| ms.div_euclid(DAY_MS);
        let (first, last) = (day(span.start_ms), task.last_day()?);
        let start = first * DAY_MS + ends_of(&self.calendar, first)[0];
        Some([start, last * DAY_MS + ends_of(&self.calendar, last)[1]])
    }

    /// The deadline and the rule of a task.
    fn rules(&mut self, task: &Task, kind: Kind) {
        let start = |day: i64| day * DAY_MS + ends_of(&self.calendar, day)[0];
        let end = |day: i64| day * DAY_MS + ends_of(&self.calendar, day)[1];
        let rule = task.constrained().map(|rule| {
            let number = match rule.kind {
                ConstraintKind::StartOn => 2,
                ConstraintKind::FinishOn => 3,
                ConstraintKind::StartNoEarlier => 4,
                ConstraintKind::StartNoLater => 5,
                ConstraintKind::FinishNoEarlier => 6,
                ConstraintKind::FinishNoLater => 7,
            };
            let day = rule.date.day_number();
            // A milestone stands at the start of its day.
            let first = rule.kind.is_start() || kind == Kind::Milestone;
            (number, if first { start(day) } else { end(day) })
        });
        let due = task.due().map(|day| end(day.day_number()));
        if let Some((number, date)) = rule {
            self.value("ConstraintType", number);
            self.time("ConstraintDate", date);
        }
        if let Some(due) = due {
            self.time("Deadline", due);
        }
        let days = [task.constrained().map(|rule| rule.date), task.due()];
        let known = |date: Date| DAYS.contains(&date.day_number());
        if days.into_iter().flatten().any(|date| !known(date)) {
            self.losses.add(LossKind::Years, Some(task.id()));
        }
    }

    /// When the tasks with pauses are worked on.
    fn all_runs(&mut self, plan: &Plan, schedule: &[Scheduled]) -> HashMap<usize, Vec<Run>> {
        let mut resources: HashMap<usize, Vec<usize>> = HashMap::new();
        for &[task, resource] in plan.assigned() {
            if !plan.tasks()[task].paused().is_empty() {
                resources.entry(task).or_default().push(resource);
            }
        }
        let mut out = HashMap::new();
        for (at, task) in plan.tasks().iter().enumerate() {
            let own = schedule[at].kind != Kind::Summary && !task.paused().is_empty();
            let Some([start, end]) = self.ends(&schedule[at]).filter(|_| own) else {
                continue;
            };
            let resources = resources.get(&at).map_or(&[][..], Vec::as_slice);
            let mut runs = Vec::new();
            let mut from = start;
            for pause in task.paused() {
                let [begin, next] = self.pause(*pause);
                if !self.is_told([begin, next], resources) {
                    self.losses.add(LossKind::Pause, Some(task.id()));
                }
                runs.push([from, begin]);
                from = next;
            }
            runs.push([from, end]);
            out.insert(at, runs);
        }
        out
    }

    /// From the end of the work before a pause to the start of the work behind it.
    fn pause(&self, pause: Timing) -> Run {
        match pause {
            Timing::Days { start, end } => {
                let (last, next) = (start.day_number() - 1, end.day_number());
                let end = last * DAY_MS + ends_of(&self.calendar, last)[1];
                [end, next * DAY_MS + ends_of(&self.calendar, next)[0]]
            }
            Timing::Times { start, end } => [start, end].map(|at| self.zone.wall_millis(at)),
        }
    }

    /// Whether the pause leaves out work of the project and of each of these resources. Otherwise
    /// it looks like a night or a holiday.
    fn is_told(&self, pause: Run, resources: &[usize]) -> bool {
        let own = resources.iter().filter_map(|at| self.own.get(at));
        let mut all = own.chain([&self.calendar]);
        let mut room = usize::MAX;
        all.all(|calendar| has_work(calendar, pause, &mut room) == Some(true))
    }

    /// The work of an assignment of a task with pauses, over time.
    fn work_over_time(&mut self, uid: u32, runs: &[Run], units: f64) {
        for (at, &[start, end]) in runs.iter().enumerate() {
            if at > 0 {
                self.work_between(uid, [runs[at - 1][1], start], 0);
            }
            let minutes = self.work_of([start, end], units);
            self.work_between(uid, [start, end], minutes);
        }
    }

    fn work_of(&self, [start, end]: Run, units: f64) -> i64 {
        ((self.minutes(start, end) as f64 * units).round() as i64).max(1)
    }

    fn work_between(&mut self, uid: u32, [start, end]: Run, minutes: i64) {
        self.open("TimephasedData");
        // The work that remains, told for hours or for days.
        self.value("Type", 1);
        self.value("UID", uid);
        self.time("Start", start);
        self.time("Finish", end);
        let same_day = start.div_euclid(DAY_MS) == end.div_euclid(DAY_MS);
        self.value("Unit", if same_day { 1 } else { 2 });
        self.value("Value", format!("PT{}H{}M0S", minutes / 60, minutes % 60));
        self.close("TimephasedData");
    }

    fn dates(&mut self, task: &Scheduled, id: &Id, runs: Option<Vec<Run>>) {
        let Some([start, end]) = self.ends(task) else {
            return;
        };
        let runs = runs.unwrap_or_else(|| vec![[start, end]]);
        if runs.iter().flatten().any(|ms| ms % 1000 != 0) {
            self.losses.add(LossKind::Milliseconds, Some(id));
        }
        let days = [start, end].map(|ms| ms.div_euclid(DAY_MS));
        if !days.iter().all(|day| DAYS.contains(day)) {
            self.losses.add(LossKind::Years, Some(id));
        }
        // Pauses are no part of the duration.
        let minutes: i64 = runs.iter().map(|run| self.minutes(run[0], run[1])).sum();
        // Whole minutes; a task of days has whole hours most of the time.
        let duration = format!("PT{}H{}M0S", minutes / 60, minutes % 60);
        self.time("Start", start);
        self.time("Finish", end);
        self.value("Duration", &duration);
        self.time("ManualStart", start);
        self.time("ManualFinish", end);
        self.value("ManualDuration", &duration);
        self.value("DurationFormat", 7);
    }

    /// The minutes of work between two times, or all minutes where there is no work.
    fn minutes(&self, start: i64, end: i64) -> i64 {
        let instant = |wall| self.zone.instant_of_wall(wall);
        let work = instant(start).zip(instant(end)).map_or(0, |(from, to)| {
            self.calendar.working_minutes(self.zone, from, to)
        });
        if work > 0 {
            work
        } else {
            (end - start) / MINUTE_MS
        }
    }

    fn link(&mut self, link: &crate::model::plan::Dependency, from: u32) {
        self.open("PredecessorLink");
        self.value("PredecessorUID", from);
        let kind = match link.dependency_kind() {
            DependencyKind::FinishToFinish => 0,
            DependencyKind::FinishToStart => 1,
            DependencyKind::StartToFinish => 2,
            DependencyKind::StartToStart => 3,
        };
        self.value("Type", kind);
        self.value("CrossProject", 0);
        self.value("LinkLag", link.lag() * 10);
        // Elapsed days, hours or minutes: the lag of a plan counts all time.
        let format = match link.lag() {
            lag if lag % 1440 == 0 => 8,
            lag if lag % 60 == 0 => 6,
            _ => 4,
        };
        self.value("LagFormat", format);
        self.close("PredecessorLink");
    }

    fn resources(&mut self, plan: &Plan, schedule: &[Scheduled], minutes_per_day: u32) {
        let uids = numbers(plan.resources().iter().map(|r| r.id()));
        self.open("Resources");
        for (at, resource) in plan.resources().iter().enumerate() {
            self.open("Resource");
            self.value("UID", uids.get(resource.id()).copied().unwrap_or_default());
            self.value("ID", at + 1);
            self.words("Name", resource.name());
            self.value("Type", 1);
            self.value("IsNull", 0);
            let units = f64::from(resource.capacity()) / f64::from(minutes_per_day);
            self.value("MaxUnits", units);
            let own = resource
                .work_calendar()
                .is_some_and(|own| own != self.original);
            self.value("CalendarUID", if own { at + 2 } else { 1 });
            self.close("Resource");
        }
        self.close("Resources");
        self.assignments(plan, schedule, &uids, minutes_per_day);
    }

    fn assignments(
        &mut self,
        plan: &Plan,
        schedule: &[Scheduled],
        resources: &HashMap<&Id, u32>,
        minutes_per_day: u32,
    ) {
        let tasks = numbers(plan.tasks().iter().map(|t| t.id()));
        let own = numbers(plan.assignments().iter().map(|a| a.id()));
        self.open("Assignments");
        for (one, &[task, resource]) in plan.assignments().iter().zip(plan.assigned()) {
            let capacity = f64::from(plan.resources()[resource].capacity());
            let whole = capacity / f64::from(minutes_per_day);
            let number = own.get(one.id()).copied().unwrap_or_default();
            self.open("Assignment");
            self.value("UID", number);
            self.value(
                "TaskUID",
                tasks.get(one.task()).copied().unwrap_or_default(),
            );
            let uid = resources.get(one.resource()).copied().unwrap_or_default();
            self.value("ResourceUID", uid);
            let units = match one.units() {
                Units::Share { permille } => f64::from(permille) / 1000.0 * whole,
                Units::Work { minutes } => {
                    // The share of the capacity that does this work in the time of the task.
                    let minutes = f64::from(minutes);
                    let days = self
                        .working_days(&schedule[task], self.runs.get(&task))
                        .max(1) as f64;
                    minutes / days / f64::from(minutes_per_day)
                }
            };
            let runs = self.runs.get(&task).cloned();
            if let Some([first, .., last]) = runs.as_deref() {
                self.time("Finish", last[1]);
                self.time("Start", first[0]);
            }
            self.value("Units", units);
            if let Units::Work { minutes } = one.units() {
                self.losses.add(LossKind::WorkAmount, Some(one.task()));
                self.value("Work", format!("PT{}H{}M0S", minutes / 60, minutes % 60));
            }
            self.work_over_time(number, &runs.unwrap_or_default(), units);
            self.close("Assignment");
        }
        let used: HashSet<u32> = own.into_values().collect();
        self.nobodys(plan, &tasks, &used);
        self.close("Assignments");
    }

    /// The assignments without a resource, for tasks with pauses that nobody has.
    fn nobodys(&mut self, plan: &Plan, tasks: &HashMap<&Id, u32>, used: &HashSet<u32>) {
        let mut runs = std::mem::take(&mut self.runs);
        for [task, _] in plan.assigned() {
            runs.remove(task);
        }
        let mut free = (1..).filter(|uid| !used.contains(uid));
        for (at, task) in plan.tasks().iter().enumerate() {
            let (Some(runs), Some(uid)) = (runs.get(&at), free.next()) else {
                continue;
            };
            let [Some(first), Some(last)] = [runs.first(), runs.last()] else {
                continue;
            };
            self.open("Assignment");
            self.value("UID", uid);
            self.value("TaskUID", tasks.get(task.id()).copied().unwrap_or_default());
            self.value("ResourceUID", NOBODY);
            self.time("Finish", last[1]);
            self.time("Start", first[0]);
            self.value("Units", 1);
            self.work_over_time(uid, runs, 1.0);
            self.close("Assignment");
        }
    }

    /// The working days of a task without those that its pauses take whole.
    fn working_days(&self, task: &Scheduled, runs: Option<&Vec<Run>>) -> i64 {
        let span = task.span.zip(task.last_day());
        let days = span.and_then(|(span, last)| {
            let from = Date::from_day_number(span.start_ms.div_euclid(DAY_MS))?;
            Some(
                self.calendar
                    .working_days(from, Date::from_day_number(last + 1)?),
            )
        });
        let paused = runs
            .into_iter()
            .flat_map(|runs| runs.windows(2))
            .map(|two| {
                let from = Date::from_day_number((two[0][1] + DAY_MS - 1).div_euclid(DAY_MS));
                let to = Date::from_day_number(two[1][0].div_euclid(DAY_MS));
                let whole = from.zip(to).filter(|(from, to)| from < to);
                whole.map_or(0, |(from, to)| self.calendar.working_days(from, to))
            });
        days.unwrap_or(1) - paused.sum::<i64>()
    }
}
