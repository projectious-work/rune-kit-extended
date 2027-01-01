//! Tasks that come, go and stand elsewhere in the tree (`gantt-editing`, `GED-070` to `GED-085`):
//! a new title is written in the row, a drag of a row shows where it would be dropped, and the
//! other actions are proposed at once.

use std::collections::BTreeSet;

use rune::{KeyEvent, LiveRegion, Phase, TextEdit, Tx};

use super::edit::{Action, Draft, Refusal};
use super::link::Link;
use super::state::{GanttEvent, GanttState, Zoom};
use super::words;
use crate::model::base::Id;
use crate::model::base::effort::Room;
use crate::model::plan::{Branch, Kind, Plan, PlanChange, Task, TreePlace};
use crate::model::time::{DAY_MS, Date};
use crate::view::messages::fill;
use crate::view::render::Pull;

/// How far a pointer moves before a press of a row is a drag.
const SLOP: f32 = 4.0;
/// The share of a row, at its top and its bottom, that means the place between two rows.
const BETWEEN: f64 = 0.25;
/// The most letters of a title.
pub(super) const MOST_TITLE: usize = 500;

/// A task that is not in the plan of the host yet.
#[derive(Clone, Debug)]
pub(super) struct NewTask {
    place: TreePlace,
    start: Date,
    /// The day after the last one; the first one for a milestone.
    end: Date,
    /// The task that was current before.
    from: Option<Id>,
}

impl NewTask {
    fn branch(&self, id: &Id, title: &str) -> Branch {
        let task = if self.start == self.end {
            Task::milestone(id.clone(), title, self.start)
        } else {
            Task::days(id.clone(), title, self.start, self.end)
        };
        Branch::new(task, self.place.clone())
    }
}

/// A title that is being written in the row of its task.
#[derive(Clone, Debug)]
pub(super) struct Naming {
    pub(super) task: Id,
    pub(super) before: String,
    /// What the field showed at first: of a title that takes too long only its beginning.
    pub(super) shown: String,
    pub(super) edit: TextEdit,
    pub(super) new: Option<NewTask>,
}

impl Naming {
    /// The change that the title stands for; `None` for the same title and for none.
    pub(super) fn change(&self) -> Option<PlanChange> {
        // Also one that could not be written here, with more letters or other spaces.
        if self.new.is_none() && self.edit.text == self.shown {
            return None;
        }
        let title = self.edit.text.split_whitespace();
        let title = title.collect::<Vec<_>>().join(" ");
        let title: String = title.chars().take(MOST_TITLE).collect();
        if title.is_empty() {
            return None;
        }
        match &self.new {
            Some(new) => Some(PlanChange::Add(Box::new(new.branch(&self.task, &title)))),
            None if title == self.before => None,
            None => Some(PlanChange::Rename {
                task: self.task.clone(),
                before: self.before.clone(),
                after: title,
            }),
        }
    }

    /// The task as it stands in the plan while its title is written; `None` for one that is there.
    pub(super) fn branch(&self) -> Option<Branch> {
        Some(self.new.as_ref()?.branch(&self.task, ""))
    }
}

/// Where a row would be dropped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Aim {
    /// Above this row, at this depth of the tree.
    Above { row: usize, depth: usize },
    /// As the last part of the task in this row.
    Into(usize),
}

/// A row that a pointer holds.
#[derive(Clone, Debug)]
pub(super) struct Carried {
    pub(super) task: Id,
    pub(super) to: Option<TreePlace>,
    pub(super) aim: Option<Aim>,
    /// The pointer, from the left and the top of the shown rows.
    pub(super) at: [f32; 2],
}

/// A press of a row that may become a drag.
#[derive(Clone, Debug)]
pub(super) struct RowGrab {
    task: Id,
    moved: bool,
}

/// The day of a time on the axis.
fn day(ms: i64) -> Option<Date> {
    Date::from_day_number(ms.div_euclid(DAY_MS))
}

impl GanttState {
    /// Why nothing can be created or arranged now.
    fn no_tree(&self) -> Option<Refusal> {
        (!self.groups().is_empty()).then_some(Refusal::NoTree)
    }

    /// How many days a new task gets: a column of the zoom level.
    fn new_days(&self) -> i64 {
        match self.zoom() {
            Zoom::Day => 1,
            Zoom::Week => 7,
            Zoom::Month => 28,
            Zoom::Quarter => 91,
        }
    }

    /// The place right below the row of a task: before its first shown part, else behind it.
    fn place_below(&self, plan: &Plan, task: &Id) -> Option<TreePlace> {
        let at = plan.position(task)?;
        match plan.children_of(at).first() {
            Some(&first) if !self.is_folded(task) => Some(TreePlace {
                parent: Some(task.clone()),
                before: Some(plan.tasks()[first].id().clone()),
            }),
            _ => plan.place_of(task),
        }
    }

    /// Where a new task starts: behind the current task, or with the summary that it becomes a part
    /// of; else today, else what is shown.
    fn new_start(&self, today: Option<Date>) -> Option<Date> {
        let at = self.current().and_then(|id| self.drawn().position(id));
        let shown = at.and_then(|at| self.schedule().get(at));
        let near = shown.and_then(|shown| {
            let span = shown.span?;
            match shown.kind {
                Kind::Summary => day(span.start_ms),
                _ => day(span.end_ms.saturating_add(DAY_MS - 1)),
            }
        });
        near.or(today).or_else(|| day(self.left() as i64))
    }

    /// An identity that neither the plan nor an open proposal has.
    fn new_id(&self) -> Id {
        let taken = |id: &Id| {
            let open = self.proposals().iter();
            self.plan().position(id).is_some()
                || self.drawn().position(id).is_some()
                || open.flat_map(|p| p.change.tasks()).any(|t| t == id)
        };
        let first = self.plan().tasks().len() + 1;
        (first..)
            .map(|number| Id::new(format!("task-{number}")))
            .find(|id| !taken(id))
            .unwrap_or_else(|| Id::new("task"))
    }

    /// Gives the task that is being named another identity where the plan has its own by now, so that
    /// what is written stays when somebody else creates a task too.
    pub(super) fn keep_new_apart(&mut self) {
        let taken = self.naming().filter(|naming| naming.new.is_some());
        let taken = taken.filter(|naming| self.plan().task(&naming.task).is_some());
        let Some(old) = taken.map(|naming| naming.task.clone()) else {
            return;
        };
        let id = self.new_id();
        if self.current.as_ref() == Some(&old) {
            self.current = Some(id.clone());
        }
        if let Some(Draft::Name(naming)) = &mut self.draft {
            naming.task = id;
        }
    }

    /// Starts to create a task right below the current one, or as the last one without one.
    fn name_new(&mut self, milestone: bool, today: Option<Date>) -> Result<(), Refusal> {
        if let Some(refusal) = self.no_tree() {
            return Err(refusal);
        }
        let place = match self.current() {
            None => TreePlace::default(),
            Some(task) => self
                .place_below(self.plan(), task)
                // Only a task that waits to be created is shown and not in the plan.
                .ok_or_else(|| Refusal::Waiting(task.clone()))?,
        };
        let Some(start) = self.new_start(today) else {
            return Ok(());
        };
        let days = if milestone { 0 } else { self.new_days() };
        let end = Date::from_day_number(start.day_number() + days).unwrap_or(start);
        let task = self.new_id();
        self.draft = Some(Draft::Name(Box::new(Naming {
            task: task.clone(),
            before: String::new(),
            shown: String::new(),
            edit: TextEdit::new(""),
            new: Some(NewTask {
                place,
                start,
                end,
                from: self.current().cloned(),
            }),
        })));
        self.redraw();
        self.go_to(&task);
        Ok(())
    }

    /// Whether this task or a part of it may not change, and why.
    fn branch_refuses(&self, task: &Id, locked: &BTreeSet<Id>) -> Option<Refusal> {
        let branch = self.plan().branch_of(task)?;
        branch.tasks.iter().find_map(|part| {
            let id = part.id();
            if self.waiting(id) {
                Some(Refusal::Waiting(id.clone()))
            } else {
                let held = locked.contains(id);
                held.then(|| Refusal::Locked(id.clone()))
            }
        })
    }

    /// The change to another place, if the task may stand there.
    pub(super) fn placed(
        &self,
        task: &Id,
        to: &TreePlace,
        locked: &BTreeSet<Id>,
    ) -> Result<Option<PlanChange>, Refusal> {
        if let Some(refusal) = self
            .refuses(Action::Arrange, task, locked)
            .or_else(|| self.no_tree())
        {
            return Err(refusal);
        }
        if let Some(parent) = to.parent.as_ref().filter(|p| self.waiting(p)) {
            return Err(Refusal::Waiting(parent.clone()));
        }
        if !self.plan().can_place(task, to) {
            return Ok(None);
        }
        Ok(self.plan().place_of(task).map(|before| PlanChange::Place {
            task: task.clone(),
            before,
            after: to.clone(),
        }))
    }

    /// What a button or a key proposes at once.
    fn arranged(
        &self,
        action: Action,
        task: &Id,
        locked: &BTreeSet<Id>,
    ) -> Result<Option<PlanChange>, Refusal> {
        if let Some(refusal) = self.refuses(action, task, locked) {
            return Err(refusal);
        }
        let plan = self.plan();
        let to = match action {
            Action::Delete => {
                if let Some(refusal) = self.branch_refuses(task, locked) {
                    return Err(refusal);
                }
                let branch = plan.branch_of(task);
                return Ok(branch.map(|branch| PlanChange::Remove(Box::new(branch))));
            }
            Action::Deeper => plan.place_deeper(task),
            Action::Higher => plan.place_higher(task),
            Action::Earlier => plan.place_earlier(task),
            Action::Later => plan.place_later(task),
            _ => return Ok(None),
        };
        if let Some(refusal) = self.no_tree() {
            return Err(refusal);
        }
        let to = to.ok_or_else(|| Refusal::NoPlace(task.clone()))?;
        self.placed(task, &to, locked)
    }

    /// The row to go to when the current task and its parts go: the next one, else the one before.
    fn row_beside(&self, gone: &[&Id]) -> Option<usize> {
        let row = self.current_row()?;
        let id = |row: usize| self.drawn().tasks()[self.rows()[row]].id();
        let next = (row + 1..self.rows().len()).find(|&row| !gone.contains(&id(row)));
        next.or_else(|| row.checked_sub(1))
    }

    /// The place at a height of the shown rows, for a task that is held there.
    fn aim(&self, task: &Id, y: f32) -> Option<(TreePlace, Aim)> {
        let height = self.top() + f64::from(y / self.row);
        let height = height.max(0.0);
        let row = height as usize;
        let plan = self.drawn();
        let Some(&at) = self.rows().get(row) else {
            let row = self.rows().len();
            return Some((TreePlace::default(), Aim::Above { row, depth: 0 }));
        };
        let over = plan.tasks()[at].id();
        let within = height.fract();
        let depth = plan.depth_of(at);
        let (mut place, aim) = if within < BETWEEN {
            let place = TreePlace {
                parent: plan.parent_of(at).map(|p| plan.tasks()[p].id().clone()),
                before: Some(over.clone()),
            };
            (place, Aim::Above { row, depth })
        } else if within > 1.0 - BETWEEN {
            let place = self.place_below(plan, over)?;
            let depth = depth + usize::from(place.parent.as_ref() == Some(over));
            let row = row + 1;
            (place, Aim::Above { row, depth })
        } else {
            let place = TreePlace {
                parent: Some(over.clone()),
                before: None,
            };
            (place, Aim::Into(row))
        };
        if place.before.as_ref() == Some(task) {
            place = plan.place_of(task)?;
        }
        Some((place, aim))
    }

    /// Follows the pointer that holds a row.
    fn carry_to(&mut self, at: [f32; 2]) {
        let Some(Draft::Carry(carried)) = &self.draft else {
            return;
        };
        let task = carried.task.clone();
        let found = self.aim(&task, at[1]);
        let found = found.filter(|(place, _)| self.plan().can_place(&task, place));
        let (to, aim) = found.unzip();
        if let Some(Draft::Carry(carried)) = &mut self.draft {
            *carried = Carried { task, to, aim, at };
        }
    }

    /// The row that a pointer holds, once it moved.
    pub(super) fn carried(&self) -> Option<&Carried> {
        match &self.draft {
            Some(Draft::Carry(carried)) => Some(carried),
            _ => None,
        }
    }

    /// The row that a pointer has pressed.
    pub(super) fn held_row(&self) -> Option<usize> {
        let at = self.drawn().position(&self.row_grab.as_ref()?.task)?;
        self.row_of().get(at).copied().flatten()
    }

    /// The title that is being written.
    pub(super) fn naming(&self) -> Option<&Naming> {
        match &self.draft {
            Some(Draft::Name(naming)) => Some(naming),
            _ => None,
        }
    }

    /// The task that was current before the one that is not created after all.
    pub(super) fn forget_new(&mut self, naming: Naming) {
        if let Some(new) = naming.new {
            self.current = new.from;
            self.redraw();
        }
    }
}

impl<S: 'static> Link<S> {
    /// The key of the field for a title.
    pub(super) fn field_of(&self, state: &GanttState) -> String {
        format!("{}/title", state.key)
    }

    /// Starts one of the actions of the tree. The preview is cleared already.
    pub(super) fn arrange(&self, s: &mut S, action: Action, tx: &mut Tx) {
        let (locked, today) = (self.locked.clone(), self.today);
        let done = match action {
            Action::New | Action::NewMilestone => {
                let milestone = action == Action::NewMilestone;
                let done = self.moving(s, tx, |state| state.name_new(milestone, today));
                done.map(|()| true)
            }
            Action::Rename => self.state(s).rename(&locked),
            _ => {
                let state = self.state(s);
                let Some(task) = state.current().cloned() else {
                    return;
                };
                match state.arranged(action, &task, &locked) {
                    Ok(Some(change)) => return self.arrange_now(s, change, tx),
                    Ok(None) => return,
                    Err(refusal) => Err(refusal),
                }
            }
        };
        match done {
            Ok(true) => {
                tx.focus(self.field_of((self.get)(s)), true);
                self.say(s, &self.messages.gantt_mode, tx);
            }
            Ok(false) => {}
            Err(refusal) => self.refuse(s, refusal),
        }
    }

    fn arrange_now(&self, s: &mut S, change: PlanChange, tx: &mut Tx) {
        if let PlanChange::Remove(branch) = &change {
            let gone: Vec<&Id> = branch.tasks.iter().map(Task::id).collect();
            let state = self.state(s);
            let row = state.row_beside(&gone);
            if let Some(row) = row
                && state.select(row)
                && let Some(id) = state.current().cloned()
            {
                self.send(s, GanttEvent::CurrentChanged(id), tx);
            }
        }
        self.propose(s, change, tx);
    }

    /// Proposes a change, says so and reports it.
    pub(super) fn propose(&self, s: &mut S, change: PlanChange, tx: &mut Tx) {
        // What goes into a folded task would be out of sight.
        if let PlanChange::Place { after, .. } = &change
            && let Some(parent) = &after.parent
            && (self.get)(s).is_folded(parent)
        {
            self.fold(s, parent, false, tx);
        }
        let state = self.state(s);
        let said = words::told(state, &change, &self.text(&self.messages));
        let proposal = state.propose(change);
        if let Some(value) = said {
            let text = fill(&self.messages.gantt_proposed, &[("value", &value)]);
            tx.announce(text, LiveRegion::Polite);
        }
        self.send(s, GanttEvent::Proposed(proposal), tx);
    }

    /// Keeps the title that is being written, because the user goes on elsewhere.
    pub(super) fn settle_title(&self, s: &mut S, tx: &mut Tx) {
        if (self.get)(s).naming().is_some() {
            self.apply(s, tx);
        }
    }

    /// The keys that arrange the current task: Alt and Shift with an arrow.
    pub(super) fn arrange_key(&self, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
        use rune::Key;
        let mods = event.mods;
        if !self.editable || !self.structured || !(mods.alt && mods.shift) {
            return false;
        }
        if mods.cmd || mods.ctrl || (self.get)(s).draft.is_some() {
            return false;
        }
        let action = match event.key {
            Key::Left => Action::Higher,
            Key::Right => Action::Deeper,
            Key::Up => Action::Earlier,
            Key::Down => Action::Later,
            _ => return false,
        };
        self.begin(s, action, tx);
        true
    }

    /// A drag of a row of the tree.
    pub(super) fn carry(&self, s: &mut S, task: &Id, pull: Pull, tx: &mut Tx) {
        match pull.phase {
            Phase::Down => {
                self.state(s).row_grab = Some(RowGrab {
                    task: task.clone(),
                    moved: false,
                });
            }
            Phase::Move => self.pull_row(s, pull, tx),
            Phase::Up => {
                let Some(grab) = self.state(s).row_grab.take() else {
                    return;
                };
                if !grab.moved || self.state(s).carried().is_none() {
                    return;
                }
                if pull.cancelled {
                    self.cancel(s, tx);
                } else {
                    self.apply(s, tx);
                }
            }
        }
    }

    fn pull_row(&self, s: &mut S, pull: Pull, tx: &mut Tx) {
        let state = self.state(s);
        let Some(grab) = &mut state.row_grab else {
            return;
        };
        let task = grab.task.clone();
        if !grab.moved {
            if pull.by.iter().all(|by| by.abs() <= SLOP) {
                return;
            }
            grab.moved = true;
            self.settle_title(s, tx);
            let state = self.state(s);
            state.cancel_draft();
            state.notice = None;
            let refusal = state.refuses(Action::Arrange, &task, &self.locked);
            if let Some(refusal) = refusal.or_else(|| state.no_tree()) {
                state.row_grab = None;
                return self.refuse(s, refusal);
            }
            let row = state.shown().position(|id| *id == task);
            state.draft = Some(Draft::Carry(Carried {
                task: task.clone(),
                to: None,
                aim: None,
                at: [pull.at[0], 0.0],
            }));
            if row.is_some_and(|row| state.select(row)) {
                self.send(s, GanttEvent::CurrentChanged(task.clone()), tx);
            }
        }
        // The drag is told from the row that it began on, which moves with the rows.
        let state = self.state(s);
        let place = |state: &GanttState| {
            let at = state.drawn().position(&task)?;
            let row = state.row_of().get(at).copied().flatten()?;
            let top = (row as f64 - state.top()) as f32 * state.row;
            Some([pull.at[0], top + pull.at[1]])
        };
        let Some(at) = place(state) else {
            state.cancel_draft();
            return;
        };
        let height = state.size()[1];
        let turn = if at[1] < 0.0 {
            -0.5
        } else if at[1] > height {
            0.5
        } else {
            0.0
        };
        if turn != 0.0 {
            self.moving(s, tx, |state| {
                state.scroll_to(state.left(), state.top() + turn)
            });
        }
        let state = self.state(s);
        let at = [at[0], at[1].clamp(0.0, height.max(1.0) - 1.0)];
        state.carry_to(at);
    }
}

impl GanttState {
    /// Starts to write another title of the current task. `false` without one.
    fn rename(&mut self, locked: &BTreeSet<Id>) -> Result<bool, Refusal> {
        let Some(task) = self.current().cloned() else {
            return Ok(false);
        };
        if let Some(refusal) = self.refuses(Action::Rename, &task, locked) {
            return Err(refusal);
        }
        let title = self.plan().task(&task).map_or("", |t| t.title()).to_owned();
        let shown = Room::new().text(title.clone());
        let mut edit = TextEdit::new(shown.clone());
        // Writing replaces the title; an arrow keeps it.
        edit.set_selection(0, shown.len());
        self.draft = Some(Draft::Name(Box::new(Naming {
            task,
            before: title,
            shown,
            edit,
            new: None,
        })));
        Ok(true)
    }
}
