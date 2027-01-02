//! The state of a capacity view.

use rune::Tx;

use super::common::Link;
use super::desk::{self, Act, Desk, Grab, Moves};
use super::resource::{COLUMN, NAMES};
use super::staff::{self, WorkProposal};
use super::words;
use crate::model::base::{Applied, Id, ModelError};
use crate::model::plan::{
    Capacity, CapacityRules, LineKey, Part, Period, Plan, Scheduled, days_of,
};
use crate::model::time::{DAY_MS, Date, Zone};
use crate::view::patterns::FoldedToolbarState;
use crate::view::patterns::columns::{Lead, Resize, Widths};

/// Whether the analysis is drawn or listed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum CapacityMode {
    /// A histogram for each row.
    #[default]
    Histogram,
    /// The shown periods of one row as a table.
    Table,
}

/// One thing the user did. The state holds the change already.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CapacityEvent {
    /// A period of a row is selected.
    Selected {
        /// The row.
        line: LineKey,
        /// The first day of the period.
        from: Date,
        /// The day after its last one.
        to: Date,
    },
    /// Nothing is selected any more.
    Cleared,
    /// Other time or other rows are shown.
    Scrolled(Date),
    /// The columns are another period now.
    PeriodChanged(Period),
    /// The histogram or the table is shown now.
    ModeChanged(CapacityMode),
    /// Another task is current.
    CurrentChanged(Id),
    /// The user asked for the current task.
    Activated(Id),
}

/// What a [`CapacityView`](super::CapacityView) shows and where the user is in it.
#[derive(Clone, Debug)]
pub struct CapacityState {
    pub(super) key: String,
    /// What has room in the line above the figures.
    pub(super) tools: FoldedToolbarState,
    plan: Plan,
    zone: Zone,
    rules: CapacityRules,
    capacity: Capacity,
    /// The over-allocated days of the resources as day and row, in order.
    over: Vec<(i64, usize)>,
    pub(super) period: Period,
    pub(super) mode: CapacityMode,
    /// The cursor: a row and a day within its period.
    pub(super) row: usize,
    pub(super) day: i64,
    pub(super) selected: bool,
    /// A day in the first shown period, and the first shown row.
    pub(super) left: i64,
    pub(super) top: f64,
    /// What the wheel moved of a column so far.
    pub(super) turned: f64,
    /// The room of the cells, zero until it is laid out.
    pub(super) size: [f32; 2],
    /// The width of the names.
    pub(super) names: Lead,
    /// The widths of the columns of the table.
    pub(super) widths: Widths,
    pub(super) row_height: f32,
    pub(super) current: Option<Id>,
    /// Which page of the causes is shown.
    pub(super) page: usize,
    schedule: Vec<Scheduled>,
    pub(super) desk: Desk<WorkProposal>,
    /// The plan and its analysis with what a preview changes.
    preview: Option<Box<(Plan, Capacity)>>,
    /// The cursor, whether it is selected, and the first shown day and row before a preview.
    before: Option<Shown>,
    /// The first day of the week, of the last build.
    pub(super) first: u8,
}

/// Where the user is.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Shown {
    row: usize,
    day: i64,
    selected: bool,
    left: i64,
    top: f64,
}

/// The over-allocated days of the resource rows.
fn over_days(capacity: &Capacity) -> Vec<(i64, usize)> {
    let mut out = Vec::new();
    for (row, line) in capacity.lines().iter().enumerate() {
        if matches!(line.key, LineKey::Resource(_)) {
            out.extend(capacity.all_over(row).map(|day| (day, row)));
        }
    }
    out.sort_unstable();
    out
}

impl CapacityState {
    /// The time zone that the view shows times in.
    #[cfg(feature = "file-export")]
    pub(super) fn own_zone(&self) -> &Zone {
        &self.zone
    }

    /// The state of the view under the element key `key`, which shows `plan` in the time zone
    /// `zone` under `rules`. It starts at the first day with work.
    ///
    /// # Errors
    ///
    /// As [`Capacity::new`].
    pub fn new(
        key: impl Into<String>,
        plan: Plan,
        zone: Zone,
        rules: CapacityRules,
    ) -> Result<CapacityState, ModelError> {
        let capacity = Capacity::new(&plan, &zone, &rules)?;
        let day = capacity.first_day().unwrap_or(0);
        let key = key.into();
        Ok(CapacityState {
            tools: FoldedToolbarState::new(format!("{key}/toolbar")),
            key,
            over: over_days(&capacity),
            schedule: plan.schedule(&zone),
            plan,
            zone,
            rules,
            capacity,
            period: Period::default(),
            mode: CapacityMode::default(),
            row: 0,
            day,
            selected: false,
            left: day,
            top: 0.0,
            turned: 0.0,
            size: [0.0, 0.0],
            names: Lead::default(),
            widths: Widths::default(),
            row_height: 0.0,
            current: None,
            page: 0,
            desk: Desk::default(),
            preview: None,
            before: None,
            first: 0,
        })
    }

    /// The proposals that the host has not answered, the oldest first.
    pub fn proposals(&self) -> &[WorkProposal] {
        self.desk.proposals()
    }

    /// Ends the pending state of a proposal that the host took over. The host sets the new plan with
    /// [`CapacityState::set_data`].
    pub fn accept(&mut self, number: u64) -> Applied {
        self.desk.accept(number)
    }

    /// Ends the pending state of a proposal that the host refused, and shows `reason`.
    pub fn reject(&mut self, number: u64, reason: impl Into<String>) -> Applied {
        self.desk.reject(number, &self.plan, reason.into())
    }

    /// The plan and its analysis as they are drawn: with what a preview changes.
    pub(super) fn drawn(&self) -> (&Plan, &Capacity) {
        let own = (&self.plan, &self.capacity);
        self.preview
            .as_deref()
            .map_or(own, |(plan, capacity)| (plan, capacity))
    }

    fn place(&self) -> Shown {
        Shown {
            row: self.row,
            day: self.day,
            selected: self.selected,
            left: self.left,
            top: self.top,
        }
    }

    /// The resource of a row; a group has none of its own.
    pub(super) fn hand_at(&self, row: usize) -> Option<usize> {
        let line = self.capacity.lines().get(row)?;
        line.members.first().copied().filter(|_| !line.is_group())
    }

    fn row_of(&self, resource: usize) -> Option<usize> {
        let id = self.plan.resources().get(resource)?.id().clone();
        self.capacity.line_of(&LineKey::Resource(id))
    }

    /// Shows another plan under other rules; the cursor, its selection and the shown time stay.
    ///
    /// # Errors
    ///
    /// As [`Capacity::new`]; the state then stays as it was.
    pub fn set_data(&mut self, plan: Plan, rules: CapacityRules) -> Result<(), ModelError> {
        let capacity = Capacity::new(&plan, &self.zone, &rules)?;
        let cursor = self.capacity.lines().get(self.row).map(|l| l.key.clone());
        let found = cursor.and_then(|key| capacity.line_of(&key));
        // A selected row that is gone leaves no selection behind.
        self.selected &= found.is_some();
        let last = capacity.lines().len().saturating_sub(1);
        self.row = found.unwrap_or_else(|| self.row.min(last));
        self.current = self.current.take().filter(|id| plan.task(id).is_some());
        self.over = over_days(&capacity);
        let was = std::mem::replace(&mut self.plan, plan);
        self.rules = rules;
        self.capacity = capacity;
        self.top = self.top.min(last as f64);
        self.page = 0;
        self.schedule = self.plan.schedule(&self.zone);
        if self.desk.reconcile(&was, &self.plan) {
            self.before = None;
        }
        self.redraw();
        Ok(())
    }

    /// The plan.
    pub fn plan(&self) -> &Plan {
        &self.plan
    }

    /// The rules of the capacity.
    pub fn rules(&self) -> &CapacityRules {
        &self.rules
    }

    /// The analysis.
    pub fn capacity(&self) -> &Capacity {
        &self.capacity
    }

    /// The length of a column.
    pub fn period(&self) -> Period {
        self.period
    }

    /// Whether the histogram or the table is shown.
    pub fn mode(&self) -> CapacityMode {
        self.mode
    }

    /// The current task.
    pub fn current(&self) -> Option<&Id> {
        self.current.as_ref()
    }

    /// The selected row and a day of the selected period.
    pub fn selection(&self) -> Option<(&LineKey, Date)> {
        let line = self.capacity.lines().get(self.row)?;
        let date = Date::from_day_number(self.day)?;
        self.selected.then_some((&line.key, date))
    }

    /// Puts the cursor on this day and shows it from the first column on.
    pub fn show(&mut self, date: Date) {
        self.day = date.day_number();
        self.left = self.day;
        self.page = 0;
    }

    /// Makes a task current and shows where its work starts: the row of the first resource that
    /// works on it. Returns `false` for an unknown task.
    pub fn go_to(&mut self, task: &Id) -> bool {
        let Some(at) = self.plan.position(task) else {
            return false;
        };
        self.current = Some(task.clone());
        let assigned = self.plan.assigned().iter();
        if let Some(&[_, resource]) = assigned.clone().find(|a| a[0] == at) {
            let id = self.plan.resources()[resource].id().clone();
            let row = self.capacity.line_of(&LineKey::Resource(id));
            self.row = row.unwrap_or(self.row);
            self.reveal_row();
            if let Some([first, _]) = days_of(&self.plan.schedule(&self.zone)[at]) {
                self.day = first;
                self.left = first;
            }
        }
        true
    }

    pub(super) fn count(&self) -> usize {
        self.capacity.lines().len()
    }

    pub(super) fn over_count(&self) -> usize {
        self.over.len()
    }

    /// The first day of the period that holds `day` and the day after its last one.
    pub(super) fn bounds(&self, day: i64, first: u8) -> [i64; 2] {
        let from = self.period.start(day, first);
        [from, self.period.step(from, 1)]
    }

    /// The nearest over-allocated period after the cursor (`forward`) or before it, as day and
    /// row, in the order of time and then of rows.
    pub(super) fn next_over(&self, forward: bool, first: u8) -> Option<(i64, usize)> {
        let [from, to] = self.bounds(self.day, first);
        let start = self.over.partition_point(|&(day, _)| day < from);
        let end = self.over.partition_point(|&(day, _)| day < to);
        // Another row of the period of the cursor.
        let rows = self.over[start..end].iter().map(|&(_, row)| row);
        let here = if forward {
            rows.filter(|&row| row > self.row).min()
        } else {
            rows.filter(|&row| row < self.row).max()
        };
        if let Some(row) = here {
            return Some((from, row));
        }
        let nearest = if forward {
            self.over.get(end)
        } else {
            start.checked_sub(1).map(|at| &self.over[at])
        }?;
        let [from, to] = self.bounds(nearest.0, first);
        let start = self.over.partition_point(|&(day, _)| day < from);
        let end = self.over.partition_point(|&(day, _)| day < to);
        let rows = self.over[start..end].iter().map(|&(_, row)| row);
        let row = if forward { rows.min() } else { rows.max() }?;
        Some((from, row))
    }

    pub(super) fn columns_shown(&self) -> usize {
        (self.size[0] / super::resource::COLUMN).floor().max(0.0) as usize
    }

    pub(super) fn rows_in(&self, height: f32) -> usize {
        if height <= 0.0 {
            return 0;
        }
        // A room of exactly some rows must not lose one to rounding.
        (self.size[1] / height + 0.01).floor().max(0.0) as usize
    }

    /// The first days of the shown periods.
    pub(super) fn columns(&self, first: u8) -> Vec<i64> {
        let left = self.period.start(self.left, first);
        (0..self.columns_shown() as i64)
            .map(|i| self.period.step(left, i))
            .collect()
    }

    /// Keeps the cursor and the shown time on days that have a date.
    pub(super) fn keep_dated(&mut self) {
        let day = |year, month, day| Date::new(year, month, day).map(Date::day_number);
        let first = day(-9999, 3, 1).unwrap_or(0);
        let last = day(9999, 6, 1).unwrap_or(0);
        self.day = self.day.clamp(first, last);
        self.left = self.left.clamp(first, last);
    }

    /// Scrolls so that the cursor is in the shown part.
    pub(super) fn reveal(&mut self, first: u8) {
        let columns = self.columns_shown().max(1) as i64;
        let left = self.period.start(self.left, first);
        let cursor = self.period.start(self.day, first);
        if cursor < left {
            self.left = cursor;
        } else if cursor >= self.period.step(left, columns) {
            self.left = self.period.step(cursor, 1 - columns);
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

    fn reveal_row(&mut self) {
        let rows = self.rows_in(self.row_height);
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

impl Moves for CapacityState {
    type Event = CapacityEvent;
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
        match self.period {
            Period::Day | Period::Week => [1, 7],
            Period::Month => [7, 28],
        }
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
        self.hand_at(self.row)
    }

    fn strained(&self, resource: usize) -> u32 {
        let (plan, capacity) = self.drawn();
        let task = self.desk.shift.as_ref().map(|shift| &shift.task);
        let days = task.and_then(|task| staff::days(plan, task, &self.zone));
        match (days, self.row_of(resource)) {
            (Some([from, to]), Some(row)) => capacity.figures(row, from, to).over_days,
            _ => 0,
        }
    }

    fn redraw(&mut self) {
        let change = desk::change(self);
        self.preview = change.and_then(|change| {
            let plan = self.plan.worked(&change).ok()?;
            let rules = (&self.zone, &self.rules);
            let capacity = match self.plan.touched(&change) {
                Some(touched) => self.capacity.reworked(&plan, rules, &touched),
                None => Capacity::new(&plan, rules.0, rules.1),
            };
            let capacity = capacity.ok()?;
            Some(Box::new((plan, capacity)))
        });
    }

    fn follow(&mut self) {
        let Some(shift) = self.desk.shift.as_ref() else {
            return;
        };
        let moves = shift.act == Act::Time && shift.lane.is_none();
        let end = shift.part == Part::End;
        let hand = shift
            .work
            .as_ref()
            .and_then(|w| staff::hand_of(&self.plan, w));
        let row = shift.lane.or(hand).and_then(|hand| self.row_of(hand));
        let span = desk::after(self).map(|(_, after)| words::span(after, &self.zone));
        let place = self.place();
        self.before.get_or_insert(place);
        self.selected = true;
        self.row = row.unwrap_or(self.row);
        if let Some(span) = span {
            let ms = if end { span.end_ms - 1 } else { span.start_ms };
            let [from, to] = self.bounds(self.day, self.first);
            let inside = from * DAY_MS < span.end_ms && span.start_ms < to * DAY_MS;
            if moves || !inside {
                self.day = ms.div_euclid(DAY_MS);
            }
        }
        self.keep_dated();
        self.reveal(self.first);
    }

    fn settled(&mut self, applied: bool) -> Option<CapacityEvent> {
        if applied {
            // After a drag the cursor goes where the work went.
            self.follow();
        }
        let before = self.before.take()?;
        if !applied {
            (self.row, self.day, self.selected) = (before.row, before.day, before.selected);
            (self.left, self.top) = (before.left, before.top);
            return None;
        }
        let [from, to] = self.bounds(self.day, self.first);
        let was = self.bounds(before.day, self.first);
        if before.selected && before.row == self.row && was == [from, to] {
            return None;
        }
        self.page = 0;
        Some(CapacityEvent::Selected {
            line: self.capacity.lines().get(self.row)?.key.clone(),
            from: Date::from_day_number(from)?,
            to: Date::from_day_number(to)?,
        })
    }

    fn travel(&mut self, grab: &Grab, to: [f32; 2]) -> (i64, Option<usize>) {
        let days = f64::from((to[0] - grab.from[0]) / super::resource::COLUMN);
        let days = match self.period {
            Period::Day => days.round() as i64,
            Period::Week => (days * 7.0).round() as i64,
            // About a month; whole weeks keep the days of the week.
            Period::Month => (days * 30.4 / 7.0).round() as i64 * 7,
        };
        let down = (grab.corner[1] + to[1]) / self.row_height.max(1.0);
        let row = (self.top.floor() as usize).checked_add_signed(down.floor() as isize);
        (days, row.and_then(|row| self.hand_at(row)))
    }

    fn chosen(task: Id) -> CapacityEvent {
        CapacityEvent::CurrentChanged(task)
    }

    fn propose<S>(
        link: &Link<S, Self, CapacityEvent>,
        s: &mut S,
        proposal: WorkProposal,
        tx: &mut Tx,
    ) {
        link.ask(s, proposal, tx);
    }
}
