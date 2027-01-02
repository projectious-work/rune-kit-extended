//! The state a host keeps (`RKA-014`). The plot engine holds the shown part: its time axis for
//! the calendar, its band axis for the rows and its hit test for the bars.

use std::collections::BTreeSet;

use super::arranging::{Naming, RowGrab};
use super::edit::{Draft, Grab, Notice, PlanProposal};
use super::slack::Shown;
use crate::model::base::{Id, ModelError, Presence, Spot};
use crate::model::plan::{Baseline, Plan, PlanChange, Scheduled, TaskGroup};
use crate::model::plot::{Axis, IntervalItem, Layer, PlotInput, PlotState, Span, Viewport, Window};
use crate::model::time::{DAY_MS, Unit, WorkCalendar, Zone};
use crate::view::patterns::FoldedToolbarState;
use crate::view::patterns::columns::Widths;
use crate::view::patterns::people::with_presence;
use crate::view::render::PinchSteps;
use crate::view::tokens::Density;

/// The room before the first bar when the view is first shown, and beside a bar gone to.
const LEAD: f64 = 24.0;
/// The layer of the engine that holds the bars.
const TASKS: &str = "tasks";

/// How much time a point of the axis is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Zoom {
    /// A column for each day.
    Day,
    /// A column for each week.
    #[default]
    Week,
    /// A column for each month.
    Month,
    /// A column for each quarter.
    Quarter,
}

impl Zoom {
    /// From the closest to the farthest.
    pub(super) const ALL: [Zoom; 4] = [Zoom::Day, Zoom::Week, Zoom::Month, Zoom::Quarter];

    fn points_per_day(self) -> f64 {
        match self {
            Zoom::Day => 32.0,
            Zoom::Week => 12.0,
            Zoom::Month => 3.5,
            Zoom::Quarter => 1.2,
        }
    }

    /// The unit of the columns, and the one of the line of labels above them.
    pub(super) fn units(self) -> (Unit, Unit) {
        match self {
            Zoom::Day => (Unit::Day, Unit::Month),
            Zoom::Week => (Unit::Week, Unit::Month),
            Zoom::Month => (Unit::Month, Unit::Year),
            Zoom::Quarter => (Unit::Quarter, Unit::Year),
        }
    }

    /// The level `by` steps farther, kept within the levels.
    pub(super) fn farther(self, by: isize) -> Zoom {
        let at = (self as isize + by).clamp(0, 3);
        Zoom::ALL[at.unsigned_abs()]
    }
}

/// One thing the user did. The state holds the change already; a proposed change of the plan it
/// only holds as pending.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum GanttEvent {
    /// Another row is current.
    CurrentChanged(Id),
    /// A summary task was folded or unfolded.
    Folded {
        /// The task.
        task: Id,
        /// Whether its parts are hidden now.
        folded: bool,
    },
    /// The axis has another zoom level.
    Zoomed(Zoom),
    /// The user showed or hid the baseline.
    BaselineShown(bool),
    /// The user showed or hid the critical path.
    CriticalShown(bool),
    /// Another part of the time or of the rows is shown.
    ViewportChanged(Viewport),
    /// The user asked for a task, with Enter.
    Activated(Id),
    /// The user asks for a change of the plan, which the host answers.
    Proposed(PlanProposal),
}

/// What a [`GanttView`](super::GanttView) shows and where the user is in it.
#[derive(Clone, Debug)]
pub struct GanttState {
    pub(super) key: String,
    /// What has room in the line above the plan and in the one of the editing actions.
    pub(super) tools: FoldedToolbarState,
    pub(super) edits: FoldedToolbarState,
    /// The plan of the host.
    plan: Plan,
    /// The same plan with the tasks that are being created or wait for it, while there are some.
    with_new: Option<Plan>,
    /// That plan by groups, while the host gives some that fit it.
    grouped: Option<Plan>,
    groups: Vec<TaskGroup>,
    zone: Zone,
    /// The times and the pauses of the tasks as they are drawn.
    schedule: Vec<Scheduled>,
    pauses: Vec<Vec<Span>>,
    folded: BTreeSet<Id>,
    /// The position of the task of each shown row, and the row of each task.
    rows: Vec<usize>,
    row_of: Vec<Option<usize>>,
    pub(super) current: Option<Id>,
    zoom: Zoom,
    plot: PlotState,
    /// The size of the axis, zero until it is laid out.
    size: [f32; 2],
    /// The width of the whole view, zero until it is laid out.
    pub(super) wide: f32,
    /// The widths of the columns of the tree.
    pub(super) widths: Widths,
    /// The height of a row, of the `Kit` that the view was built with last.
    pub(super) row: f32,
    /// Whether the shown time was chosen, so that the first layout leaves it.
    placed: bool,
    calendar: Option<WorkCalendar>,
    baseline: Option<Baseline>,
    /// The planned time of each task; empty without a baseline.
    planned: Vec<Option<Scheduled>>,
    baseline_hidden: bool,
    /// The critical path of the plan, while the host gives rules for it.
    pub(super) slack: Option<Shown>,
    /// Whether the running drag moved anything; `None` without a drag.
    pub(super) dragged: Option<bool>,
    /// What two fingers have zoomed since the last step of the scale.
    pub(super) pinch: PinchSteps,
    /// What was shown when the thumb was taken.
    pub(super) thumb_from: Option<Viewport>,
    /// The preview of an unfinished edit, and the press that may drag it.
    pub(super) draft: Option<Draft>,
    pub(super) grab: Option<Grab>,
    /// The press of a row that may move it in the tree.
    pub(super) row_grab: Option<RowGrab>,
    /// The proposals without an answer, and how many there were.
    pub(super) proposals: Vec<PlanProposal>,
    pub(super) made: u64,
    pub(super) notice: Option<Notice>,
    presence: Presence,
}

with_presence!(GanttState);

/// The window from `from` over `width`, which the callers keep positive.
fn window(from: f64, width: f64) -> Option<Window> {
    Window::new(from, from + width).ok()
}

impl GanttState {
    /// The time zone that the view shows times in.
    #[cfg(feature = "file-export")]
    pub(super) fn own_zone(&self) -> &Zone {
        &self.zone
    }

    /// The state of the view under the element key `key`, which shows `plan` in the time zone
    /// `zone`.
    pub fn new(key: impl Into<String>, plan: Plan, zone: Zone) -> GanttState {
        // Replaced by the first placing; the engine takes any viewport here.
        let viewport = Viewport {
            x: Window::UNIT,
            y: Window::UNIT,
        };
        let plot = PlotState::new(Axis::Time, Axis::Band, viewport);
        let key = key.into();
        let mut state = GanttState {
            tools: FoldedToolbarState::new(format!("{key}/toolbar")),
            edits: FoldedToolbarState::new(format!("{key}/edit")),
            key,
            schedule: plan.schedule(&zone),
            pauses: plan.pauses(&zone),
            plan,
            with_new: None,
            grouped: None,
            groups: Vec::new(),
            zone,
            folded: BTreeSet::new(),
            rows: Vec::new(),
            row_of: Vec::new(),
            current: None,
            zoom: Zoom::default(),
            plot,
            size: [0.0, 0.0],
            wide: 0.0,
            widths: Widths::default(),
            row: Density::default().row(),
            placed: false,
            calendar: None,
            baseline: None,
            planned: Vec::new(),
            baseline_hidden: false,
            slack: None,
            dragged: None,
            pinch: PinchSteps::default(),
            thumb_from: None,
            draft: None,
            grab: None,
            row_grab: None,
            proposals: Vec::new(),
            made: 0,
            notice: None,
            presence: Presence::default(),
        };
        state.refresh();
        state.place(state.first_left(), 0.0);
        state
    }

    /// Where the user is, for the others: the task that they change, or the current one.
    pub fn spot(&self) -> Option<Spot> {
        let spot = Spot::at(self.current.clone()?);
        Some(if self.draft.is_some() {
            spot.writing(true)
        } else {
            spot
        })
    }

    /// Shows another plan. Folded tasks, the current row and the shown part stay where the tasks
    /// still exist.
    pub fn set_plan(&mut self, plan: Plan) {
        self.plan = plan;
        self.redraw();
    }

    /// Shows the tasks under these groups instead of under their parents, such as by team; none
    /// for the tree of the plan. The groups stay for the next plans. Changes are still proposed
    /// for the plan of the host, and a group itself cannot be changed.
    ///
    /// # Errors
    ///
    /// Those of [`Plan::grouped`]; then nothing changes.
    pub fn set_groups(&mut self, groups: Vec<TaskGroup>) -> Result<(), ModelError> {
        let before = std::mem::replace(&mut self.groups, groups);
        match self.by_groups() {
            Ok(_) => {
                self.redraw();
                Ok(())
            }
            Err(error) => {
                self.groups = before;
                Err(error)
            }
        }
    }

    /// The groups that the host set, which are shown while they fit the plan.
    pub fn groups(&self) -> &[TaskGroup] {
        &self.groups
    }

    fn by_groups(&self) -> Result<Option<Plan>, ModelError> {
        if self.groups.is_empty() {
            return Ok(None);
        }
        self.own().grouped(&self.groups).map(Some)
    }

    /// The plan of the host with the tasks to create, in its own tree.
    fn own(&self) -> &Plan {
        self.with_new.as_ref().unwrap_or(&self.plan)
    }

    /// Adds the tasks that wait to be created and the one whose title is being written. One that
    /// the plan has by now, or whose place is gone, is left out.
    fn add_new(&self) -> Option<Plan> {
        let mut out: Option<Plan> = None;
        let mut add = |change: &PlanChange| {
            if let Ok(next) = out.as_ref().unwrap_or(&self.plan).applied(change) {
                out = Some(next);
            }
        };
        for proposal in &self.proposals {
            if matches!(proposal.change, PlanChange::Add(_)) {
                add(&proposal.change);
            }
        }
        if let Some(new) = self.naming().and_then(Naming::branch) {
            add(&PlanChange::Add(Box::new(new)));
        }
        out
    }

    /// Follows another plan, other groups or other tasks to create.
    pub(super) fn redraw(&mut self) {
        self.reconcile();
        self.with_new = self.add_new();
        // Groups that the new plan does not allow, as one named like a new task, are not shown.
        self.grouped = self.by_groups().unwrap_or(None);
        self.schedule = self.drawn().schedule(&self.zone);
        self.pauses = self.drawn().pauses(&self.zone);
        self.place_baseline();
        self.find_slack();
        let own = self.with_new.as_ref().unwrap_or(&self.plan);
        let plan = self.grouped.as_ref().unwrap_or(own);
        // What is folded in the plan of the host stays so while groups are shown instead.
        self.folded.retain(|id| {
            [plan, own].into_iter().any(|plan| {
                plan.position(id)
                    .is_some_and(|at| !plan.children_of(at).is_empty())
            })
        });
        self.current = self.current.take().filter(|id| plan.task(id).is_some());
        self.refresh();
        self.show_current();
        self.scroll_to(self.left(), self.top());
    }

    /// Hands a current task that is hidden on to the folded one above it.
    fn show_current(&mut self) {
        let plan = self.drawn();
        let mut at = self.current.as_ref().and_then(|id| plan.position(id));
        while let Some(task) = at.filter(|&task| self.row_of[task].is_none()) {
            at = plan.parent_of(task);
        }
        self.current = at.map(|at| plan.tasks()[at].id().clone());
    }

    /// Compares the plan with this baseline, or with none. Whether it is shown stays as the user
    /// chose it. Neither [`GanttState::set_plan`] nor an edit changes a baseline.
    pub fn set_baseline(&mut self, baseline: Option<Baseline>) {
        self.baseline = baseline;
        self.place_baseline();
        self.scroll_to(self.left(), self.top());
    }

    /// The baseline, shown or not.
    pub fn baseline(&self) -> Option<&Baseline> {
        self.baseline.as_ref()
    }

    /// Whether there is a baseline and it is shown.
    pub fn baseline_shown(&self) -> bool {
        self.baseline.is_some() && !self.baseline_hidden
    }

    /// Shows or hides the baseline. Returns whether that changed what is shown.
    pub fn set_baseline_shown(&mut self, shown: bool) -> bool {
        if self.baseline.is_none() || shown == self.baseline_shown() {
            return false;
        }
        self.baseline_hidden = !shown;
        self.scroll_to(self.left(), self.top());
        true
    }

    /// The planned times that are shown, by the position of the task; empty when none are.
    pub(super) fn planned(&self) -> &[Option<Scheduled>] {
        if self.baseline_hidden {
            &[]
        } else {
            &self.planned
        }
    }

    fn place_baseline(&mut self) {
        let baseline = self.baseline.as_ref();
        self.planned = baseline.map_or_else(Vec::new, |b| b.schedule(self.drawn(), &self.zone));
    }

    /// The plan of the host, also while its tasks are shown by groups.
    pub fn plan(&self) -> &Plan {
        &self.plan
    }

    /// The plan as it is drawn: that of the host, or its tasks under the groups.
    pub(super) fn drawn(&self) -> &Plan {
        self.grouped.as_ref().unwrap_or_else(|| self.own())
    }

    /// The pauses of the drawn tasks, by their position.
    pub(super) fn pauses(&self) -> &[Vec<Span>] {
        &self.pauses
    }

    /// The time zone of the view.
    pub fn zone(&self) -> &Zone {
        &self.zone
    }

    /// The current task.
    pub fn current(&self) -> Option<&Id> {
        self.current.as_ref()
    }

    /// Whether the parts of this task are hidden.
    pub fn is_folded(&self, task: &Id) -> bool {
        self.folded.contains(task)
    }

    /// Hides or shows the parts of a task. Returns `false`, and changes nothing, for a task
    /// without parts or one that is so already. A current task that is hidden hands on to the
    /// folded one.
    pub fn set_folded(&mut self, task: &Id, folded: bool) -> bool {
        let parts = self
            .drawn()
            .position(task)
            .is_some_and(|at| !self.drawn().children_of(at).is_empty());
        if !parts || folded == self.is_folded(task) {
            return false;
        }
        if folded {
            self.folded.insert(task.clone());
        } else {
            self.folded.remove(task);
        }
        self.refresh();
        if self.current_row().is_none() && self.current.is_some() {
            self.current = Some(task.clone());
        }
        self.scroll_to(self.left(), self.top());
        true
    }

    /// The zoom level.
    pub fn zoom(&self) -> Zoom {
        self.zoom
    }

    /// Changes the zoom level and keeps the middle of the shown time. Returns whether it changed.
    pub fn set_zoom(&mut self, zoom: Zoom) -> bool {
        if zoom == self.zoom {
            return false;
        }
        let half = f64::from(self.size[0]) / 2.0;
        let middle = self.left() + half * self.ms_per_point();
        self.zoom = zoom;
        // Before the first layout there is no middle to keep.
        if self.size[0] > 0.0 || self.placed {
            self.placed = true;
            self.place(middle - half * self.ms_per_point(), self.top());
        } else {
            self.place(self.first_left(), self.top());
        }
        true
    }

    /// Unfolds the tasks above this one, makes it current and shows its row and the start of its
    /// bar. Returns `false` for a task that is unknown or that the groups leave out.
    pub fn go_to(&mut self, task: &Id) -> bool {
        let Some(at) = self.drawn().position(task) else {
            return false;
        };
        let mut above = self.drawn().parent_of(at);
        while let Some(parent) = above {
            let id = self.drawn().tasks()[parent].id().clone();
            self.folded.remove(&id);
            above = self.drawn().parent_of(parent);
        }
        self.refresh();
        self.current = Some(task.clone());
        self.reveal_row();
        if let Some(span) = self.schedule.get(at).and_then(|t| t.span) {
            let start = span.start_ms as f64;
            let lead = LEAD * self.ms_per_point();
            let width = f64::from(self.size[0]) * self.ms_per_point();
            if start < self.left() + lead / 2.0 || start > self.left() + width - 2.0 * lead {
                self.placed = true;
                self.place(start - lead, self.top());
            }
        }
        true
    }

    /// The tasks of the shown rows, from the top.
    pub fn shown(&self) -> impl Iterator<Item = &Id> {
        self.rows.iter().map(|&at| self.drawn().tasks()[at].id())
    }

    /// Shades the non-working days of this calendar, or none.
    pub fn set_calendar(&mut self, calendar: Option<WorkCalendar>) {
        self.calendar = calendar;
    }

    /// The shown time, in wall-clock milliseconds, and the shown rows.
    pub fn viewport(&self) -> Viewport {
        self.plot.viewport()
    }

    pub(super) fn calendar(&self) -> Option<&WorkCalendar> {
        self.calendar.as_ref()
    }

    pub(super) fn schedule(&self) -> &[Scheduled] {
        &self.schedule
    }

    pub(super) fn rows(&self) -> &[usize] {
        &self.rows
    }

    pub(super) fn row_of(&self) -> &[Option<usize>] {
        &self.row_of
    }

    pub(super) fn current_row(&self) -> Option<usize> {
        let at = self.drawn().position(self.current.as_ref()?)?;
        self.row_of.get(at).copied().flatten()
    }

    pub(super) fn size(&self) -> [f32; 2] {
        self.size
    }

    pub(super) fn left(&self) -> f64 {
        self.plot.viewport().x.start()
    }

    pub(super) fn top(&self) -> f64 {
        self.plot.viewport().y.start()
    }

    pub(super) fn ms_per_point(&self) -> f64 {
        DAY_MS as f64 / self.zoom.points_per_day()
    }

    /// Makes a row current. Returns whether that is another task.
    pub(super) fn select(&mut self, row: usize) -> bool {
        let Some(&at) = self.rows.get(row) else {
            return false;
        };
        let id = self.drawn().tasks()[at].id();
        if self.current.as_ref() == Some(id) {
            return false;
        }
        self.current = Some(id.clone());
        true
    }

    /// Scrolls so that the current row is whole in the shown part.
    pub(super) fn reveal_row(&mut self) {
        let Some(row) = self.current_row() else {
            return;
        };
        let room = f64::from(self.size[1] / self.row).max(1.0);
        let row = row as f64;
        let top = self.top().min(row).max(row + 1.0 - room);
        self.scroll_to(self.left(), top);
    }

    /// Shows the time and rows from here, as far as there is something to show.
    pub(super) fn scroll_to(&mut self, left: f64, top: f64) {
        let most = self.rows.len() as f64 - f64::from(self.size[1] / self.row);
        let top = if self.size[1] > 0.0 {
            top.clamp(0.0, most.max(0.0))
        } else {
            0.0
        };
        let width = f64::from(self.size[0]) * self.ms_per_point();
        let left = match self.extent() {
            // Never so far that no bar could be near.
            Some([first, last]) => left.clamp(first - width, last),
            None => left,
        };
        self.place(left, top);
    }

    /// The bar at a point of the axis, and the row there.
    pub(super) fn at(&self, at: [f32; 2]) -> (Option<usize>, bool) {
        let row = self.top() + f64::from(at[1] / self.row);
        let row = (row >= 0.0).then_some(row as usize);
        let row = row.filter(|&row| row < self.rows.len());
        (row, self.plot.hit(at).is_some())
    }

    /// Hands an input to the plot engine, which pans and scrolls.
    pub(super) fn apply(&mut self, input: PlotInput) {
        if let PlotInput::Resize { width, height, .. } = input {
            let (left, top) = (self.left(), self.top());
            let first = self.size[1] <= 0.0;
            // Without room for a while, such as beside a panel that fills the window: the place stays.
            if !first && height <= 0.0 {
                return;
            }
            self.plot.apply(input);
            self.size = [width, height];
            let left = if self.placed { left } else { self.first_left() };
            self.scroll_to(left, top);
            // A task gone to before the first layout is shown now.
            if first {
                self.reveal_row();
            }
            return;
        }
        let before = self.plot.viewport();
        self.plot.apply(input);
        if self.plot.viewport() != before {
            self.placed = true;
            self.scroll_to(self.left(), self.top());
        }
    }

    fn extent(&self) -> Option<[f64; 2]> {
        let planned = self.planned().iter().flatten();
        let spans = self.schedule.iter().chain(planned).filter_map(|t| t.span);
        spans
            .map(|s| [s.start_ms as f64, s.end_ms as f64])
            .reduce(|a, b| [a[0].min(b[0]), a[1].max(b[1])])
    }

    fn first_left(&self) -> f64 {
        let first = self.extent().map_or(0.0, |e| e[0]);
        first - LEAD * self.ms_per_point()
    }

    fn place(&mut self, left: f64, top: f64) {
        let width = f64::from(self.size[0].max(1.0)) * self.ms_per_point();
        let rows = f64::from(self.size[1] / self.row).max(1.0);
        if let (Some(x), Some(y)) = (window(left, width), window(top, rows)) {
            self.plot.set_viewport(Viewport { x, y });
        }
    }

    /// Finds the shown rows again and gives their bars to the engine.
    fn refresh(&mut self) {
        self.rows.clear();
        self.row_of = vec![None; self.drawn().tasks().len()];
        let mut hidden_below = usize::MAX;
        let order = self.drawn().order().to_vec();
        for at in order {
            let depth = self.drawn().depth_of(at);
            if depth > hidden_below {
                continue;
            }
            let folded = self.folded.contains(self.drawn().tasks()[at].id());
            hidden_below = if folded { depth } else { usize::MAX };
            self.row_of[at] = Some(self.rows.len());
            self.rows.push(at);
        }
        self.index();
    }

    fn index(&mut self) {
        let items: Vec<IntervalItem> = (0..)
            .zip(&self.rows)
            .filter_map(|(row, &at)| {
                let span = self.schedule.get(at)?.span?;
                let id = self.drawn().tasks()[at].id().clone();
                Some(IntervalItem { id, row, span })
            })
            .collect();
        // A valid plan has unique identities and no task that ends before it starts, so neither
        // call can fail.
        if let Ok(layer) = Layer::intervals(Id::new(TASKS), items.into())
            && self.plot.replace_layer(layer.clone()).is_err()
        {
            let _added = self.plot.add_layer(layer);
        }
    }
}
