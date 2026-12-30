//! The state of a resource view.

use crate::model::base::Id;
use crate::model::plan::{Loads, Plan, days_of, week_start};
use crate::model::time::{Date, WorkCalendar, Zone};

/// What one column of a resource view holds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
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
    /// The height of a resource, of the `Kit` of the last build.
    pub(super) row_height: f32,
    pub(super) current: Option<Id>,
    /// Whether the tasks of the cursor's cell are listed, and which page of them.
    pub(super) open: bool,
    pub(super) page: usize,
}

impl ResourceState {
    /// The time zone that the view shows times in.
    #[cfg(feature = "export")]
    pub(super) fn own_zone(&self) -> &Zone {
        &self.zone
    }

    /// The state of the view under the element key `key`, which shows the resources of `plan` in
    /// the time zone `zone`. It starts at the first day with work.
    pub fn new(key: impl Into<String>, plan: Plan, zone: Zone) -> ResourceState {
        let calendar = WorkCalendar::default();
        let loads = Loads::new(&plan, &zone, &calendar);
        let day = loads.first_day().unwrap_or(0);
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
            row_height: 0.0,
            current: None,
            open: false,
            page: 0,
        }
    }

    /// Shows another plan; the cursor and the shown time stay.
    pub fn set_plan(&mut self, plan: Plan) {
        let cursor = self.plan.resources().get(self.row).map(|r| r.id().clone());
        self.plan = plan;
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
        self.top = self.top.min(self.count().saturating_sub(1) as f64);
        self.page = 0;
    }

    /// The working days of the resources without a calendar of their own.
    pub fn set_calendar(&mut self, calendar: WorkCalendar) {
        self.calendar = calendar;
        self.loads = Loads::new(&self.plan, &self.zone, &self.calendar);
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

/// The first and last day that the views go to: a week within what [`Date`] holds, so that a week
/// around them has its dates too.
fn dated() -> [i64; 2] {
    let day = |year, month, day| Date::new(year, month, day).map(Date::day_number);
    let first = day(-9999, 1, 1).map_or(0, |d| d + 7);
    let last = day(9999, 12, 31).map_or(0, |d| d - 7);
    [first, last]
}
