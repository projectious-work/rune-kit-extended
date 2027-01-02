//! The critical path of a plan and the slack of its tasks (`critical-path`): a pass forward and a
//! pass back over a graph in working time. Nothing is rescheduled and the plan is not changed.
//!
//! A task without children is one node with a fixed length. A summary task has two nodes without
//! length: a gate for its start, which the tasks below it wait for, and one for its finish, which
//! waits for them. So every rule is the same edge, and both passes are linear.

use std::collections::BTreeSet;

use super::axis::Axis;
use super::{DependencyKind, Kind, Plan, Scheduled};
use crate::model::base::{Id, ModelError};
use crate::model::plot::Span;
use crate::model::time::{DAY_MS, Date, WorkCalendar, Zone};

/// Which tasks and dependencies the host marks as critical. The library calculates none of them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Critical {
    /// The identities of the tasks.
    pub tasks: BTreeSet<Id>,
    /// The identities of the dependencies.
    pub links: BTreeSet<Id>,
}

const MINUTE_MS: i64 = 60_000;
/// The early time of a gate that waits for nothing.
const NEVER: i64 = i64::MIN / 4;

/// What the host says about how to count (`CRP-010`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SlackRules {
    /// Which days are worked.
    pub calendar: WorkCalendar,
    /// No work that is left is done before the start of this day; `None` takes the dates of the
    /// plan as they are and does not count progress below 100 %.
    pub as_of: Option<Date>,
    /// A task with at most this many minutes of working time as slack is nearly critical; 0 for
    /// none.
    pub near_minutes: u32,
}

/// How close a task is to delaying the end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlackLevel {
    /// Without slack: a delay moves the end.
    Critical,
    /// Within the threshold of the host.
    NearlyCritical,
    /// With more slack than that.
    Slack,
    /// Done: it cannot delay anything more.
    Finished,
}

/// The times and slack of one task. Spans are wall-clock milliseconds of the zone, the end
/// excluded, as [`Scheduled::span`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TaskSlack {
    /// When it can start and finish at the earliest.
    pub early: Span,
    /// When it must start and finish at the latest so that the end does not move.
    pub late: Span,
    /// The working time by which it can be late without moving the end, in minutes; `None` when
    /// finished.
    pub total_minutes: Option<i64>,
    /// The working time by which it can be late without moving any other task or the end; `None`
    /// when finished and for a summary.
    pub free_minutes: Option<i64>,
    /// What that means.
    pub level: SlackLevel,
}

/// What [`Plan::critical_path`] found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CriticalPath {
    tasks: Vec<Option<TaskSlack>>,
    end_ms: Option<i64>,
    critical_links: Vec<Id>,
    contradicted: Vec<Id>,
    ignored: Vec<Id>,
}

impl CriticalPath {
    /// One entry for each task, in the order of [`Plan::tasks`]; `None` for a task without a
    /// time.
    pub fn tasks(&self) -> &[Option<TaskSlack>] {
        &self.tasks
    }

    /// The excluded end of the plan: the latest of the earliest finishes, in wall-clock
    /// milliseconds; `None` for a plan without a time.
    pub fn end_ms(&self) -> Option<i64> {
        self.end_ms
    }

    /// The dependencies that hold critical tasks together, in the order of the plan.
    pub fn critical_links(&self) -> &[Id] {
        &self.critical_links
    }

    /// The dependencies that the dates of the plan do not keep, in the order of the plan.
    pub fn contradicted(&self) -> &[Id] {
        &self.contradicted
    }

    /// The dependencies that the calculation does not take into account, in the order of the
    /// plan (`CRP-031`).
    pub fn ignored(&self) -> &[Id] {
        &self.ignored
    }

    /// The marks for a view of the same plan: the critical tasks without children, the tasks at
    /// the ends of critical links, and those links. With `near`, the nearly critical tasks too.
    pub fn marks(&self, plan: &Plan, near: bool) -> Critical {
        let mut marks = Critical::default();
        for (at, task) in plan.tasks().iter().enumerate() {
            let level = self.tasks.get(at).copied().flatten().map(|s| s.level);
            let wanted = level == Some(SlackLevel::Critical)
                || (near && level == Some(SlackLevel::NearlyCritical));
            if wanted && plan.children_of(at).is_empty() {
                marks.tasks.insert(task.id().clone());
            }
        }
        marks.links = self.critical_links.iter().cloned().collect();
        for (dependency, &ends) in plan.dependencies().iter().zip(plan.links()) {
            if marks.links.contains(dependency.id()) {
                let ids = ends.map(|end| plan.tasks()[end].id().clone());
                marks.tasks.extend(ids);
            }
        }
        marks
    }
}

/// Which end of a node an edge is tied to.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Start,
    Finish,
}

/// The `to` side of the second node is at least `lag` after the `from` side of the first.
#[derive(Clone, Copy)]
struct Edge {
    nodes: [usize; 2],
    from: Side,
    to: Side,
    lag: i64,
    /// Both tasks are told in days, so that whole days of the lag are working days.
    days: bool,
    dependency: Option<usize>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    /// A summary gate.
    Gate,
    /// Has a time and may move as a whole.
    Open,
    /// Its start is a fact; what is left of it may move.
    Started,
    /// Both ends are facts.
    Finished,
    /// The finish of a summary whose parts are all done: it has a time, but nothing moves it.
    Done,
    /// Not part of the calculation.
    Absent,
}

/// One node in working time.
#[derive(Clone, Copy)]
struct Node {
    state: State,
    /// Told in days: it starts and ends at midnight.
    whole_days: bool,
    /// The earliest start before any dependency.
    floor: i64,
    /// Its working time; of a task of days, that of the days it has in the plan.
    length: i64,
    /// Of a task of days without children, how many working days it takes, wherever it stands.
    days: Option<i64>,
    early: [i64; 2],
    late: [i64; 2],
    free: i64,
}

impl Node {
    fn of(state: State) -> Node {
        Node {
            state,
            whole_days: false,
            floor: NEVER,
            length: 0,
            days: None,
            early: [NEVER; 2],
            late: [0; 2],
            free: 0,
        }
    }

    fn up(&self, axis: &Axis, at: i64) -> i64 {
        if self.whole_days { axis.day_up(at) } else { at }
    }

    fn down(&self, axis: &Axis, at: i64) -> i64 {
        if self.whole_days {
            axis.day_down(at)
        } else {
            at
        }
    }

    /// When it finishes if it starts at `start`.
    fn finish_after(&self, axis: &Axis, start: i64) -> i64 {
        match self.days {
            Some(days) => axis.days_on(start, days),
            None => start.saturating_add(self.length),
        }
    }

    /// When it starts if it finishes at `finish`.
    fn start_before(&self, axis: &Axis, finish: i64) -> i64 {
        match self.days {
            Some(days) => axis.days_on(finish, -days),
            None => finish.saturating_sub(self.length),
        }
    }

    /// Whether an edge tied to this side can still move the node.
    fn moves(&self, side: Side) -> bool {
        match self.state {
            State::Gate | State::Open => true,
            State::Started => side == Side::Finish,
            State::Finished | State::Done | State::Absent => false,
        }
    }

    fn total(&self) -> i64 {
        self.late[1].saturating_sub(self.early[1])
    }
}

/// The position `lag` milliseconds of working time after `at`. Between tasks of days a day of
/// lag is a working day, however many hours it has.
fn later(axis: &Axis, at: i64, lag: i64, days: bool) -> i64 {
    if days {
        let whole = axis.days_on(at, lag / DAY_MS);
        whole.saturating_add(lag % DAY_MS)
    } else {
        at.saturating_add(lag)
    }
}

fn side(at: [i64; 2], side: Side) -> i64 {
    match side {
        Side::Start => at[0],
        Side::Finish => at[1],
    }
}

/// The node of a task with a time and no children.
fn leaf(shown: Scheduled, span: Span, axis: &Axis, as_of: Option<i64>) -> Node {
    let [start, end] = [span.start_ms, span.end_ms].map(|at| axis.working(at));
    let mut node = Node {
        whole_days: !shown.timed,
        floor: start,
        length: end - start,
        ..Node::of(State::Open)
    };
    node.days = node.whole_days.then(|| axis.days_between(start, end));
    if shown.progress >= 1.0 {
        node.state = State::Finished;
        node.early = [start, end];
        return node;
    }
    if let Some(as_of) = as_of {
        if shown.progress > 0.0 && node.length > 0 {
            node.state = State::Started;
            // Rounded to milliseconds first, so that 40 % of five days are two days.
            let open = 1.0 - shown.progress;
            if let Some(days) = node.days {
                let left = ((days * DAY_MS) as f64 * open).round() as i64;
                node.days = Some((left + DAY_MS - 1) / DAY_MS);
            } else {
                node.length = (node.length as f64 * open).round() as i64;
            }
            node.early = [start, node.finish_after(axis, start.max(as_of))];
        } else {
            node.floor = start.max(as_of);
        }
    }
    node
}

struct Graph {
    /// For the task at `i`: node `2 i` is the task or its start gate, `2 i + 1` its finish gate.
    nodes: Vec<Node>,
    edges: Vec<Edge>,
    out: Vec<Vec<usize>>,
    into: Vec<Vec<usize>>,
}

impl Graph {
    fn add(&mut self, edge: Edge) {
        let at = self.edges.len();
        self.out[edge.nodes[0]].push(at);
        self.into[edge.nodes[1]].push(at);
        self.edges.push(edge);
    }

    /// The node at which the finish of a task is.
    fn last(plan: &Plan, task: usize) -> usize {
        2 * task + usize::from(!plan.children_of(task).is_empty())
    }

    fn new(plan: &Plan, shown: &[Scheduled], axis: &Axis, as_of: Option<i64>) -> Graph {
        let count = 2 * plan.tasks().len();
        let mut graph = Graph {
            nodes: vec![Node::of(State::Absent); count],
            edges: Vec::new(),
            out: vec![Vec::new(); count],
            into: vec![Vec::new(); count],
        };
        for (task, &shown) in shown.iter().enumerate() {
            if shown.kind == Kind::Summary && shown.span.is_some() {
                graph.nodes[2 * task] = Node::of(State::Gate);
                graph.nodes[2 * task + 1] = Node {
                    whole_days: true,
                    ..Node::of(State::Gate)
                };
            } else if let Some(span) = shown.span {
                graph.nodes[2 * task] = leaf(shown, span, axis, as_of);
            }
        }
        // Backwards through a depth-first order, every child comes before its parent.
        for &task in plan.order().iter().rev() {
            let Some(parent) = plan.parent_of(task) else {
                continue;
            };
            let last = Graph::last(plan, task);
            if graph.nodes[2 * task].state == State::Absent {
                continue;
            }
            // A summary of tasks of days only finishes at midnight, as they do.
            let days = graph.nodes[last].whole_days;
            graph.nodes[2 * parent + 1].whole_days &= days;
            for (nodes, at) in [
                ([2 * parent, 2 * task], Side::Start),
                ([last, 2 * parent + 1], Side::Finish),
            ] {
                graph.add(Edge {
                    nodes,
                    from: at,
                    to: at,
                    lag: 0,
                    days: false,
                    dependency: None,
                });
            }
        }
        graph.close(plan);
        graph
    }

    /// Fixes the gates of summaries below which nothing can move: the start gate if no part can
    /// move as a whole, so that it does not limit what comes before it, and the finish gate if
    /// all parts are done, so that nothing from it is critical.
    fn close(&mut self, plan: &Plan) {
        let mut can: Vec<[bool; 2]> = (0..plan.tasks().len())
            .map(|task| {
                let state = self.nodes[2 * task].state;
                [state == State::Open, state == State::Started]
            })
            .collect();
        // Backwards through a depth-first order, every child comes before its parent.
        for &task in plan.order().iter().rev() {
            let [open, started] = can[task];
            if self.nodes[2 * task].state == State::Gate {
                if !open {
                    self.nodes[2 * task].state = State::Finished;
                }
                if !(open || started) {
                    self.nodes[2 * task + 1].state = State::Done;
                }
            }
            if let Some(parent) = plan.parent_of(task) {
                can[parent] = [can[parent][0] || open, can[parent][1] || started];
            }
        }
    }

    /// Adds the dependencies; returns the positions of those that are not taken (`CRP-031`).
    fn link(&mut self, plan: &Plan, shown: &[Scheduled]) -> Vec<usize> {
        let ranges = ranges(plan);
        let inside =
            |a: usize, b: usize| ranges[b][0] <= ranges[a][0] && ranges[a][0] < ranges[b][1];
        let mut ignored = Vec::new();
        for (at, (dependency, &[from, to])) in
            plan.dependencies().iter().zip(plan.links()).enumerate()
        {
            let (first, second) = match dependency.dependency_kind() {
                DependencyKind::FinishToStart => (Side::Finish, Side::Start),
                DependencyKind::StartToStart => (Side::Start, Side::Start),
                DependencyKind::FinishToFinish => (Side::Finish, Side::Finish),
                DependencyKind::StartToFinish => (Side::Start, Side::Finish),
            };
            let summary = |task: usize| !plan.children_of(task).is_empty();
            let absent = |task: usize| self.nodes[2 * task].state == State::Absent;
            if absent(from)
                || absent(to)
                || (from != to && (inside(from, to) || inside(to, from)))
                || (summary(from) && first == Side::Start)
                || (summary(to) && second == Side::Finish)
            {
                ignored.push(at);
                continue;
            }
            self.add(Edge {
                nodes: [Graph::last(plan, from), 2 * to],
                from: first,
                to: second,
                lag: dependency.lag() * MINUTE_MS,
                days: in_days(shown, from, to),
                dependency: Some(at),
            });
        }
        ignored
    }

    /// The nodes so that each comes after all that it waits for.
    fn order(&self, plan: &Plan) -> Result<Vec<usize>, ModelError> {
        let mut waiting: Vec<usize> = self.into.iter().map(Vec::len).collect();
        let mut order: Vec<usize> = (0..self.nodes.len()).filter(|&n| waiting[n] == 0).collect();
        let mut next = 0;
        while let Some(&node) = order.get(next) {
            next += 1;
            for &edge in &self.out[node] {
                let to = self.edges[edge].nodes[1];
                waiting[to] -= 1;
                if waiting[to] == 0 {
                    order.push(to);
                }
            }
        }
        if order.len() < self.nodes.len() {
            return Err(ModelError::DependencyCycle {
                ids: self.cycle(plan, &waiting),
            });
        }
        Ok(order)
    }

    /// The tasks of one cycle among the nodes that still wait, in its direction.
    fn cycle(&self, plan: &Plan, waiting: &[usize]) -> Vec<Id> {
        let mut seen = vec![None; self.nodes.len()];
        let mut path = Vec::new();
        // Every node that waits has a predecessor that waits, so walking back ends in a cycle.
        let mut at = waiting.iter().position(|&w| w > 0);
        while let Some(node) = at {
            if let Some(from) = seen[node] {
                path.drain(..from);
                break;
            }
            seen[node] = Some(path.len());
            path.push(node);
            at = self.into[node]
                .iter()
                .map(|&e| self.edges[e].nodes[0])
                .find(|&n| waiting[n] > 0);
        }
        path.reverse();
        let mut tasks: Vec<usize> = path.iter().map(|&n| n / 2).collect();
        tasks.dedup();
        if tasks.len() > 1 && tasks.first() == tasks.last() {
            tasks.pop();
        }
        tasks
            .iter()
            .map(|&t| plan.tasks()[t].id().clone())
            .collect()
    }

    fn forward(&mut self, order: &[usize], axis: &Axis) {
        for &at in order {
            let mut node = self.nodes[at];
            if matches!(node.state, State::Finished | State::Absent) {
                continue;
            }
            let (mut start, mut finish) = (node.floor, node.early[1]);
            for &edge in &self.into[at] {
                let edge = self.edges[edge];
                let from = side(self.nodes[edge.nodes[0]].early, edge.from);
                let bound = later(axis, from, edge.lag, edge.days);
                match edge.to {
                    Side::Start => start = start.max(bound),
                    Side::Finish => {
                        start = start.max(node.start_before(axis, bound));
                        finish = finish.max(bound);
                    }
                }
            }
            node.early = if node.state == State::Started {
                [node.early[0], node.up(axis, finish)]
            } else {
                let start = node.up(axis, start);
                [start, node.finish_after(axis, start)]
            };
            self.nodes[at] = node;
        }
    }

    fn backward(&mut self, order: &[usize], end: i64, axis: &Axis) {
        for &at in order.iter().rev() {
            let mut node = self.nodes[at];
            if matches!(node.state, State::Finished | State::Absent) {
                node.late = node.early;
                self.nodes[at] = node;
                continue;
            }
            let mut finish = end;
            let mut free = end.saturating_sub(node.early[1]);
            for &edge in &self.out[at] {
                let edge = self.edges[edge];
                let to = self.nodes[edge.nodes[1]];
                if !node.moves(edge.from) || !to.moves(edge.to) {
                    continue;
                }
                let limit = later(axis, side(to.late, edge.to), -edge.lag, edge.days);
                finish = finish.min(match edge.from {
                    Side::Start => node.finish_after(axis, limit),
                    Side::Finish => limit,
                });
                let behind = if to.state == State::Gate { to.free } else { 0 };
                free = free.min(self.gap(&edge, axis).saturating_add(behind));
            }
            let finish = node.down(axis, finish);
            node.late = match node.state {
                State::Started => [node.early[0], finish],
                _ => [node.start_before(axis, finish), finish],
            };
            let free_to = node.early[1].saturating_add(free);
            node.free = node.down(axis, free_to).saturating_sub(node.early[1]);
            self.nodes[at] = node;
        }
    }

    /// The room that an edge leaves in the earliest times.
    fn gap(&self, edge: &Edge, axis: &Axis) -> i64 {
        let [from, to] = edge.nodes.map(|n| self.nodes[n]);
        let bound = later(axis, side(from.early, edge.from), edge.lag, edge.days);
        side(to.early, edge.to).saturating_sub(bound)
    }

    /// Whether the edge of a dependency joins two critical nodes without room between them.
    fn drives(&self, edge: &Edge, axis: &Axis) -> bool {
        let [from, to] = edge.nodes.map(|n| self.nodes[n]);
        from.moves(edge.from) && to.moves(edge.to) && from.total() == 0 && to.total() == 0 && {
            let gap = self.gap(edge, axis);
            let bound = later(axis, side(from.early, edge.from), edge.lag, edge.days);
            // Of a first task of days, less than a working day of room is none.
            if from.whole_days {
                gap >= 0 && bound.saturating_add(gap) < axis.days_on(bound, 1)
            } else {
                gap == 0
            }
        }
    }
}

/// Whether a lag between these two tasks counts whole days as working days.
fn in_days(shown: &[Scheduled], from: usize, to: usize) -> bool {
    !shown[from].timed && !shown[to].timed
}

/// For each task its place in the depth-first order and the place after its last descendant.
fn ranges(plan: &Plan) -> Vec<[usize; 2]> {
    let mut ranges = vec![[0, 0]; plan.tasks().len()];
    for (place, &task) in plan.order().iter().enumerate() {
        ranges[task] = [place, place + 1];
    }
    for &task in plan.order().iter().rev() {
        if let Some(parent) = plan.parent_of(task) {
            ranges[parent][1] = ranges[parent][1].max(ranges[task][1]);
        }
    }
    ranges
}

fn level(total: Option<i64>, near_minutes: u32) -> SlackLevel {
    match total {
        None => SlackLevel::Finished,
        Some(total) if total <= 0 => SlackLevel::Critical,
        Some(total) if total <= i64::from(near_minutes) => SlackLevel::NearlyCritical,
        Some(_) => SlackLevel::Slack,
    }
}

/// The span of two points of working time on the wall clock; one point if they are the same.
/// With `days`, the whole days between them.
fn wall(axis: &Axis, [start, finish]: [i64; 2], days: bool) -> Result<Span, ModelError> {
    if days {
        let [start_ms, end_ms] = axis.day_span([start, finish])?;
        return Ok(Span { start_ms, end_ms });
    }
    let start_ms = axis.start_of(start)?;
    let end_ms = if finish > start {
        axis.finish_of(finish)?
    } else {
        start_ms
    };
    Ok(Span { start_ms, end_ms })
}

/// The entry of a task without children.
fn entry(node: Node, given: Span, axis: &Axis, near: u32) -> Result<TaskSlack, ModelError> {
    if node.state == State::Finished {
        return Ok(TaskSlack {
            early: given,
            late: given,
            total_minutes: None,
            free_minutes: None,
            level: SlackLevel::Finished,
        });
    }
    let mut early = wall(axis, node.early, node.whole_days)?;
    let mut late = wall(axis, node.late, node.whole_days)?;
    if node.state == State::Started {
        // The start is the given one, also where it is not a working time.
        early.start_ms = given.start_ms;
        late.start_ms = given.start_ms;
        early.end_ms = early.end_ms.max(given.start_ms);
        late.end_ms = late.end_ms.max(given.start_ms);
    }
    let total = node.total() / MINUTE_MS;
    Ok(TaskSlack {
        early,
        late,
        total_minutes: Some(total),
        free_minutes: Some(node.free / MINUTE_MS),
        level: level(Some(total), near),
    })
}

/// What a summary says of its parts: the outer times and the least slack.
fn merge(into: Option<TaskSlack>, part: TaskSlack, near: u32) -> TaskSlack {
    let Some(sum) = into else {
        return TaskSlack {
            free_minutes: None,
            ..part
        };
    };
    let outer = |a: Span, b: Span| Span {
        start_ms: a.start_ms.min(b.start_ms),
        end_ms: a.end_ms.max(b.end_ms),
    };
    let total = match (sum.total_minutes, part.total_minutes) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    };
    TaskSlack {
        early: outer(sum.early, part.early),
        late: outer(sum.late, part.late),
        total_minutes: total,
        free_minutes: None,
        level: level(total, near),
    }
}

fn entries(
    plan: &Plan,
    shown: &[Scheduled],
    graph: &Graph,
    axis: &Axis,
    near: u32,
) -> Result<Vec<Option<TaskSlack>>, ModelError> {
    let mut out: Vec<Option<TaskSlack>> = vec![None; plan.tasks().len()];
    // Backwards through a depth-first order, every child comes before its parent.
    for &task in plan.order().iter().rev() {
        if plan.children_of(task).is_empty() {
            let span = shown[task].span;
            out[task] = span
                .map(|span| entry(graph.nodes[2 * task], span, axis, near))
                .transpose()?;
        }
        if let (Some(parent), Some(part)) = (plan.parent_of(task), out[task]) {
            out[parent] = Some(merge(out[parent], part, near));
        }
    }
    Ok(out)
}

/// The dependencies that the dates of the plan do not keep, in working time.
fn contradicted(plan: &Plan, shown: &[Scheduled], axis: &Axis) -> Vec<Id> {
    let broken = plan.dependencies().iter().zip(plan.links());
    broken
        .filter_map(|(dependency, &[from, to])| {
            let (first, second) = (shown[from].span?, shown[to].span?);
            let (bound, value) = match dependency.dependency_kind() {
                DependencyKind::FinishToStart => (first.end_ms, second.start_ms),
                DependencyKind::StartToStart => (first.start_ms, second.start_ms),
                DependencyKind::FinishToFinish => (first.end_ms, second.end_ms),
                DependencyKind::StartToFinish => (first.start_ms, second.end_ms),
            };
            let lag = dependency.lag() * MINUTE_MS;
            let least = later(axis, axis.working(bound), lag, in_days(shown, from, to));
            (axis.working(value) < least).then(|| dependency.id().clone())
        })
        .collect()
}

impl Plan {
    /// The earliest and latest times, the slack and the critical tasks and links of the plan, as
    /// the dates of its tasks and its dependencies give them under `rules`. The plan stays as it
    /// is. The time grows linearly with tasks plus dependencies.
    ///
    /// # Errors
    ///
    /// [`ModelError::InvalidDomain`] for a calendar that never works,
    /// [`ModelError::DependencyCycle`] for dependencies that make a cycle through summary tasks,
    /// and [`ModelError::Overflow`] for a time beyond the calendar.
    pub fn critical_path(
        &self,
        zone: &Zone,
        rules: &SlackRules,
    ) -> Result<CriticalPath, ModelError> {
        let axis = Axis::new(&rules.calendar)?;
        let shown = self.schedule(zone);
        let as_of = rules.as_of.map(|d| axis.working(d.day_number() * DAY_MS));
        let mut graph = Graph::new(self, &shown, &axis, as_of);
        let ignored = graph.link(self, &shown);
        let order = graph.order(self)?;
        graph.forward(&order, &axis);
        let leaves = (0..self.tasks().len()).map(|t| &graph.nodes[2 * t]);
        let end = leaves
            .filter(|n| !matches!(n.state, State::Gate | State::Absent))
            .map(|n| n.early[1])
            .max();
        graph.backward(&order, end.unwrap_or(0), &axis);
        let tasks = entries(self, &shown, &graph, &axis, rules.near_minutes)?;
        let id = |at: usize| self.dependencies()[at].id().clone();
        let driving = graph.edges.iter().filter(|e| graph.drives(e, &axis));
        let mut critical: Vec<usize> = driving.filter_map(|e| e.dependency).collect();
        critical.sort_unstable();
        Ok(CriticalPath {
            end_ms: tasks.iter().flatten().map(|t| t.early.end_ms).max(),
            tasks,
            critical_links: critical.into_iter().map(id).collect(),
            contradicted: contradicted(self, &shown, &axis),
            ignored: ignored.into_iter().map(id).collect(),
        })
    }
}
