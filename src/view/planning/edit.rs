//! The action that the user is doing and the proposals the host has not answered: transient and
//! pending state of editing (`GED-021` to `GED-033`, `RKA-065`).

use std::collections::BTreeSet;

use super::arranging::{Carried, Naming};
use super::detailing::Detail;
use super::state::{GanttState, Zoom};
use super::words::title;
use crate::model::base::{Applied, Id};
use crate::model::plan::{Dependency, DependencyKind, Kind, Part, Plan, PlanChange, Timing};
use crate::model::time::{DAY_MS, Zone};

const HOUR_MS: i64 = 3_600_000;
/// The share of a task by which its progress changes.
pub(super) const PROGRESS_STEPS: f64 = 20.0;

/// A change that the user asks for. The host answers it on the state of the view that it came from,
/// as with [`GanttState::accept`] and [`GanttState::reject`]; the view draws the host's plan all
/// along.
///
/// The identity of a new task is free in the plan that the view shows. Where several people create
/// tasks at the same time, two of them may propose the same one, so the host gives its own.
#[derive(Clone, Debug, PartialEq)]
pub struct PlanProposal {
    /// Names this proposal in the answer.
    pub number: u64,
    /// The change, with the old and the new value.
    pub change: PlanChange,
    /// The dependencies that the new values contradict. Nothing is rescheduled.
    pub contradicts: Vec<Id>,
    /// The tasks that are later than their deadline or break their constraint with the new values:
    /// the changed one and those above it. No task moves because of it.
    pub breaks: Vec<Id>,
}

impl PlanProposal {
    /// The proposal of a change to `plan`, with what it contradicts.
    pub(super) fn new(number: u64, change: PlanChange, plan: &Plan, zone: &Zone) -> PlanProposal {
        PlanProposal {
            number,
            contradicts: plan.contradicted(zone, &change),
            breaks: plan.broken_by(zone, &change),
            change,
        }
    }
}

/// What the user can start on the current task.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Action {
    Move,
    Start,
    End,
    Progress,
    Link,
    Unlink,
    Split,
    Join,
    Deadline,
    Constraint,
    New,
    NewMilestone,
    Rename,
    Delete,
    Deeper,
    Higher,
    Earlier,
    Later,
    /// Any other place in the tree, by a drag.
    Arrange,
}

impl Action {
    /// Whether it changes which tasks there are, their titles or their tree.
    pub(super) fn of_tree(self) -> bool {
        matches!(
            self,
            Action::New
                | Action::NewMilestone
                | Action::Rename
                | Action::Delete
                | Action::Deeper
                | Action::Higher
                | Action::Earlier
                | Action::Later
                | Action::Arrange
        )
    }
}

/// The preview of an action that is not finished.
#[derive(Clone, Debug)]
pub(super) enum Draft {
    Time {
        task: Id,
        part: Part,
        before: Timing,
        /// Wall-clock milliseconds that the part moved.
        delta: i64,
    },
    Progress {
        task: Id,
        before: f64,
        value: f64,
    },
    Link {
        from: Id,
        to: Option<Id>,
        kind: DependencyKind,
        /// Where a pointer holds the free end.
        tip: Option<[f32; 2]>,
    },
    Unlink {
        choices: Vec<Dependency>,
        at: usize,
    },
    /// A detail of a task: a pause, its deadline or its constraint.
    Detail(Detail),
    /// A title, of a new task or of one that is there.
    Name(Box<Naming>),
    /// A row that a pointer holds.
    Carry(Carried),
}

/// A press that may become a drag of a grip.
#[derive(Clone, Debug)]
pub(super) struct Grab {
    pub(super) press: [f32; 2],
    /// The wall-clock time under the pointer at the press.
    pub(super) ms: f64,
    pub(super) moved: bool,
    /// Why the drag changes nothing, said when it moves.
    pub(super) refused: Option<Refusal>,
}

/// Why an action is not possible.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Refusal {
    Summary(Id),
    Milestone(Id),
    Locked(Id),
    Waiting(Id),
    Undated(Id),
    Cycle(Vec<Id>),
    Myself,
    Twice(Id, Id),
    NoLinks(Id),
    /// A heading of the view, which the plan does not have.
    Group(Id),
    /// A task with too little work for one more pause.
    Short(Id),
    /// A task with as many pauses as one may have.
    ManyPauses(Id),
    NoPauses(Id),
    /// A task that is the first or last one, or on the top level.
    NoPlace(Id),
    /// A task that no resource works on, and one that every resource works on.
    NoWork(Id),
    AllWork(Id),
    /// Tasks shown by groups, whose tree is not that of the plan.
    NoTree,
}

/// A message that stays until dismissed or until the next action.
#[derive(Clone, Debug)]
pub(super) enum Notice {
    /// The task, unless it was never created, its title and the reason of the host.
    Rejected {
        task: Option<Id>,
        title: String,
        reason: String,
    },
    Refused(Refusal),
}

/// Why no dependency may go from one task to another: the second would change, and a proposal about
/// one of them is open.
fn free(
    proposals: &[PlanProposal],
    from: &Id,
    to: &Id,
    locked: &BTreeSet<Id>,
) -> Result<(), Refusal> {
    if locked.contains(to) {
        return Err(Refusal::Locked(to.clone()));
    }
    let waits = |task: &&Id| {
        let mut open = proposals.iter();
        open.any(|p| p.change.tasks().contains(task))
    };
    match [from, to].into_iter().find(waits) {
        Some(task) => Err(Refusal::Waiting(task.clone())),
        None => Ok(()),
    }
}

/// A new dependency, with an identity that neither the plan nor an open proposal has.
pub(super) fn link_between(
    plan: &Plan,
    proposals: &[PlanProposal],
    (from, to, kind): (&Id, &Id, DependencyKind),
    locked: &BTreeSet<Id>,
) -> Result<Dependency, Refusal> {
    if from == to {
        return Err(Refusal::Myself);
    }
    let proposed = proposals.iter().filter_map(|p| match &p.change {
        PlanChange::Link(d) => Some(d),
        _ => None,
    });
    let all = plan.dependencies().iter().chain(proposed.clone());
    let same = |d: &Dependency| d.from() == from && d.to() == to && d.dependency_kind() == kind;
    if all.clone().any(same) {
        return Err(Refusal::Twice(from.clone(), to.clone()));
    }
    // Open proposals count too: the host may accept all of them.
    let extra: Vec<(Id, Id)> = proposed
        .map(|d| (d.from().clone(), d.to().clone()))
        .collect();
    if let Some(cycle) = plan.cycle_with(&extra, from, to) {
        return Err(Refusal::Cycle(cycle));
    }
    free(proposals, from, to, locked)?;
    let name = format!("{from}-{to}");
    let mut id = Id::new(name.clone());
    let mut number = 1;
    while all.clone().any(|d| *d.id() == id) {
        number += 1;
        id = Id::new(format!("{name}-{number}"));
    }
    Ok(Dependency::new(id, from.clone(), to.clone()).kind(kind))
}

impl GanttState {
    /// The proposals that the host has not answered, the oldest first.
    pub fn proposals(&self) -> &[PlanProposal] {
        &self.proposals
    }

    /// Ends the pending state of a proposal that the host took over. The host sets the new plan
    /// with [`GanttState::set_plan`].
    pub fn accept(&mut self, number: u64) -> Applied {
        match self.take_proposal(number) {
            Some(_) => Applied::Accepted,
            None => Applied::Stale,
        }
    }

    /// Ends the pending state of a proposal that the host refused, and shows `reason` with it.
    pub fn reject(&mut self, number: u64, reason: impl Into<String>) -> Applied {
        let Some(proposal) = self.take_proposal(number) else {
            return Applied::Stale;
        };
        // The dependent end of a dependency, else the task.
        let (task, title) = match &proposal.change {
            PlanChange::Add(branch) => (None, branch.root().map(|t| t.title().to_owned())),
            PlanChange::Remove(branch) => (
                branch.root().map(|t| t.id().clone()),
                branch.root().map(|t| t.title().to_owned()),
            ),
            change => {
                let task = change.tasks().last().map(|&id| id.clone());
                let title = task.as_ref().map(|id| title(self, id).to_owned());
                (task, title)
            }
        };
        if let Some(title) = title {
            self.notice = Some(Notice::Rejected {
                task,
                title,
                reason: reason.into(),
            });
        }
        if matches!(proposal.change, PlanChange::Add(_)) {
            // The row goes; the one that takes its place is current, so that keys go on there.
            let row = self.current_row();
            self.redraw();
            if let Some(row) = row.filter(|_| self.current().is_none()) {
                self.select(row.min(self.rows().len().saturating_sub(1)));
            }
        }
        Applied::Accepted
    }

    fn take_proposal(&mut self, number: u64) -> Option<PlanProposal> {
        let at = self.proposals.iter().position(|p| p.number == number)?;
        Some(self.proposals.remove(at))
    }

    /// Whether a proposal about this task is open.
    pub(super) fn waiting(&self, task: &Id) -> bool {
        let mut open = self.proposals.iter();
        open.any(|p| p.change.tasks().contains(&task))
    }

    /// The step in which the times of a task change.
    pub(super) fn step_ms(&self, timing: Timing) -> i64 {
        match timing {
            Timing::Times { .. } if self.zoom() == Zoom::Day => HOUR_MS,
            _ => DAY_MS,
        }
    }

    /// The width of a column of the zoom level.
    fn column_ms(&self) -> i64 {
        let days = match self.zoom() {
            Zoom::Day => 1,
            Zoom::Week => 7,
            Zoom::Month => 28,
            Zoom::Quarter => 91,
        };
        days * DAY_MS
    }

    /// Why `action` cannot be done on `task`.
    pub(super) fn refuses(
        &self,
        action: Action,
        task: &Id,
        locked: &BTreeSet<Id>,
    ) -> Option<Refusal> {
        let at = self.drawn().position(task)?;
        let kind = self.schedule().get(at)?.kind;
        let id = task.clone();
        // Also a task that is shown and not in the plan yet.
        if self.waiting(task) {
            return Some(Refusal::Waiting(id));
        }
        if self.plan().position(task).is_none() {
            return Some(Refusal::Group(id));
        }
        if action.of_tree() {
            return locked.contains(task).then_some(Refusal::Locked(id));
        }
        // A deadline or a constraint may belong to a summary or an undated task too.
        let dated = matches!(action, Action::Deadline | Action::Constraint);
        let changes = !matches!(action, Action::Link | Action::Unlink);
        if !changes {
            return None;
        }
        match kind {
            Kind::Summary if !dated => Some(Refusal::Summary(id)),
            _ if locked.contains(task) => Some(Refusal::Locked(id)),
            _ if dated => None,
            Kind::Unscheduled if action != Action::Progress => Some(Refusal::Undated(id)),
            Kind::Milestone if action != Action::Move => Some(Refusal::Milestone(id)),
            _ => None,
        }
    }

    /// Starts an action on a task, without a change yet.
    pub(super) fn draft_for(
        &self,
        action: Action,
        task: &Id,
        locked: &BTreeSet<Id>,
    ) -> Result<Draft, Refusal> {
        if let Some(refusal) = self.refuses(action, task, locked) {
            return Err(refusal);
        }
        let id = task.clone();
        let found = self.plan().task(task);
        let undated = || Refusal::Undated(id.clone());
        let time = |part| {
            let before = found.and_then(|t| t.timing()).ok_or_else(undated)?;
            Ok(Draft::Time {
                task: id.clone(),
                part,
                before,
                delta: 0,
            })
        };
        match action {
            Action::Move => time(Part::Move),
            Action::Start => time(Part::Start),
            Action::End => time(Part::End),
            Action::Progress => {
                let done = found.map_or(0.0, |t| t.done());
                Ok(Draft::Progress {
                    task: id,
                    before: done,
                    value: done,
                })
            }
            Action::Link => Ok(Draft::Link {
                from: id,
                to: None,
                kind: DependencyKind::default(),
                tip: None,
            }),
            Action::Unlink => {
                let all = self.drawn().dependencies().iter();
                // What this task depends on comes first.
                let mut choices: Vec<Dependency> =
                    all.clone().filter(|d| d.to() == task).cloned().collect();
                choices.extend(all.filter(|d| d.from() == task).cloned());
                if choices.is_empty() {
                    return Err(Refusal::NoLinks(id));
                }
                Ok(Draft::Unlink { choices, at: 0 })
            }
            Action::Split | Action::Join | Action::Deadline | Action::Constraint => {
                self.detail_for(action, task).map(Draft::Detail)
            }
            // These have no preview that starts here.
            Action::New
            | Action::NewMilestone
            | Action::Rename
            | Action::Delete
            | Action::Deeper
            | Action::Higher
            | Action::Earlier
            | Action::Later
            | Action::Arrange => Err(Refusal::NoPlace(id)),
        }
    }

    /// The time that the previewed task would have; its old one while nothing moved.
    pub(super) fn preview(&self) -> Option<(&Id, Timing)> {
        let Some(Draft::Time {
            task,
            part,
            before,
            delta,
        }) = &self.draft
        else {
            return None;
        };
        let step = self.step_ms(*before);
        let found = self.plan().task(task)?;
        let after = found.shifted(*part, (*delta, step), self.zone());
        let after = after.unwrap_or(*before);
        Some((task, after))
    }

    /// Moves a preview of times by steps, or by columns of the zoom level. A step past a limit
    /// is not kept, so that the way back starts at once.
    pub(super) fn step(&mut self, by: i64, columns: bool) {
        let before = self.preview().map(|p| p.1);
        let column = self.column_ms();
        let Some(Draft::Time { before: timing, .. }) = &self.draft else {
            return;
        };
        let size = if columns {
            column
        } else {
            self.step_ms(*timing)
        };
        let add = by.saturating_mul(size);
        if let Some(Draft::Time { delta, .. }) = &mut self.draft {
            *delta = delta.saturating_add(add);
        }
        if self.preview().map(|p| p.1) == before
            && let Some(Draft::Time { delta, .. }) = &mut self.draft
        {
            *delta = delta.saturating_sub(add);
        }
    }

    /// The change that the draft stands for; `None` while it changes nothing.
    fn change(&self, locked: &BTreeSet<Id>) -> Result<Option<PlanChange>, Refusal> {
        Ok(match &self.draft {
            None => None,
            Some(Draft::Time { task, before, .. }) => {
                let after = self.preview().map_or(*before, |p| p.1);
                (after != *before).then(|| PlanChange::Time {
                    task: task.clone(),
                    before: *before,
                    after,
                })
            }
            Some(Draft::Progress {
                task,
                before,
                value,
            }) => ((before - value).abs() > f64::EPSILON).then(|| PlanChange::Progress {
                task: task.clone(),
                before: *before,
                after: *value,
            }),
            Some(Draft::Link {
                from,
                to: Some(to),
                kind,
                ..
            }) => Some(PlanChange::Link(link_between(
                self.plan(),
                self.proposals(),
                (from, to, *kind),
                locked,
            )?)),
            Some(Draft::Link { to: None, .. }) => None,
            Some(Draft::Detail(detail)) => detail.change(),
            Some(Draft::Name(naming)) => naming.change(),
            Some(Draft::Carry(Carried {
                task, to: Some(to), ..
            })) => self.placed(task, to, locked)?,
            Some(Draft::Carry(_)) => None,
            Some(Draft::Unlink { choices, at }) => match choices.get(*at) {
                Some(d) => {
                    free(self.proposals(), d.from(), d.to(), locked)?;
                    Some(PlanChange::Unlink(d.clone()))
                }
                None => None,
            },
        })
    }

    /// Finishes the action: clears the preview and gives the change that it stands for.
    pub(super) fn finish(&mut self, locked: &BTreeSet<Id>) -> Result<Option<PlanChange>, Refusal> {
        let change = self.change(locked);
        match &change {
            // The new task stays in the rows, now as one that waits.
            Ok(Some(PlanChange::Add(_))) => self.draft = None,
            _ => {
                self.cancel_draft();
            }
        }
        self.grab = None;
        change
    }

    /// Keeps a change as an open proposal.
    pub(super) fn propose(&mut self, change: PlanChange) -> PlanProposal {
        self.made += 1;
        let proposal = PlanProposal::new(self.made, change, self.plan(), self.zone());
        self.proposals.push(proposal.clone());
        if matches!(proposal.change, PlanChange::Add(_)) {
            self.redraw();
        }
        proposal
    }

    /// Drops the preview. Returns whether there was one.
    pub(super) fn cancel_draft(&mut self) -> bool {
        self.grab = None;
        let draft = self.draft.take();
        let had = draft.is_some();
        if let Some(Draft::Name(naming)) = draft {
            self.forget_new(*naming);
        }
        had
    }

    /// Drops what a new plan no longer holds (`GED-022`).
    pub(super) fn reconcile(&mut self) {
        self.keep_new_apart();
        let plan = self.plan();
        let has = |id: &Id| plan.task(id).is_some();
        let stands = match &self.draft {
            None => true,
            Some(Draft::Time { task, before, .. }) => {
                plan.task(task).and_then(|t| t.timing()) == Some(*before)
            }
            Some(Draft::Progress { task, before, .. }) => plan
                .task(task)
                .is_some_and(|t| t.done().to_bits() == before.to_bits()),
            Some(Draft::Link { from, to, .. }) => has(from) && to.as_ref().is_none_or(has),
            Some(Draft::Unlink { choices, .. }) => {
                choices.iter().all(|d| plan.dependencies().contains(d))
            }
            Some(Draft::Detail(detail)) => detail.stands(plan),
            Some(Draft::Name(naming)) => match naming.branch() {
                Some(new) => new.place.parent.as_ref().is_none_or(has) && !has(&naming.task),
                None => plan.task(&naming.task).map(|t| t.title()) == Some(&naming.before),
            },
            Some(Draft::Carry(carried)) => has(&carried.task),
        };
        // A task to create is not there yet; the one that it is to be part of has to be.
        let known = |p: &PlanProposal| match &p.change {
            PlanChange::Add(branch) => branch.place.parent.as_ref().is_none_or(has),
            // One to delete is gone as soon as the host has done so.
            PlanChange::Remove(_) => true,
            change => change.tasks().into_iter().all(has),
        };
        let lost: Vec<u64> = self
            .proposals
            .iter()
            .filter(|p| !known(p))
            .map(|p| p.number)
            .collect();
        let gone =
            matches!(&self.notice, Some(Notice::Rejected { task: Some(task), .. }) if !has(task));
        if !stands {
            self.cancel_draft();
        }
        self.proposals.retain(|p| !lost.contains(&p.number));
        if gone {
            self.notice = None;
        }
    }
}
