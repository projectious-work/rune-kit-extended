//! The state of a network view: what it shows, what is selected and where the view stands.

use super::network_edit::NetworkEdit;
use crate::model::base::{Id, ModelError};
use crate::model::plan::{Critical, Network, NetworkFrame, NetworkStep, Plan, Scheduled};
use crate::model::time::Zone;
use crate::view::patterns::Fold;
use crate::view::render::PinchSteps;

/// The width of a box at full size.
const NODE: f32 = 216.0;
/// The room that each line beside others takes at full size.
const LINE: f32 = 12.0;
/// The zoom levels, from far to near.
const ZOOMS: [f32; 7] = [0.25, 0.4, 0.6, 0.8, 1.0, 1.25, 1.5];
/// The level of full size in [`ZOOMS`].
const FULL: usize = 4;
/// The level of the farthest zoom at which a box still has its title; a view that shows the
/// network by itself goes no farther.
const TITLED: usize = 2;
/// The zoom of [`TITLED`].
pub(super) const TITLE_ZOOM: f32 = ZOOMS[TITLED];
/// How far a pointer may move and still mean a press.
const SLOP: f32 = 4.0;

/// A task or a link of a network, by identity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NetworkItem {
    /// A task.
    Task(Id),
    /// A dependency.
    Link(Id),
}

/// One thing the user did. The state holds the change already.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum NetworkEvent {
    /// Another task or link is selected, or none.
    Selected(Option<NetworkItem>),
    /// The user asked for the selected task or link, with Enter or a second press.
    Activated(NetworkItem),
    /// Another part of the network or another zoom is shown, or another page of the list.
    ViewChanged,
    /// Only the critical tasks and links are shown, or all again.
    FilterChanged(bool),
    /// The list is shown instead of the picture, or the picture again.
    ListChanged(bool),
}

/// A move of the selection by a key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Walk {
    Forward,
    Back,
    Up,
    Down,
    First,
    Last,
}

/// A press that may become a drag.
#[derive(Clone, Copy, Debug)]
struct Grab {
    at: [f32; 2],
    from: [f32; 2],
    moved: bool,
    /// Whether the view was still shown by itself, for a gesture that is given up.
    fitting: bool,
}

/// What a [`NetworkView`](super::NetworkView) shows and where the user is in it.
#[derive(Clone, Debug)]
pub struct NetworkState {
    pub(super) key: String,
    plan: Plan,
    zone: Zone,
    schedule: Vec<Scheduled>,
    /// For each task the positions of the dependencies that leave it.
    leaving: Vec<Vec<usize>>,
    critical: Critical,
    all: Network,
    /// The critical part, while only that is shown.
    part: Option<Network>,
    selected: Option<NetworkItem>,
    /// Whether a selected link was reached from its second task, whose other links are then the
    /// ones beside it.
    by_target: bool,
    zoom: usize,
    /// Whether the view still chooses zoom and place itself: until the user zooms or pans, or
    /// selects something out of view.
    fitting: bool,
    /// The point of the network at the left top of the view.
    pub(super) offset: [f32; 2],
    pub(super) size: [f32; 2],
    /// The height of a row of the design layer, from which the boxes follow.
    pub(super) unit: f32,
    listed: bool,
    pub(super) page: usize,
    grab: Option<Grab>,
    /// What two fingers have zoomed since the last level.
    pinch: PinchSteps,
    /// The line of buttons.
    pub(super) tools: Fold,
    /// What the user is changing.
    pub(super) edit: NetworkEdit,
}

impl NetworkState {
    /// The time zone that the view shows times in.
    #[cfg(feature = "file-export")]
    pub(super) fn own_zone(&self) -> &Zone {
        &self.zone
    }

    /// The state of the view under the element key `key`, which shows `plan` in the time zone
    /// `zone`.
    ///
    /// # Errors
    ///
    /// [`ModelError::LimitExceeded`] for a plan beyond the limits of [`Network::new`].
    pub fn new(key: impl Into<String>, plan: Plan, zone: Zone) -> Result<NetworkState, ModelError> {
        Ok(NetworkState {
            key: key.into(),
            schedule: plan.schedule(&zone),
            leaving: leaving(&plan),
            all: Network::new(&plan)?,
            plan,
            zone,
            critical: Critical::default(),
            part: None,
            selected: None,
            by_target: false,
            zoom: FULL,
            fitting: true,
            offset: [0.0, 0.0],
            size: [0.0, 0.0],
            unit: 0.0,
            listed: false,
            tools: Fold::default(),
            edit: NetworkEdit::default(),
            page: 0,
            grab: None,
            pinch: PinchSteps::default(),
        })
    }

    /// Shows another plan. Marks and a selection that the plan no longer has are dropped.
    ///
    /// # Errors
    ///
    /// As for [`NetworkState::new`]; the state keeps what it showed then.
    pub fn set_plan(&mut self, plan: Plan) -> Result<(), ModelError> {
        self.all = Network::new(&plan)?;
        let next = self.edit.next.as_ref();
        let fresh = next.is_some_and(|id| self.plan.task(id).is_none());
        self.schedule = plan.schedule(&self.zone);
        self.leaving = leaving(&plan);
        let was = std::mem::replace(&mut self.plan, plan);
        let (tasks, links) = known(&self.plan);
        self.critical.tasks.retain(|id| tasks.contains(id));
        self.critical.links.retain(|id| links.contains(id));
        self.selected = self.selected.take().filter(|item| match item {
            NetworkItem::Task(id) => self.plan.task(id).is_some(),
            NetworkItem::Link(id) => links.contains(id),
        });
        self.edit.reconcile(&was, &self.plan);
        self.keep_new_apart();
        self.filter(self.part.is_some());
        let next = self.edit.next.clone();
        if let Some(next) = next.filter(|id| tasks.contains(id)) {
            // A new task that the plan has now, or the one beside what is gone.
            if fresh || self.selected.is_none() {
                self.edit.next = None;
                self.go_to(&next);
            }
        }
        Ok(())
    }

    /// Takes which tasks and links the host holds to be critical.
    ///
    /// # Errors
    ///
    /// [`ModelError::UnknownId`] for an identity that the plan does not have; nothing changes then.
    pub fn set_critical(&mut self, critical: Critical) -> Result<(), ModelError> {
        let (tasks, links) = known(&self.plan);
        let unknown = critical.tasks.iter().find(|id| !tasks.contains(id));
        let unknown = unknown.or_else(|| critical.links.iter().find(|id| !links.contains(id)));
        if let Some(id) = unknown {
            return Err(ModelError::UnknownId { id: id.clone() });
        }
        self.critical = critical;
        self.filter(self.part.is_some());
        Ok(())
    }

    /// The plan.
    pub fn plan(&self) -> &Plan {
        &self.plan
    }

    /// The tasks and links marked as critical.
    pub fn critical(&self) -> &Critical {
        &self.critical
    }

    /// The selected task.
    pub fn current(&self) -> Option<&Id> {
        match &self.selected {
            Some(NetworkItem::Task(id)) => Some(id),
            _ => None,
        }
    }

    /// The selected task or link.
    pub fn selected(&self) -> Option<&NetworkItem> {
        self.selected.as_ref()
    }

    /// Selects a task with a box, or a dependency, and shows it; `None` clears the selection.
    /// Returns `false`, and changes nothing, for an identity without a box or line.
    pub fn select(&mut self, item: Option<NetworkItem>) -> bool {
        let known = match &item {
            None => true,
            Some(NetworkItem::Task(id)) => self
                .plan
                .position(id)
                .and_then(|t| self.all.node_of(t))
                .is_some(),
            Some(NetworkItem::Link(id)) => self.plan.dependencies().iter().any(|d| d.id() == id),
        };
        if known {
            self.selected = item;
            self.by_target = false;
            self.reveal();
        }
        known
    }

    /// Selects a task and shows its box. Returns `false` for a task without one.
    pub fn go_to(&mut self, task: &Id) -> bool {
        self.select(Some(NetworkItem::Task(task.clone())))
    }

    /// The zoom: 1 is full size.
    pub fn zoom(&self) -> f32 {
        ZOOMS[self.zoom]
    }

    /// Whether only the critical tasks and links are shown.
    pub fn critical_only(&self) -> bool {
        self.part.is_some()
    }

    /// Whether the list is shown instead of the picture.
    pub fn listed(&self) -> bool {
        self.listed
    }

    pub(super) fn net(&self) -> &Network {
        self.part.as_ref().unwrap_or(&self.all)
    }

    pub(super) fn zone(&self) -> &Zone {
        &self.zone
    }

    pub(super) fn schedule(&self) -> &[Scheduled] {
        &self.schedule
    }

    /// The positions of the dependencies that leave a task.
    pub(super) fn leaving(&self, task: usize) -> &[usize] {
        self.leaving.get(task).map_or(&[], Vec::as_slice)
    }

    pub(super) fn has_critical(&self) -> bool {
        !self.critical.tasks.is_empty() || !self.critical.links.is_empty()
    }

    /// The sizes of boxes and gaps at the zoom.
    pub(super) fn frame(&self) -> NetworkFrame {
        let (zoom, unit) = (self.zoom(), self.unit);
        NetworkFrame {
            node: [NODE * zoom, 2.0 * unit * zoom],
            gap: [3.5 * unit * zoom, unit * zoom],
            line: LINE * zoom,
        }
    }

    /// The node or link of the shown network that is selected.
    pub(super) fn selected_step(&self) -> Option<NetworkStep> {
        let net = self.net();
        match self.selected.as_ref()? {
            NetworkItem::Task(id) => {
                let task = self.plan.position(id)?;
                net.node_of(task).map(NetworkStep::Node)
            }
            NetworkItem::Link(id) => {
                let dependencies = self.plan.dependencies();
                let at = net
                    .links()
                    .iter()
                    .position(|l| dependencies[l.dependency].id() == id)?;
                Some(NetworkStep::Link(at))
            }
        }
    }

    pub(super) fn item_of(&self, step: NetworkStep) -> NetworkItem {
        let net = self.net();
        match step {
            NetworkStep::Node(n) => {
                NetworkItem::Task(self.plan.tasks()[net.nodes()[n].task].id().clone())
            }
            NetworkStep::Link(l) => {
                let at = net.links()[l].dependency;
                NetworkItem::Link(self.plan.dependencies()[at].id().clone())
            }
        }
    }

    /// Selects the box or line there and shows it. Returns it where the selection changed.
    pub(super) fn pick(&mut self, step: NetworkStep, by_target: bool) -> Option<NetworkItem> {
        let item = self.item_of(step);
        self.by_target = by_target;
        let changed = self.selected.as_ref() != Some(&item);
        self.selected = Some(item.clone());
        self.reveal();
        changed.then_some(item)
    }

    /// Where a key takes the selection, and from which side a link is then reached.
    pub(super) fn walk(&self, walk: Walk) -> Option<(NetworkStep, bool)> {
        let net = self.net();
        let nodes = net.nodes().len();
        let Some(at) = self.selected_step() else {
            return (nodes > 0).then_some((NetworkStep::Node(0), false));
        };
        let node = |n| Some((NetworkStep::Node(n), false));
        match (walk, at) {
            (Walk::First, _) => node(0),
            (Walk::Last, _) => node(nodes.checked_sub(1)?),
            (Walk::Forward, NetworkStep::Node(n)) => {
                let link = *net.outgoing(n).first()?;
                Some((NetworkStep::Link(link), false))
            }
            (Walk::Back, NetworkStep::Node(n)) => {
                let link = *net.incoming(n).first()?;
                Some((NetworkStep::Link(link), true))
            }
            (Walk::Forward, NetworkStep::Link(l)) => node(net.links()[l].to),
            (Walk::Back, NetworkStep::Link(l)) => node(net.links()[l].from),
            (Walk::Up | Walk::Down, NetworkStep::Node(n)) => {
                let column = net.layer(net.nodes()[n].layer);
                let to = if walk == Walk::Up {
                    n.checked_sub(1)?
                } else {
                    n + 1
                };
                column
                    .contains(&to)
                    .then_some((NetworkStep::Node(to), false))
            }
            (Walk::Up | Walk::Down, NetworkStep::Link(l)) => {
                let link = &net.links()[l];
                let beside = if self.by_target {
                    net.incoming(link.to)
                } else {
                    net.outgoing(link.from)
                };
                let here = beside.iter().position(|&other| other == l)?;
                let to = if walk == Walk::Up {
                    here.checked_sub(1)?
                } else {
                    here + 1
                };
                Some((NetworkStep::Link(*beside.get(to)?), self.by_target))
            }
        }
    }

    /// The critical task or link after the selected one, or before it; round at the ends.
    pub(super) fn next_critical(&self, forward: bool) -> Option<NetworkStep> {
        let steps = self.net().critical_steps(&self.plan, &self.critical);
        let here = self
            .selected_step()
            .and_then(|at| steps.iter().position(|&s| s == at));
        let count = steps.len();
        let to = match (here, forward) {
            (_, _) if count == 0 => return None,
            (Some(i), true) => (i + 1) % count,
            (Some(i), false) => (i + count - 1) % count,
            (None, true) => 0,
            (None, false) => count - 1,
        };
        steps.get(to).copied()
    }

    /// Shows only the critical part, or all. Returns whether that changed.
    pub(super) fn filter(&mut self, only: bool) -> bool {
        let before = self.part.is_some();
        // The part of a network within the limits is within them too.
        self.part = (only && self.has_critical())
            .then(|| Network::critical_only(&self.plan, &self.critical).ok())
            .flatten();
        self.page = 0;
        self.open_fitted();
        self.clamp();
        if before != self.part.is_some() {
            self.reveal();
        }
        before != self.part.is_some()
    }

    pub(super) fn set_listed(&mut self, listed: bool) -> bool {
        let changed = listed != self.listed;
        self.listed = listed;
        self.page = 0;
        changed
    }

    /// The part of the network in the middle of the view stays there.
    fn zoom_at(&mut self, to: usize) -> bool {
        self.zoom_around(to, self.size.map(|s| s / 2.0))
    }

    /// The part of the network at `at` in the view stays there.
    fn zoom_around(&mut self, to: usize, at: [f32; 2]) -> bool {
        if to == self.zoom {
            return false;
        }
        self.fitting = false;
        let ratio = ZOOMS[to] / self.zoom();
        self.zoom = to;
        self.offset = [0, 1].map(|i| (self.offset[i] + at[i]) * ratio - at[i]);
        self.clamp();
        true
    }

    /// Zooms one level nearer (`by` 1) or farther (-1). Returns whether it changed.
    pub(super) fn zoom_by(&mut self, by: isize) -> bool {
        let last = ZOOMS.len() - 1;
        self.zoom_at(self.zoom.saturating_add_signed(by).min(last))
    }

    /// Zooms with two fingers at `at`, whose distance grew by `factor`. Returns whether the
    /// level changed.
    pub(super) fn zoom_about(&mut self, at: [f32; 2], factor: f32) -> bool {
        let last = ZOOMS.len() - 1;
        let by = self.pinch.steps(factor);
        self.zoom_around(self.zoom.saturating_add_signed(by).min(last), at)
    }

    /// The nearest level up to full size at which the whole network is in the view, but none
    /// farther than `farthest`.
    fn level_of_whole(&self, farthest: usize) -> usize {
        let size = self.net().size(&self.frame()).map(|s| s / self.zoom());
        let fits = |&level: &usize| (0..2).all(|i| size[i] * ZOOMS[level] <= self.size[i]);
        (farthest..=FULL).rev().find(fits).unwrap_or(farthest)
    }

    /// Shows the start of the network as near as it fits, while the user has not moved the view.
    fn open_fitted(&mut self) {
        if self.fitting && self.size[0] > 0.0 {
            self.zoom = self.level_of_whole(TITLED);
            self.offset = [0.0, 0.0];
        }
    }

    /// Shows the whole network, at most at full size, also where the boxes then lose their text.
    /// Returns whether something changed. Before the view has been laid out it does nothing; a new
    /// view shows its network fitted by itself. Emits no event.
    pub fn fit(&mut self) -> bool {
        if self.size[0] <= 0.0 {
            return false;
        }
        self.fitting = false;
        let before = (self.zoom, self.offset);
        self.zoom = self.level_of_whole(0);
        self.offset = [0.0, 0.0];
        before != (self.zoom, self.offset)
    }

    /// Keeps the offset where there is something to see.
    fn clamp(&mut self) {
        let size = self.net().size(&self.frame());
        self.offset = [0, 1].map(|i| {
            let most = (size[i] - self.size[i]).max(0.0);
            self.offset[i].clamp(0.0, most)
        });
    }

    /// Moves the view by points. Returns whether it moved.
    pub(super) fn pan(&mut self, by: [f32; 2]) -> bool {
        let before = self.offset;
        self.offset = [self.offset[0] + by[0], self.offset[1] + by[1]];
        self.clamp();
        let moved = before != self.offset;
        self.fitting &= !moved;
        moved
    }

    /// A press that may become a drag.
    pub(super) fn grab(&mut self, at: [f32; 2]) {
        self.grab = Some(Grab {
            at,
            from: self.offset,
            moved: false,
            fitting: self.fitting,
        });
    }

    pub(super) fn drag(&mut self, to: [f32; 2]) {
        let Some(mut grab) = self.grab else { return };
        let by = [grab.at[0] - to[0], grab.at[1] - to[1]];
        grab.moved |= by[0].abs().max(by[1].abs()) > SLOP;
        if grab.moved {
            self.offset = [grab.from[0] + by[0], grab.from[1] + by[1]];
            self.clamp();
            self.fitting &= self.offset == grab.from;
        }
        self.grab = Some(grab);
    }

    /// Ends a gesture: `Some(true)` for a drag that moved the view, `Some(false)` for a press,
    /// `None` without a gesture.
    pub(super) fn release(&mut self) -> Option<bool> {
        let grab = self.grab.take()?;
        if grab.moved && grab.from != self.offset {
            return Some(true);
        }
        (!grab.moved).then_some(false)
    }

    /// Gives up a gesture and puts the view back.
    pub(super) fn cancel(&mut self) {
        if let Some(grab) = self.grab.take() {
            self.offset = grab.from;
            self.fitting = grab.fitting;
        }
    }

    /// Takes the room of the picture; a selection made before the first layout is shown now.
    pub(super) fn resize(&mut self, size: [f32; 2], unit: f32) {
        let first = self.size[0] <= 0.0;
        self.size = size;
        self.unit = unit;
        self.open_fitted();
        self.clamp();
        if first {
            self.reveal();
        }
    }

    /// Scrolls so that the selected box, or the first box of a selected link, is shown.
    fn reveal(&mut self) {
        let Some(step) = self.selected_step() else {
            return;
        };
        let net = self.net();
        let node = match step {
            NetworkStep::Node(n) => n,
            NetworkStep::Link(l) if self.by_target => net.links()[l].from,
            NetworkStep::Link(l) => net.links()[l].to,
        };
        self.reveal_node(node);
    }

    /// Scrolls so that the box of a task is shown.
    pub(super) fn show_task(&mut self, task: &Id) {
        let position = self.plan.position(task);
        if let Some(node) = position.and_then(|task| self.net().node_of(task)) {
            self.reveal_node(node);
        }
    }

    fn reveal_node(&mut self, node: usize) {
        if self.size[0] <= 0.0 {
            return;
        }
        let net = self.net();
        let frame = self.frame();
        let [x, y, w, h] = net.rect(node, &frame);
        let (start, extent) = ([x, y], [w, h]);
        let before = self.offset;
        for i in 0..2 {
            let margin = frame.gap[i] / 2.0;
            if start[i] - margin < self.offset[i] {
                self.offset[i] = start[i] - margin;
            } else if start[i] + extent[i] + margin > self.offset[i] + self.size[i] {
                self.offset[i] = start[i] + extent[i] + margin - self.size[i];
            }
        }
        self.clamp();
        self.fitting &= before == self.offset;
    }

    /// The box or line at a point of the view.
    pub(super) fn hit(&self, at: [f32; 2], near: f32) -> Option<NetworkStep> {
        let (net, frame) = (self.net(), self.frame());
        let point = [at[0] + self.offset[0], at[1] + self.offset[1]];
        let (layers, rows) = self.shown();
        for node in net.nodes_in(layers.clone(), rows) {
            let [x, y, w, h] = net.rect(node, &frame);
            if point[0] >= x && point[0] <= x + w && point[1] >= y && point[1] <= y + h {
                return Some(NetworkStep::Node(node));
            }
        }
        let links = net.links_in(layers).into_iter();
        let found = links
            .map(|l| (distance(&net.route(l, &frame), point), l))
            .filter(|&(d, _)| d <= near)
            .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))?;
        Some(NetworkStep::Link(found.1))
    }

    /// The layers and rows that reach into the view.
    pub(super) fn shown(&self) -> (std::ops::Range<usize>, std::ops::Range<usize>) {
        let end = [0, 1].map(|i| self.offset[i] + self.size[i]);
        self.net().within(self.offset, end, &self.frame())
    }
}

/// The distance of a point from a line of straight parts.
fn distance(line: &[[f32; 2]], [x, y]: [f32; 2]) -> f32 {
    let parts = line.windows(2).map(|p| {
        let (a, b) = (p[0], p[1]);
        // The parts run along an axis, so the nearest point is found on each axis alone.
        let nx = x.clamp(a[0].min(b[0]), a[0].max(b[0]));
        let ny = y.clamp(a[1].min(b[1]), a[1].max(b[1]));
        (x - nx).hypot(y - ny)
    });
    parts.fold(f32::INFINITY, f32::min)
}

fn leaving(plan: &Plan) -> Vec<Vec<usize>> {
    let mut out = vec![Vec::new(); plan.tasks().len()];
    for (at, &[from, _]) in plan.links().iter().enumerate() {
        out[from].push(at);
    }
    out
}

/// The identities of the tasks and of the dependencies of a plan.
fn known(plan: &Plan) -> (std::collections::HashSet<Id>, std::collections::HashSet<Id>) {
    (
        plan.tasks().iter().map(|t| t.id().clone()).collect(),
        plan.dependencies().iter().map(|d| d.id().clone()).collect(),
    )
}
