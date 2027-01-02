//! The state of a roadmap view.

use rune::Tx;

use super::common::Link;
use super::desk::{self, Desk, Grab, Moves};
use super::edit::PlanProposal;
use super::roadmap::{LANES, LEAST};
use super::words;
use crate::model::base::{Applied, Id};
use crate::model::plan::{Lane, Part, Plan, RoadRow, Scheduled, Spans, default_lanes, pack};
use crate::model::time::{DAY_MS, Unit, Zone};
use crate::view::patterns::columns::{Lead, Resize};

/// The least width of a mark, which holds the beginning of its title.
pub(super) const ROOM: f64 = 96.0;
/// The room before the first mark.
const LEAD: f64 = 16.0;

/// How much time a point of the axis is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum RoadmapLevel {
    /// A column for each month.
    #[default]
    Month,
    /// A column for each quarter.
    Quarter,
    /// A column for each year.
    Year,
}

impl RoadmapLevel {
    pub(super) fn points_per_day(self) -> f64 {
        match self {
            RoadmapLevel::Month => 4.0,
            RoadmapLevel::Quarter => 1.5,
            RoadmapLevel::Year => 0.45,
        }
    }

    pub(super) fn unit(self) -> Unit {
        match self {
            RoadmapLevel::Month => Unit::Month,
            RoadmapLevel::Quarter => Unit::Quarter,
            RoadmapLevel::Year => Unit::Year,
        }
    }

    /// The level `by` steps farther, kept within the levels.
    pub(super) fn farther(self, by: isize) -> RoadmapLevel {
        let all = [
            RoadmapLevel::Month,
            RoadmapLevel::Quarter,
            RoadmapLevel::Year,
        ];
        all[(self as isize + by).clamp(0, 2).unsigned_abs()]
    }
}

/// One thing the user did. The state holds the change already.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum RoadmapEvent {
    /// Another task is current.
    CurrentChanged(Id),
    /// The axis has another level.
    LevelChanged(RoadmapLevel),
    /// Another part of the time or of the rows is shown.
    Scrolled,
    /// The user asked for the current task, with Enter or a second press.
    Activated(Id),
    /// The user asks for a change. The host answers with [`RoadmapState::accept`] or
    /// [`RoadmapState::reject`].
    Proposed(PlanProposal),
}

/// What a [`RoadmapView`](super::RoadmapView) shows and where the user is in it.
#[derive(Clone, Debug)]
pub struct RoadmapState {
    pub(super) key: String,
    plan: Plan,
    zone: Zone,
    schedule: Vec<Scheduled>,
    /// The lanes of the host, or none for those of the summary tasks.
    given: Option<Vec<Lane>>,
    lanes: Vec<Lane>,
    rows: Vec<RoadRow>,
    /// The first and last millisecond of all marks.
    extent: Option<[i64; 2]>,
    pub(super) level: RoadmapLevel,
    /// The time at the left edge and the first row; fractions come from the wheel.
    pub(super) left: f64,
    pub(super) top: f64,
    pub(super) size: [f32; 2],
    /// The width of the names.
    pub(super) names: Lead,
    /// The height of a row, of the `Kit` of the last build.
    pub(super) row_height: f32,
    pub(super) current: Option<Id>,
    /// The row and mark of the current task: where the keys left it, for a task that is in
    /// several lanes. Found when the rows or the current task change, not while drawing.
    at: Option<(usize, usize)>,
    /// The task that is being moved, and what waits for the host.
    pub(super) desk: Desk,
    /// Where the shown part was before a task was moved.
    left_before: Option<f64>,
}

impl RoadmapState {
    /// The time zone that the view shows times in.
    #[cfg(feature = "file-export")]
    pub(super) fn own_zone(&self) -> &Zone {
        &self.zone
    }

    /// The state of the view under the element key `key`, which shows `plan` in the time zone
    /// `zone`, with a lane for each top-level summary task.
    pub fn new(key: impl Into<String>, plan: Plan, zone: Zone) -> RoadmapState {
        let mut state = RoadmapState {
            key: key.into(),
            schedule: plan.schedule(&zone),
            plan,
            zone,
            given: None,
            lanes: Vec::new(),
            rows: Vec::new(),
            extent: None,
            level: RoadmapLevel::default(),
            left: 0.0,
            top: 0.0,
            size: [0.0, 0.0],
            names: Lead::default(),
            row_height: 0.0,
            current: None,
            at: None,
            desk: Desk::default(),
            left_before: None,
        };
        state.refresh();
        let first = state.extent.map_or(0, |e| e[0]) as f64;
        state.left = first - LEAD * state.ms_per_point();
        state
    }

    /// Shows another plan; the shown time stays.
    pub fn set_plan(&mut self, plan: Plan) {
        self.schedule = plan.schedule(&self.zone);
        self.current = self.current.take().filter(|id| plan.task(id).is_some());
        if self.desk.reconcile(&self.plan, &plan) {
            self.left_before = None;
        }
        self.plan = plan;
        self.refresh();
    }

    /// The proposals that the host has not answered, the oldest first.
    pub fn proposals(&self) -> &[PlanProposal] {
        self.desk.proposals()
    }

    /// Ends the pending state of a proposal that the host took over. The host sets the new plan
    /// with [`RoadmapState::set_plan`].
    pub fn accept(&mut self, number: u64) -> Applied {
        self.desk.accept(number)
    }

    /// Ends the pending state of a proposal that the host refused, and shows `reason` with it.
    pub fn reject(&mut self, number: u64, reason: impl Into<String>) -> Applied {
        self.desk.reject(number, &self.plan, reason.into())
    }

    /// Groups the tasks in these lanes, or again by summary task for `None`.
    pub fn set_lanes(&mut self, lanes: Option<Vec<Lane>>) {
        self.given = lanes;
        self.top = 0.0;
        self.refresh();
    }

    /// The plan.
    pub fn plan(&self) -> &Plan {
        &self.plan
    }

    /// The shown lanes.
    pub fn lanes(&self) -> &[Lane] {
        &self.lanes
    }

    /// The current task.
    pub fn current(&self) -> Option<&Id> {
        self.current.as_ref()
    }

    /// The level of the axis.
    pub fn level(&self) -> RoadmapLevel {
        self.level
    }

    /// Changes the level and keeps the middle of the shown time. Returns whether it changed.
    pub fn set_level(&mut self, level: RoadmapLevel) -> bool {
        if level == self.level {
            return false;
        }
        let half = f64::from(self.size[0]) / 2.0;
        let middle = self.left + half * self.ms_per_point();
        self.level = level;
        self.left = middle - half * self.ms_per_point();
        self.refresh();
        true
    }

    /// Makes a task current and shows its mark. Returns `false` for an unknown task.
    pub fn go_to(&mut self, task: &Id) -> bool {
        let Some(position) = self.plan.position(task) else {
            return false;
        };
        self.current = Some(task.clone());
        self.at = self.find(position);
        self.reveal();
        true
    }

    /// The first row and mark of the task at a position.
    fn find(&self, position: usize) -> Option<(usize, usize)> {
        self.rows.iter().enumerate().find_map(|(row, r)| {
            let mark = r.marks.iter().position(|m| m.task == position)?;
            Some((row, mark))
        })
    }

    pub(super) fn rows(&self) -> &[RoadRow] {
        &self.rows
    }

    pub(super) fn schedule(&self) -> &[Scheduled] {
        &self.schedule
    }

    pub(super) fn ms_per_point(&self) -> f64 {
        DAY_MS as f64 / self.level.points_per_day()
    }

    pub(super) fn rows_shown(&self) -> usize {
        self.rows_in(self.row_height)
    }

    /// How many rows of this height fit.
    pub(super) fn rows_in(&self, height: f32) -> usize {
        if height <= 0.0 {
            return 0;
        }
        (self.size[1] / height + 0.01).floor().max(0.0) as usize
    }

    /// The row and mark of the current task, if it is on the roadmap.
    pub(super) fn current_at(&self) -> Option<(usize, usize)> {
        self.at
    }

    /// Makes the mark there current. Returns its task.
    pub(super) fn select(&mut self, at: (usize, usize)) -> Option<Id> {
        let mark = self.rows.get(at.0)?.marks.get(at.1)?;
        let id = self.plan.tasks()[mark.task].id().clone();
        self.at = Some(at);
        self.current = Some(id.clone());
        self.reveal();
        Some(id)
    }

    /// The width of the names beside the cells.
    pub(super) fn beside(&self) -> f32 {
        self.names.width(LANES, LEAST)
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

    /// Takes the room of the rows; a task gone to before the first layout is shown now.
    pub(super) fn resize(&mut self, size: [f32; 2], row_height: f32) {
        let first = self.size[1] <= 0.0;
        self.size = size;
        self.row_height = row_height;
        if first {
            self.reveal();
        }
    }

    /// Scrolls so that the current mark is in the shown part, once there is one.
    fn reveal(&mut self) {
        let Some((row, mark)) = self.current_at().filter(|_| self.size[1] > 0.0) else {
            return;
        };
        let shown = self.rows_shown().max(1);
        let top = self.top.floor() as usize;
        if row < top {
            self.top = row as f64;
        } else if row >= top + shown {
            self.top = (row + 1 - shown) as f64;
        }
        let start = self.rows[row].marks[mark].start_ms as f64;
        let width = f64::from(self.size[0]) * self.ms_per_point();
        let lead = LEAD * self.ms_per_point();
        let room = ROOM * self.ms_per_point();
        if self.size[0] > 0.0 && (start < self.left || start > self.left + width - room) {
            self.left = start - lead;
        }
    }

    /// Shows time and rows from here, as far as there is something to show.
    pub(super) fn scroll_to(&mut self, left: f64, top: f64) {
        let width = f64::from(self.size[0]) * self.ms_per_point();
        self.left = match self.extent {
            Some([first, last]) => left.clamp(first as f64 - width, last as f64),
            None => left,
        };
        let most = self.rows.len().saturating_sub(self.rows_shown().max(1));
        self.top = top.clamp(0.0, most as f64);
    }

    fn refresh(&mut self) {
        self.lanes = self
            .given
            .clone()
            .unwrap_or_else(|| default_lanes(&self.plan));
        let room = (ROOM * self.ms_per_point()) as i64;
        self.rows = pack(&self.plan, &self.schedule, &self.lanes, [room, room]);
        let marks = self.rows.iter().flat_map(|r| &r.marks);
        let spans = marks.map(|m| (m.start_ms, m.end_ms, m.task));
        self.extent = Spans::new(spans.collect()).extent();
        self.top = self.top.min(self.rows.len().saturating_sub(1) as f64);
        let current = self.current.as_ref();
        self.at = current
            .and_then(|id| self.plan.position(id))
            .and_then(|position| self.find(position));
    }
}

impl Moves for RoadmapState {
    type Event = RoadmapEvent;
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
        let position = self.plan.position(task);
        self.at = position.and_then(|position| self.find(position));
    }

    fn steps(&self) -> [i64; 2] {
        match self.level {
            RoadmapLevel::Month => [1, 7],
            RoadmapLevel::Quarter => [7, 28],
            RoadmapLevel::Year => [28, 91],
        }
    }

    fn row_days(&self) -> Option<i64> {
        None
    }

    fn own_lanes(&self) -> bool {
        self.given.is_none()
    }

    fn follow(&mut self) {
        let Some((shift, after)) = desk::after(self) else {
            return;
        };
        let (part, lane) = (shift.part, shift.lane);
        let span = words::span(after, &self.zone);
        let edge = if part == Part::End {
            span.end_ms
        } else {
            span.start_ms
        } as f64;
        self.left_before.get_or_insert(self.left);
        let width = f64::from(self.size[0]) * self.ms_per_point();
        let lead = LEAD * self.ms_per_point();
        if width > 0.0 && (edge < self.left + lead || edge > self.left + width - lead) {
            self.left = edge - width / 2.0;
        }
        let row = lane.and_then(|lane| self.rows.iter().position(|r| r.lane == lane));
        if let Some(row) = row {
            let shown = self.rows_shown().max(1) as f64;
            self.top = self.top.min(row as f64).max(row as f64 + 1.0 - shown);
        }
    }

    fn settled(&mut self, _: bool) -> Option<RoadmapEvent> {
        let before = self.left_before.take()?;
        (before != self.left).then_some(RoadmapEvent::Scrolled)
    }

    fn travel(&mut self, grab: &Grab, to: [f32; 2]) -> (i64, Option<usize>) {
        let [step, _] = self.steps();
        let ms = f64::from(to[0] - grab.from[0]) * self.ms_per_point();
        let steps = (ms / (step * DAY_MS) as f64).round() as i64;
        // The row under the pointer, told from the row of the task.
        let row = self.current_at().and_then(|(row, _)| {
            let down = (grab.corner[1] + to[1]) / self.row_height.max(1.0);
            row.checked_add_signed(down.floor() as isize)
        });
        let lane = row.and_then(|row| self.rows.get(row)).map(|r| r.lane);
        (steps * step, lane)
    }

    fn chosen(task: Id) -> RoadmapEvent {
        RoadmapEvent::CurrentChanged(task)
    }

    fn propose<S>(
        link: &Link<S, Self, RoadmapEvent>,
        s: &mut S,
        proposal: PlanProposal,
        tx: &mut Tx,
    ) {
        link.send(s, RoadmapEvent::Proposed(proposal), tx);
    }
}
