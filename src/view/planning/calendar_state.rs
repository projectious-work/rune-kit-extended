//! The state of a calendar view.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use rune::Tx;

use super::common::Link;
use super::desk::{self, Desk, Grab, Moves};
use super::edit::PlanProposal;
use super::words;
use crate::model::base::{Applied, Id};
#[cfg(test)]
use crate::model::plan::CHECKS;
use crate::model::plan::{
    Kind, Part, Plan, Scheduled, Spans, WeekLayout, days_of, lay_week, week_start,
};
use crate::model::time::{DAY_MS, Date, Unit, WorkCalendar, Zone, ticks};

/// Whether a month or a week is shown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum CalendarMode {
    /// The weeks of a month.
    #[default]
    Month,
    /// One week.
    Week,
}

/// One thing the user did. The state holds the change already.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum CalendarEvent {
    /// Another day is under the cursor, which also decides the shown month or week.
    DayChanged(Date),
    /// A month or a week is shown now.
    ModeChanged(CalendarMode),
    /// The tasks of a day are listed.
    Opened(Date),
    /// The list is closed.
    Closed,
    /// Another task is current.
    CurrentChanged(Id),
    /// The user asked for the current task.
    Activated(Id),
    /// The user asks for a change. The host answers with [`CalendarState::accept`] or
    /// [`CalendarState::reject`].
    Proposed(PlanProposal),
}

/// What a [`CalendarView`](super::CalendarView) shows and where the user is in it.
#[derive(Clone, Debug)]
pub struct CalendarState {
    pub(super) key: String,
    plan: Plan,
    zone: Zone,
    calendar: WorkCalendar,
    schedule: Vec<Scheduled>,
    /// The days of the tasks that are no summaries.
    spans: Spans,
    /// The days of each task by position, none for a summary.
    days: Vec<Option<[i64; 2]>>,
    pub(super) mode: CalendarMode,
    /// The day under the cursor.
    pub(super) day: i64,
    pub(super) current: Option<Id>,
    /// The room of the weeks, zero until it is laid out.
    pub(super) size: [f32; 2],
    /// The size of a day, of the last press of a bar.
    pub(super) cell: [f32; 2],
    pub(super) open: bool,
    pub(super) page: usize,
    /// The laid out weeks by first day and number of lines, until the plan changes.
    weeks: RefCell<BTreeMap<(i64, usize), Rc<WeekLayout>>>,
    /// The tasks of the asked ranges of days, until the plan changes.
    ranges: RefCell<Ranges>,
    /// The task that is being moved, and what waits for the host.
    pub(super) desk: Desk,
    /// The day under the cursor before a task was moved.
    day_before: Option<i64>,
}

/// Task positions by first day and day after the last.
type Ranges = BTreeMap<(i64, i64), Rc<[usize]>>;

/// The most weeks that are kept: more than any year of scrolling back and forth needs at once.
const WEEKS: usize = 64;

/// The days of each task, none for a summary.
fn days_in(schedule: &[Scheduled]) -> Vec<Option<[i64; 2]>> {
    let tasks = schedule.iter();
    tasks
        .map(|task| days_of(task).filter(|_| task.kind != Kind::Summary))
        .collect()
}

fn spans_of(days: &[Option<[i64; 2]>]) -> Spans {
    let items = days.iter().enumerate();
    Spans::new(
        items
            .filter_map(|(at, days)| days.map(|[first, end]| (first, end, at)))
            .collect(),
    )
}

impl CalendarState {
    /// The time zone that the view shows times in.
    #[cfg(feature = "file-export")]
    pub(super) fn own_zone(&self) -> &Zone {
        &self.zone
    }

    /// The state of the view under the element key `key`, which shows `plan` in the time zone
    /// `zone`. It starts at the first day of the first task.
    pub fn new(key: impl Into<String>, plan: Plan, zone: Zone) -> CalendarState {
        let schedule = plan.schedule(&zone);
        let days = days_in(&schedule);
        let spans = spans_of(&days);
        let day = spans.extent().map_or(0, |e| e[0]);
        CalendarState {
            key: key.into(),
            plan,
            zone,
            schedule,
            calendar: WorkCalendar::default(),
            days,
            spans,
            mode: CalendarMode::Month,
            day,
            current: None,
            size: [0.0, 0.0],
            cell: [0.0, 0.0],
            open: false,
            page: 0,
            weeks: RefCell::default(),
            ranges: RefCell::default(),
            desk: Desk::default(),
            day_before: None,
        }
    }

    /// Shows another plan; the cursor stays.
    pub fn set_plan(&mut self, plan: Plan) {
        self.schedule = plan.schedule(&self.zone);
        self.days = days_in(&self.schedule);
        self.spans = spans_of(&self.days);
        self.weeks.get_mut().clear();
        self.ranges.get_mut().clear();
        self.current = self.current.take().filter(|id| plan.task(id).is_some());
        if self.desk.reconcile(&self.plan, &plan) {
            self.day_before = None;
        }
        self.plan = plan;
        self.page = 0;
    }

    /// The proposals that the host has not answered, the oldest first.
    pub fn proposals(&self) -> &[PlanProposal] {
        self.desk.proposals()
    }

    /// Ends the pending state of a proposal that the host took over. The host sets the new plan
    /// with [`CalendarState::set_plan`].
    pub fn accept(&mut self, number: u64) -> Applied {
        self.desk.accept(number)
    }

    /// Ends the pending state of a proposal that the host refused, and shows `reason` with it.
    pub fn reject(&mut self, number: u64, reason: impl Into<String>) -> Applied {
        self.desk.reject(number, &self.plan, reason.into())
    }

    /// Which days are marked as not worked.
    pub fn set_calendar(&mut self, calendar: WorkCalendar) {
        self.calendar = calendar;
    }

    /// The plan.
    pub fn plan(&self) -> &Plan {
        &self.plan
    }

    /// The current task.
    pub fn current(&self) -> Option<&Id> {
        self.current.as_ref()
    }

    /// Whether a month or a week is shown.
    pub fn mode(&self) -> CalendarMode {
        self.mode
    }

    /// The day under the cursor.
    pub fn day(&self) -> Option<Date> {
        Date::from_day_number(self.day)
    }

    /// Puts the cursor on this day, which shows its month or week.
    pub fn show(&mut self, date: Date) {
        self.day = date.day_number();
        self.page = 0;
    }

    /// Makes a task current and shows its first day. Returns `false` for an unknown task.
    pub fn go_to(&mut self, task: &Id) -> bool {
        let Some(at) = self.plan.position(task) else {
            return false;
        };
        self.current = Some(task.clone());
        if let Some([first, _]) = days_of(&self.schedule[at]) {
            self.day = first;
            self.page = 0;
        }
        true
    }

    pub(super) fn calendar(&self) -> &WorkCalendar {
        &self.calendar
    }

    /// The positions of the tasks on the days from `from` to `to`, read once, because a day
    /// can hold every task of the plan (`PLV-054`).
    pub(super) fn tasks_in(&self, from: i64, to: i64) -> Rc<[usize]> {
        let mut ranges = self.ranges.borrow_mut();
        if ranges.len() >= WEEKS && !ranges.contains_key(&(from, to)) {
            ranges.clear();
        }
        let tasks = ranges.entry((from, to)).or_insert_with(|| {
            #[cfg(test)]
            CHECKS.set(CHECKS.get() + 1);
            let found = self.spans.overlapping(from, to);
            found.into_iter().map(|r| r.2).collect()
        });
        Rc::clone(tasks)
    }

    /// Whether the task is on this day; summaries are on none.
    pub(super) fn covers(&self, task: &Id, day: i64) -> bool {
        let at = self.plan.position(task);
        let days = at.and_then(|at| self.days.get(at).copied().flatten());
        days.is_some_and(|[first, end]| first <= day && day < end)
    }

    /// The bars and days of the week from `start` on `lanes` lines, laid out once.
    pub(super) fn week(&self, start: i64, lanes: usize) -> Rc<WeekLayout> {
        let mut weeks = self.weeks.borrow_mut();
        if weeks.len() >= WEEKS && !weeks.contains_key(&(start, lanes)) {
            weeks.clear();
        }
        let laid = weeks.entry((start, lanes)).or_insert_with(|| {
            let ranges = self.spans.overlapping(start, start + 7);
            Rc::new(lay_week(&ranges, start, lanes))
        });
        Rc::clone(laid)
    }

    /// The first days of the shown weeks, which start on the weekday `first`.
    pub(super) fn weeks(&self, first: u8) -> Vec<i64> {
        let start = |day| week_start(day, first);
        if self.mode == CalendarMode::Week {
            return vec![start(self.day)];
        }
        let Some([from, to]) = self.month() else {
            return Vec::new();
        };
        let (from, last) = (start(from), start(to - 1));
        (0..=(last - from) / 7).map(|w| from + 7 * w).collect()
    }

    /// The first day of the month of the cursor and of the next one.
    pub(super) fn month(&self) -> Option<[i64; 2]> {
        let day = self.day()?;
        let from = Date::new(day.year(), day.month(), 1)?;
        let after = Date::from_day_number(from.day_number() + 32)?;
        let months = ticks(Unit::Month, from, after);
        Some([from.day_number(), months.get(1)?.day_number()])
    }

    /// The same day `by` months later, or the last one of a shorter month.
    pub(super) fn months_later(&self, by: i8) -> i64 {
        let Some(day) = self.day() else {
            return self.day;
        };
        let month = i32::from(day.year()) * 12 + i32::from(day.month() - 1) + i32::from(by);
        let (year, month) = (month.div_euclid(12), month.rem_euclid(12) + 1);
        let (Ok(year), Ok(month)) = (i16::try_from(year), i8::try_from(month)) else {
            return self.day;
        };
        (1..=day.day())
            .rev()
            .find_map(|d| Date::new(year, month, d))
            .map_or(self.day, Date::day_number)
    }
}

impl Moves for CalendarState {
    type Event = CalendarEvent;
    type Asks = PlanProposal;

    fn desk(&self) -> &Desk {
        &self.desk
    }

    fn desk_mut(&mut self) -> &mut Desk {
        &mut self.desk
    }

    fn key(&self) -> &str {
        &self.key
    }

    fn plan(&self) -> &Plan {
        &self.plan
    }

    fn zone(&self) -> &Zone {
        &self.zone
    }

    fn shown(&self) -> &[Scheduled] {
        &self.schedule
    }

    fn current(&self) -> Option<&Id> {
        self.current.as_ref()
    }

    fn hold(&mut self, task: &Id) {
        self.current = Some(task.clone());
    }

    fn steps(&self) -> [i64; 2] {
        [1, 28]
    }

    fn row_days(&self) -> Option<i64> {
        Some(7)
    }

    fn own_lanes(&self) -> bool {
        false
    }

    /// The cursor goes with the part that moves, so that its month or week is shown.
    fn follow(&mut self) {
        let Some((shift, after)) = desk::after(self) else {
            return;
        };
        let part = shift.part;
        let span = words::span(after, &self.zone);
        let day = if part == Part::End {
            // The last day, not the one after it.
            (span.end_ms - 1).max(span.start_ms)
        } else {
            span.start_ms
        };
        self.day_before.get_or_insert(self.day);
        self.day = day.div_euclid(DAY_MS);
        self.page = 0;
    }

    fn settled(&mut self, applied: bool) -> Option<CalendarEvent> {
        let before = self.day_before.take()?;
        if !applied {
            self.day = before;
        }
        let day = self.day().filter(|_| self.day != before)?;
        Some(CalendarEvent::DayChanged(day))
    }

    fn travel(&mut self, grab: &Grab, to: [f32; 2]) -> (i64, Option<usize>) {
        // The rows of weeks and the columns of days do not move during a drag.
        let [width, height] = self.cell;
        if width <= 0.0 || height <= 0.0 {
            return (0, None);
        }
        let most = [7.0 * width - 1.0, (self.size[1] - 1.0).max(0.0)];
        let place = |point: [f32; 2]| {
            let [x, y] = [0, 1].map(|i| (grab.corner[i] + point[i]).clamp(0.0, most[i]));
            (x / width).floor() as i64 + 7 * (y / height).floor() as i64
        };
        (place(to) - place(grab.from), None)
    }

    fn chosen(task: Id) -> CalendarEvent {
        CalendarEvent::CurrentChanged(task)
    }

    fn propose<S>(
        link: &Link<S, Self, CalendarEvent>,
        s: &mut S,
        proposal: PlanProposal,
        tx: &mut Tx,
    ) {
        link.send(s, CalendarEvent::Proposed(proposal), tx);
    }
}
