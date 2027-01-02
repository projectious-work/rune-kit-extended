//! The state of a resource view.

use rune::Tx;

use super::common::Link;
use super::desk::{self, Act, Desk, Grab, Moves};
use super::resource::{COLUMN, NAMES};
use super::staff::{self, WorkProposal};
use super::words;
use crate::model::base::{Applied, Id};
use crate::model::plan::{Loads, Part, Plan, Scheduled, days_of, week_start};
use crate::model::time::{DAY_MS, Date, WorkCalendar, Zone};
use crate::view::patterns::columns::{Lead, Resize};

/// What one column of a resource view holds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum BucketSize {
    /// One day.
    #[default]
    Day,
    /// One week.
    Week,
}

/// One thing the user did. The state holds the change already.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ResourceEvent {
    /// Another cell is under the cursor.
    CursorMoved {
        /// The resource.
        resource: Id,
        /// The day, or a day of the week of the cell.
        date: Date,
    },
    /// Other time or other rows are shown.
    Scrolled(Date),
    /// The columns are days or weeks now.
    BucketChanged(BucketSize),
    /// The tasks of a cell are listed.
    Opened {
        /// The resource.
        resource: Id,
        /// The day of the cursor.
        date: Date,
    },
    /// The list is closed.
    Closed,
    /// Another task is current.
    CurrentChanged(Id),
    /// The user asked for the current task.
    Activated(Id),
}

/// What a [`ResourceView`](super::ResourceView) shows and where the user is in it.
#[derive(Clone, Debug)]
pub struct ResourceState {
    pub(super) key: String,
    plan: Plan,
    zone: Zone,
    calendar: WorkCalendar,
    loads: Loads,
    pub(super) bucket: BucketSize,
    /// The cursor: a resource by position and a day.
    pub(super) row: usize,
    pub(super) day: i64,
    /// The first shown day and resource; fractions come from the wheel.
    pub(super) left: f64,
    pub(super) top: f64,
    /// The room of the cells, zero until it is laid out.
    pub(super) size: [f32; 2],
    /// The width of the names.
    pub(super) names: Lead,
    /// The height of a resource, of the `Kit` of the last build.
    pub(super) row_height: f32,
    pub(super) current: Option<Id>,
    /// Whether the tasks of the cursor's cell are listed, and which page of them.
    pub(super) open: bool,
    pub(super) page: usize,
    schedule: Vec<Scheduled>,
    pub(super) desk: Desk<WorkProposal>,
    /// The plan and its work with what a preview changes.
    preview: Option<Box<(Plan, Loads)>>,
    /// The cursor and the first shown day and resource before a preview.
    before: Option<([i64; 2], [f64; 2])>,
    /// The first day of the week, of the last build.
    pub(super) first: u8,
}

impl ResourceState {
    /// The time zone that the view shows times in.
    #[cfg(feature = "file-export")]
    pub(super) fn own_zone(&self) -> &Zone {
        &self.zone
    }

    /// The state of the view under the element key `key`, which shows the resources of `plan` in
    /// the time zone `zone`. It starts at the first day with work.
    pub fn new(key: impl Into<String>, plan: Plan, zone: Zone) -> ResourceState {
        let calendar = WorkCalendar::default();
        let loads = Loads::new(&plan, &zone, &calendar);
        let day = loads.first_day().unwrap_or(0);
        let schedule = plan.schedule(&zone);
        ResourceState {
            key: key.into(),
            plan,
            zone,
            calendar,
            loads,
            bucket: BucketSize::Day,
            row: 0,
            day,
            left: day as f64,
            top: 0.0,
            size: [0.0, 0.0],
            names: Lead::default(),
            row_height: 0.0,
            current: None,
            open: false,
            page: 0,
            schedule,
            desk: Desk::default(),
            preview: None,
            before: None,
            first: 0,
        }
    }

    /// The proposals that the host has not answered, the oldest first.
    pub fn proposals(&self) -> &[WorkProposal] {
        self.desk.proposals()
    }

    /// Ends the pending state of a proposal that the host took over. The host sets the new plan with
    /// [`ResourceState::set_plan`].
    pub fn accept(&mut self, number: u64) -> Applied {
        self.desk.accept(number)
    }

    /// Ends the pending state of a proposal that the host refused, and shows `reason`.
    pub fn reject(&mut self, number: u64, reason: impl Into<String>) -> Applied {
        self.desk.reject(number, &self.plan, reason.into())
    }

    /// The plan and the work as they are drawn: with what a preview changes.
    pub(super) fn drawn(&self) -> (&Plan, &Loads) {
        let own = (&self.plan, &self.loads);
        self.preview
            .as_deref()
            .map_or(own, |(plan, loads)| (plan, loads))
    }

    /// Shows another plan; the cursor and the shown time stay.
    pub fn set_plan(&mut self, plan: Plan) {
        let cursor = self.plan.resources().get(self.row).map(|r| r.id().clone());
        let was = std::mem::replace(&mut self.plan, plan);
        let found = self
            .plan
            .resources()
            .iter()
            .position(|r| Some(r.id()) == cursor.as_ref());
        self.row = found.unwrap_or_else(|| self.row.min(self.count().saturating_sub(1)));
        self.current = self
            .current
            .take()
            .filter(|id| self.plan.task(id).is_some());
        self.loads = Loads::new(&self.plan, &self.zone, &self.calendar);
        self.schedule = self.plan.schedule(&self.zone);
        if self.desk.reconcile(&was, &self.plan) {
            self.before = None;
        }
        self.redraw();
        self.top = self.top.min(self.count().saturating_sub(1) as f64);
        self.page = 0;
    }

    /// The working days of the resources without a calendar of their own.
    pub fn set_calendar(&mut self, calendar: WorkCalendar) {
        self.calendar = calendar;
        self.loads = Loads::new(&self.plan, &self.zone, &self.calendar);
        self.redraw();
    }

    /// The plan.
    pub fn plan(&self) -> &Plan {
        &self.plan
    }

    /// The work of the resources.
    pub fn loads(&self) -> &Loads {
        &self.loads
    }

    /// The current task.
    pub fn current(&self) -> Option<&Id> {
        self.current.as_ref()
    }

    /// Whether the columns are days or weeks.
    pub fn bucket(&self) -> BucketSize {
        self.bucket
    }

    /// The resource and the day under the cursor.
    pub fn cursor(&self) -> Option<(&Id, Date)> {
        let resource = self.plan.resources().get(self.row)?;
        Some((resource.id(), Date::from_day_number(self.day)?))
    }

    /// Puts the cursor on this day and shows it from the first column on.
    pub fn show(&mut self, date: Date) {
        self.day = date.day_number();
        self.left = self.day as f64;
        self.page = 0;
    }

    /// Makes a task current and shows where its work starts: the first resource that works on it.
    /// Returns `false` for an unknown task.
    pub fn go_to(&mut self, task: &Id) -> bool {
        let Some(at) = self.plan.position(task) else {
            return false;
        };
        self.current = Some(task.clone());
        let assigned = self.plan.assigned().iter();
        if let Some(&[_, resource]) = assigned.clone().find(|a| a[0] == at) {
            self.row = resource;
            self.reveal_row();
            if let Some([first, _]) = days_of(&self.plan.schedule(&self.zone)[at]) {
                self.day = first;
                self.left = first as f64;
            }
        }
        true
    }

    pub(super) fn count(&self) -> usize {
        self.plan.resources().len()
    }

    /// The days of one column.
    pub(super) fn step(&self) -> i64 {
        match self.bucket {
            BucketSize::Day => 1,
            BucketSize::Week => 7,
        }
    }

    /// The first day of the column that holds `day`.
    pub(super) fn column_start(&self, day: i64, first: u8) -> i64 {
        match self.bucket {
            BucketSize::Day => day,
            BucketSize::Week => week_start(day, first),
        }
    }

    /// The columns and rows that fit, set from the layout.
    pub(super) fn columns_shown(&self) -> usize {
        (self.size[0] / super::resource::COLUMN).floor().max(0.0) as usize
    }

    pub(super) fn rows_shown(&self) -> usize {
        self.rows_in(self.row_height)
    }

    /// How many resources of this height fit.
    pub(super) fn rows_in(&self, height: f32) -> usize {
        if height <= 0.0 {
            return 0;
        }
        // A room of exactly some rows must not lose one to rounding.
        (self.size[1] / height + 0.01).floor().max(0.0) as usize
    }

    /// Keeps the cursor and the shown columns on days that have a date, however far the user
    /// goes.
    pub(super) fn keep_dated(&mut self) {
        let [first, last] = dated();
        let shown = self.columns_shown().max(1) as i64 * self.step();
        self.day = self.day.clamp(first, last);
        self.left = self.left.clamp(first as f64, (last - shown) as f64);
    }

    /// Scrolls so that the cursor is in the shown part.
    pub(super) fn reveal(&mut self, first: u8) {
        let columns = self.columns_shown().max(1) as i64;
        let step = self.step();
        let left = self.column_start(self.left.floor() as i64, first);
        let cursor = self.column_start(self.day, first);
        if cursor < left {
            self.left = cursor as f64;
        } else if cursor >= left + columns * step {
            self.left = (cursor - (columns - 1) * step) as f64;
        }
        self.reveal_row();
    }

    /// The width of the names beside the cells.
    pub(super) fn beside(&self) -> f32 {
        self.names.width(NAMES, COLUMN)
    }

    /// Takes the width of the whole view and the height of the cells.
    pub(super) fn lay(&mut self, [full, height]: [f32; 2], row_height: f32) {
        self.names.lay(full);
        self.resize([(full - self.beside()).max(0.0), height], row_height);
    }

    /// Takes a new width of the names; the cells get the rest.
    pub(super) fn widen(&mut self, what: Resize) {
        let before = self.beside();
        self.names.change(what);
        self.size[0] = (self.size[0] + before - self.beside()).max(0.0);
    }

    /// Takes the room of the cells; a resource gone to before the first layout is shown now.
    pub(super) fn resize(&mut self, size: [f32; 2], row_height: f32) {
        let first = self.size[1] <= 0.0;
        self.size = size;
        self.row_height = row_height;
        if first {
            self.reveal_row();
        }
    }

    /// Scrolls rows so that the one of the cursor is shown, once there is room.
    fn reveal_row(&mut self) {
        let rows = self.rows_shown();
        let top = self.top.floor() as usize;
        if rows == 0 {
            return;
        }
        if self.row < top {
            self.top = self.row as f64;
        } else if self.row >= top + rows {
            self.top = (self.row + 1 - rows) as f64;
        }
    }
}

impl Moves for ResourceState {
    type Event = ResourceEvent;
    type Asks = WorkProposal;

    fn desk(&self) -> &Desk<WorkProposal> {
        &self.desk
    }

    fn desk_mut(&mut self) -> &mut Desk<WorkProposal> {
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
        [1, 7]
    }

    fn row_days(&self) -> Option<i64> {
        None
    }

    fn own_lanes(&self) -> bool {
        true
    }

    fn staff(&self) -> bool {
        true
    }

    fn hand(&self) -> Option<usize> {
        Some(self.row)
    }

    fn strained(&self, resource: usize) -> u32 {
        let (plan, loads) = self.drawn();
        let task = self.desk.shift.as_ref().map(|shift| &shift.task);
        let Some([from, to]) = task.and_then(|task| staff::days(plan, task, &self.zone)) else {
            return 0;
        };
        loads.bucket(plan, resource, from, to).over_days
    }

    fn redraw(&mut self) {
        let change = desk::change(self);
        self.preview = change.and_then(|change| {
            let plan = self.plan.worked(&change).ok()?;
            let rules = (&self.zone, &self.calendar);
            let loads = match self.plan.touched(&change) {
                Some(touched) => self.loads.reworked(&plan, rules, &touched),
                None => Loads::new(&plan, rules.0, rules.1),
            };
            Some(Box::new((plan, loads)))
        });
    }

    fn follow(&mut self) {
        let Some(shift) = self.desk.shift.as_ref() else {
            return;
        };
        let end = shift.part == Part::End;
        let moves = shift.act == Act::Time && shift.lane.is_none();
        let hand = shift
            .work
            .as_ref()
            .and_then(|w| staff::hand_of(&self.plan, w));
        let row = shift.lane.or(hand);
        let span = desk::after(self).map(|(_, after)| words::span(after, &self.zone));
        let place = ([self.row as i64, self.day], [self.left, self.top]);
        self.before.get_or_insert(place);
        if let Some(row) = row {
            self.row = row;
        }
        if let Some(span) = span {
            let ms = if end { span.end_ms - 1 } else { span.start_ms };
            let inside = (span.start_ms..span.end_ms).contains(&(self.day * DAY_MS));
            if moves || !inside {
                self.day = ms.div_euclid(DAY_MS);
            }
        }
        self.keep_dated();
        self.reveal(self.first);
    }

    fn settled(&mut self, applied: bool) -> Option<ResourceEvent> {
        if applied {
            // After a drag the cursor goes where the work went.
            self.follow();
        }
        let ([row, day], [left, top]) = self.before.take()?;
        if !applied {
            (self.row, self.day) = (usize::try_from(row).unwrap_or(0), day);
            (self.left, self.top) = (left, top);
            return None;
        }
        if [self.row as i64, self.day] == [row, day] {
            return None;
        }
        let (resource, date) = self.cursor()?;
        Some(ResourceEvent::CursorMoved {
            resource: resource.clone(),
            date,
        })
    }

    fn travel(&mut self, grab: &Grab, to: [f32; 2]) -> (i64, Option<usize>) {
        let day = f64::from(super::resource::COLUMN) / self.step() as f64;
        let days = (f64::from(to[0] - grab.from[0]) / day).round() as i64;
        let down = (grab.corner[1] + to[1]) / self.row_height.max(1.0);
        let row = (self.top.floor() as usize).checked_add_signed(down.floor() as isize);
        (days, row.filter(|&row| row < self.count()))
    }

    fn chosen(task: Id) -> ResourceEvent {
        ResourceEvent::CurrentChanged(task)
    }

    fn propose<S>(
        link: &Link<S, Self, ResourceEvent>,
        s: &mut S,
        proposal: WorkProposal,
        tx: &mut Tx,
    ) {
        link.ask(s, proposal, tx);
    }
}

/// The first and last day that the views go to: a week within what [`Date`] holds, so that a week
/// around them has its dates too.
fn dated() -> [i64; 2] {
    let day = |year, month, day| Date::new(year, month, day).map(Date::day_number);
    let first = day(-9999, 1, 1).map_or(0, |d| d + 7);
    let last = day(9999, 12, 31).map_or(0, |d| d - 7);
    [first, last]
}
