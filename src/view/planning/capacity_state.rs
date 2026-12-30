//! The state of a capacity view.

use crate::model::base::{Id, ModelError};
use crate::model::plan::{Capacity, CapacityRules, LineKey, Period, Plan, days_of};
use crate::model::time::{Date, Zone};
use crate::view::patterns::FoldedToolbarState;

/// Whether the analysis is drawn or listed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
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
    pub(super) row_height: f32,
    pub(super) current: Option<Id>,
    /// Which page of the causes is shown.
    pub(super) page: usize,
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
    #[cfg(feature = "export")]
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
            row_height: 0.0,
            current: None,
            page: 0,
        })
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
        self.plan = plan;
        self.rules = rules;
        self.capacity = capacity;
        self.top = self.top.min(last as f64);
        self.page = 0;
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
