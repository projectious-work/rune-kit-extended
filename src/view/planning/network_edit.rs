//! Changing a plan in its network (`task-network`, `TNW-060` to `TNW-069`): dependencies that are drawn
//! from box to box, and tasks that come, go and get another title.

use rune::{Key, KeyEvent, LiveRegion, Phase, TextEdit, Tx};

use super::arranging::MOST_TITLE;
use super::desk::{Desk, title};
use super::edit::{Notice, PlanProposal, Refusal, link_between};
use super::network::{Ties, pick};
use super::network_state::{NetworkItem, NetworkState};
use super::staff::Asked;
use super::words;
use crate::model::base::{Applied, Id, effort};
use crate::model::plan::{Branch, Dependency, DependencyKind, NetworkStep, Plan, PlanChange, Task};
use crate::model::time::{DAY_MS, Date};
use crate::view::messages::fill;
use crate::view::patterns::Fold;
use crate::view::render::Pull;

/// How far a pointer moves before a press is a drag.
const SLOP: f32 = 4.0;
/// How many days a new task has.
const NEW_DAYS: i64 = 7;
/// How much farther a box is that stands across the direction of a key.
const ACROSS: f32 = 2.0;

pub(super) const KINDS: [DependencyKind; 4] = [
    DependencyKind::FinishToStart,
    DependencyKind::StartToStart,
    DependencyKind::FinishToFinish,
    DependencyKind::StartToFinish,
];

/// What the user is about to change.
#[derive(Clone, Debug)]
pub(super) enum NetworkDraft {
    /// A dependency from a task to another one, or to the pointer.
    Connect {
        from: Id,
        to: Option<Id>,
        kind: DependencyKind,
        /// Where a pointer is, in the room of the view.
        tip: Option<[f32; 2]>,
    },
    /// A title, of a new task or of one that is there.
    Name {
        edit: Box<TextEdit>,
        task: Id,
        new: Option<Box<Branch>>,
    },
}

/// What a network view keeps of changing its plan.
#[derive(Clone, Debug, Default)]
pub(super) struct NetworkEdit {
    pub(super) draft: Option<NetworkDraft>,
    pub(super) desk: Desk<PlanProposal>,
    /// The box that a pointer pulls, and whether it moved.
    grab: Option<(Id, bool)>,
    /// What is selected once the plan has it, or once the selected one is gone.
    pub(super) next: Option<Id>,
    /// What has room in the line of buttons.
    pub(super) tools: Fold,
}

impl NetworkEdit {
    /// Drops what no longer fits the plan of the state.
    pub(super) fn reconcile(&mut self, was: &Plan, plan: &Plan) {
        self.desk.reconcile(was, plan);
        let has = |id: &Id| plan.task(id).is_some();
        let fits = match &self.draft {
            None => true,
            Some(NetworkDraft::Connect { from, to, .. }) => {
                has(from) && to.as_ref().is_none_or(has)
            }
            Some(NetworkDraft::Name { task, new, .. }) => new.is_some() || has(task),
        };
        if !fits {
            self.draft = None;
            self.grab = None;
        }
    }
}

impl NetworkState {
    /// The proposals that the host has not answered, the oldest first.
    pub fn proposals(&self) -> &[PlanProposal] {
        self.edit.desk.proposals()
    }

    /// Ends the pending state of a proposal that the host took over. The host sets the new plan with
    /// [`NetworkState::set_plan`].
    pub fn accept(&mut self, number: u64) -> Applied {
        self.edit.desk.accept(number)
    }

    /// Ends the pending state of a proposal that the host refused, and shows `reason`.
    pub fn reject(&mut self, number: u64, reason: impl Into<String>) -> Applied {
        self.edit.next = None;
        let plan = self.plan().clone();
        self.edit.desk.reject(number, &plan, reason.into())
    }

    /// The dependency that is being drawn, once it has both ends.
    fn drawn(
        &self,
        locked: &std::collections::BTreeSet<Id>,
    ) -> Option<Result<Dependency, Refusal>> {
        let Some(NetworkDraft::Connect {
            from,
            to: Some(to),
            kind,
            ..
        }) = &self.edit.draft
        else {
            return None;
        };
        let ends = (from, to, *kind);
        Some(link_between(self.plan(), self.proposals(), ends, locked))
    }

    /// The nearest box from another one in the direction of an arrow key.
    fn beside(&self, from: &Id, key: &Key) -> Option<Id> {
        let (net, frame) = (self.net(), self.frame());
        let middle = |node: usize| {
            let [x, y, w, h] = net.rect(node, &frame);
            [x + w / 2.0, y + h / 2.0]
        };
        let own = net.node_of(self.plan().position(from)?)?;
        let [x, y] = middle(own);
        let far = |node: usize| {
            let [to_x, to_y] = middle(node);
            let (dx, dy) = (to_x - x, to_y - y);
            let (along, across) = match key {
                Key::Left => (-dx, dy),
                Key::Right => (dx, dy),
                Key::Up => (-dy, dx),
                _ => (dy, dx),
            };
            (along > 1.0).then(|| along + ACROSS * across.abs())
        };
        let nodes = (0..net.nodes().len()).filter(|&node| node != own);
        let near = nodes.filter_map(|node| Some((far(node)?, node)));
        let (_, node) = near.min_by(|a, b| a.0.total_cmp(&b.0))?;
        Some(self.plan().tasks()[net.nodes()[node].task].id().clone())
    }

    /// An identity that neither the plan nor an open proposal has.
    fn new_id(&self) -> Id {
        let taken = |id: &Id| {
            let open = self.proposals().iter();
            self.plan().task(id).is_some() || open.flat_map(Asked::tasks).any(|t| t == id)
        };
        let mut number = self.plan().tasks().len() + 1;
        loop {
            let id = Id::new(format!("task-{number}"));
            if !taken(&id) {
                return id;
            }
            number += 1;
        }
    }

    /// Keeps a title that is being typed while the plan changes: its task gets another identity
    /// where the plan has that one now, and follows the selected task where its own is gone.
    pub(super) fn keep_new_apart(&mut self) {
        let Some(NetworkDraft::Name {
            task,
            new: Some(new),
            ..
        }) = &self.edit.draft
        else {
            return;
        };
        let has = |id: &Id| self.plan().task(id).is_some();
        let around = new.place.parent.as_ref().is_none_or(has);
        if !has(task) && around && new.dependencies.iter().all(|d| has(d.from())) {
            return;
        }
        let branch = self.new_task("");
        let Some(id) = branch.root().map(|task| task.id().clone()) else {
            return;
        };
        if let Some(NetworkDraft::Name { task, new, .. }) = &mut self.edit.draft {
            (*task, *new) = (id, Some(Box::new(branch)));
        }
    }

    /// A new task behind the selected one and depending on it, or behind all.
    fn new_task(&self, title: &str) -> Branch {
        let id = self.new_id();
        let plan = self.plan();
        let from = self.current().and_then(|from| plan.task(from));
        let end = |at: usize| self.schedule()[at].span.map(|span| span.end_ms);
        let start = match from {
            Some(from) => plan.position(from.id()).and_then(end),
            None => (0..plan.tasks().len()).filter_map(end).max(),
        };
        let start = start.map(|ms| (ms + DAY_MS - 1).div_euclid(DAY_MS));
        let days = start.and_then(|day| {
            let last = Date::from_day_number(day + NEW_DAYS)?;
            Some((Date::from_day_number(day)?, last))
        });
        let task = match days {
            Some((start, end)) => Task::days(id.clone(), title, start, end),
            None => Task::group(id.clone(), title),
        };
        let place = from.and_then(|from| plan.place_of(from.id()));
        let mut branch = Branch::new(task, place.unwrap_or_default());
        if let Some(from) = from {
            let name = Id::new(format!("{}-{id}", from.id()));
            let after = Dependency::new(name, from.id().clone(), id);
            branch.dependencies.push(after);
        }
        branch
    }
}

impl<S: 'static> Ties<S> {
    /// What is being changed, in words.
    pub(super) fn draft_said(&self, state: &NetworkState) -> Option<String> {
        let name = |id: &Id| title(state.plan(), id).into_owned();
        Some(match state.edit.draft.as_ref()? {
            NetworkDraft::Connect { from, to: None, .. } => {
                let from = name(from);
                fill(&self.messages.gantt_preview_choose, &[("from", &from)])
            }
            NetworkDraft::Connect {
                from,
                to: Some(to),
                kind,
                ..
            } => {
                if let Some(Err(refusal)) = state.drawn(&self.locked) {
                    return Some(words::refused(name, &refusal, &self.row_text()));
                }
                let kind = super::text::kind_name(*kind, &self.messages);
                let (from, to) = (name(from), name(to));
                let ends = [("from", from.as_str()), ("to", &to), ("type", kind)];
                fill(&self.messages.gantt_preview_link, &ends)
            }
            NetworkDraft::Name { new: Some(_), .. } => self.edit.naming_new.clone(),
            NetworkDraft::Name { task, .. } => fill(&self.edit.naming, &[("title", &name(task))]),
        })
    }

    fn say_draft(&self, s: &S, tx: &mut Tx) {
        if let Some(said) = self.draft_said((self.get)(s)) {
            tx.announce(said, LiveRegion::Polite);
        }
    }

    fn refuse(&self, s: &mut S, refusal: Refusal, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let name = |id: &Id| title(state.plan(), id).into_owned();
        let said = words::refused(name, &refusal, &self.row_text());
        state.edit.desk.notice = Some(Notice::Refused(refusal));
        tx.announce(said, LiveRegion::Assertive);
    }

    /// Why a task cannot be changed or linked.
    fn refuses_task(&self, state: &NetworkState, task: &Id) -> Option<Refusal> {
        if state.edit.desk.waiting(task) {
            Some(Refusal::Waiting(task.clone()))
        } else {
            let locked = self.locked.contains(task);
            locked.then(|| Refusal::Locked(task.clone()))
        }
    }

    /// Asks the host for a change.
    fn ask_plan(&self, s: &mut S, change: PlanChange, said: &str, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let (plan, zone) = (state.plan().clone(), state.zone().clone());
        let Some(proposal) = state.edit.desk.ask(change.into(), &plan, &zone) else {
            return;
        };
        let text = fill(&self.messages.gantt_proposed, &[("value", said)]);
        tx.announce(text, LiveRegion::Polite);
        if let Some(asks) = &self.plans {
            asks(s, proposal, tx);
        }
    }

    pub(super) fn field(&self, state: &NetworkState) -> String {
        format!("{}/edit/title", state.key)
    }

    fn to_view(&self, s: &S, tx: &mut Tx) {
        let state = (self.get)(s);
        let part = if state.listed() { "list" } else { "graph" };
        tx.focus(format!("{}/{part}", state.key), false);
    }

    /// Starts a dependency from the selected task.
    pub(super) fn connect(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        state.edit.desk.notice = None;
        let Some(from) = state.current().cloned() else {
            return;
        };
        if state.edit.desk.waiting(&from) {
            return self.refuse(s, Refusal::Waiting(from), tx);
        }
        state.edit.draft = Some(NetworkDraft::Connect {
            from,
            to: None,
            kind: DependencyKind::default(),
            tip: None,
        });
        self.to_view(s, tx);
        self.say_draft(s, tx);
    }

    /// Takes the next type of the dependency that is being drawn.
    pub(super) fn retype(&self, s: &mut S, tx: &mut Tx) {
        if let Some(NetworkDraft::Connect { kind, .. }) = &mut (self.get_mut)(s).edit.draft {
            let at = KINDS.iter().position(|k| k == kind).unwrap_or(0);
            *kind = KINDS[(at + 1) % KINDS.len()];
        }
        self.say_draft(s, tx);
    }

    /// Takes this task as the second end of the dependency. `false` where none is being drawn.
    pub(super) fn connect_to(&self, s: &mut S, task: Option<Id>, tx: &mut Tx) -> bool {
        let state = (self.get_mut)(s);
        let Some(NetworkDraft::Connect { to, .. }) = &mut state.edit.draft else {
            return false;
        };
        *to = task;
        self.finish_draft(s, true, tx);
        true
    }

    /// Writes a title: of the selected task, or of a new one behind it.
    pub(super) fn name(&self, s: &mut S, new: bool, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        state.edit.desk.notice = None;
        let draft = if new {
            let waits = state.current().filter(|id| state.edit.desk.waiting(id));
            if let Some(from) = waits.cloned() {
                return self.refuse(s, Refusal::Waiting(from), tx);
            }
            let branch = state.new_task("");
            let task = branch.root().map(|task| task.id().clone());
            task.map(|task| NetworkDraft::Name {
                edit: Box::new(TextEdit::new("")),
                task,
                new: Some(Box::new(branch)),
            })
        } else {
            let Some(task) = state.current().cloned() else {
                return;
            };
            if let Some(refusal) = self.refuses_task(state, &task) {
                return self.refuse(s, refusal, tx);
            }
            // The whole title, because what stands in the field replaces it.
            let named = state.plan().task(&task);
            let title: String = named
                .map_or(task.as_str(), |t| t.title())
                .chars()
                .take(MOST_TITLE)
                .collect();
            let mut edit = TextEdit::new(title.clone());
            edit.set_selection(0, title.len());
            Some(NetworkDraft::Name {
                edit: Box::new(edit),
                task,
                new: None,
            })
        };
        state.edit.draft = draft;
        tx.focus(self.field((self.get)(s)), true);
        self.say_draft(s, tx);
    }

    /// Deletes the selected dependency, or the selected task with what hangs on it. It can be undone,
    /// so nobody is asked.
    pub(super) fn delete(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        state.edit.desk.notice = None;
        self.to_view(s, tx);
        let state = (self.get_mut)(s);
        let plan = state.plan();
        let name = |id: &Id| title(plan, id).into_owned();
        match state.selected().cloned() {
            Some(NetworkItem::Link(id)) => {
                let Some(link) = plan.dependencies().iter().find(|d| *d.id() == id).cloned() else {
                    return;
                };
                let refusal = [link.from(), link.to()]
                    .into_iter()
                    .find(|id| state.edit.desk.waiting(id))
                    .map(|id| Refusal::Waiting(id.clone()));
                let locked = self.locked.contains(link.to());
                let locked = locked.then(|| Refusal::Locked(link.to().clone()));
                if let Some(refusal) = refusal.or(locked) {
                    return self.refuse(s, refusal, tx);
                }
                let kind = super::text::kind_name(link.dependency_kind(), &self.messages);
                let (from, to) = (name(link.from()), name(link.to()));
                let ends = [("from", from.as_str()), ("to", &to), ("type", kind)];
                let said = fill(&self.messages.gantt_preview_unlink, &ends);
                state.edit.next = Some(link.from().clone());
                self.ask_plan(s, PlanChange::Unlink(link), &said, tx);
            }
            Some(NetworkItem::Task(id)) if self.structured => {
                let Some(branch) = plan.branch_of(&id) else {
                    return;
                };
                let mut parts = branch.tasks.iter().map(Task::id);
                if let Some(refusal) = parts.find_map(|id| self.refuses_task(state, id)) {
                    return self.refuse(s, refusal, tx);
                }
                let own = ("title", &*title(plan, &id));
                let said = match branch.tasks.len() {
                    1 => fill(&self.edit.deleted, &[own]),
                    all => {
                        let count = (all - 1).to_string();
                        fill(&self.edit.deleted_parts, &[own, ("count", &count)])
                    }
                };
                let near = {
                    let gone = |id: &Id| branch.tasks.iter().any(|task| task.id() == id);
                    let mut ends = branch.dependencies.iter().flat_map(|d| [d.from(), d.to()]);
                    ends.find(|id| !gone(id)).cloned()
                };
                state.edit.next = near;
                self.ask_plan(s, PlanChange::Remove(Box::new(branch)), &said, tx);
            }
            _ => {}
        }
    }

    /// Ends what is being changed, with one proposal if it is applied and changes something.
    pub(super) fn finish_draft(&self, s: &mut S, apply: bool, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        state.edit.grab = None;
        let link = state.drawn(&self.locked);
        let said = self.draft_said(state).unwrap_or_default();
        let Some(draft) = state.edit.draft.take() else {
            return;
        };
        self.to_view(s, tx);
        if !apply {
            tx.announce(self.messages.gantt_cancelled.clone(), LiveRegion::Polite);
            return;
        }
        match draft {
            NetworkDraft::Connect { .. } => match link {
                Some(Ok(link)) => self.ask_plan(s, PlanChange::Link(link), &said, tx),
                Some(Err(refusal)) => self.refuse(s, refusal, tx),
                None => {}
            },
            NetworkDraft::Name { edit, task, new } => {
                let words = edit.text.split_whitespace();
                let after = words.collect::<Vec<_>>().join(" ");
                let after: String = after.chars().take(MOST_TITLE).collect();
                let state = (self.get_mut)(s);
                // The whole title, because taking the change back writes it again.
                let named = state.plan().task(&task);
                let before = named.map_or(task.as_str(), |t| t.title()).to_owned();
                // Also one that could not be written here, with more letters or other spaces.
                let same = before.chars().take(MOST_TITLE).eq(edit.text.chars());
                if after.is_empty() || (new.is_none() && (same || after == before)) {
                    return;
                }
                if let Some(mut branch) = new {
                    let said = fill(&self.edit.created, &[("title", &effort::name(&after))]);
                    branch.call(after);
                    state.edit.next = Some(task);
                    self.ask_plan(s, PlanChange::Add(branch), &said, tx);
                } else {
                    let [was, now] = [effort::name(&before), effort::name(&after)];
                    let names = [("before", &*was), ("after", &*now)];
                    let said = fill(&self.edit.renamed, &names);
                    let change = PlanChange::Rename {
                        task,
                        before,
                        after,
                    };
                    self.ask_plan(s, change, &said, tx);
                }
            }
        }
    }

    /// The keys of changing the plan; the others come after it.
    pub(super) fn edit_keys(&self, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
        let mods = event.mods;
        if !self.editable || mods.cmd || mods.ctrl || mods.alt || mods.shift {
            return false;
        }
        let state = (self.get_mut)(s);
        let listed = state.listed();
        if let Some(NetworkDraft::Connect { from, to, .. }) = &state.edit.draft {
            match &event.key {
                Key::Escape => self.finish_draft(s, false, tx),
                Key::Left | Key::Right | Key::Up | Key::Down if !listed => {
                    let at = to.as_ref().unwrap_or(from).clone();
                    if let Some(next) = state.beside(&at, &event.key) {
                        state.show_task(&next);
                        if let Some(NetworkDraft::Connect { from, to, .. }) = &mut state.edit.draft
                        {
                            *to = Some(next).filter(|next| next != from);
                        }
                    }
                    self.say_draft(s, tx);
                }
                Key::Enter if to.is_some() => self.finish_draft(s, true, tx),
                Key::Text(c) if c.eq_ignore_ascii_case("t") => self.retype(s, tx),
                // What is shown may change, and the list has its own keys.
                Key::Text(c) if ["+", "=", "-", "f", "F"].contains(&c.as_str()) => return false,
                Key::Text(_) => {}
                _ => return false,
            }
            return true;
        }
        match &event.key {
            Key::Escape => return state.edit.desk.notice.take().is_some(),
            Key::Text(c) if c.eq_ignore_ascii_case("c") && state.current().is_some() => {
                self.connect(s, tx);
            }
            Key::Delete | Key::Backspace if state.selected().is_some() => self.delete(s, tx),
            Key::Insert if self.structured => self.name(s, true, tx),
            Key::Text(c) if self.structured && c.eq_ignore_ascii_case("a") => {
                self.name(s, true, tx);
            }
            Key::Text(c) if self.structured && c.eq_ignore_ascii_case("r") => {
                self.name(s, false, tx);
            }
            Key::Function(2) if self.structured => self.name(s, false, tx),
            _ => return false,
        }
        true
    }

    /// A drag of a box: a dependency from it to the box under the pointer.
    pub(super) fn pull_box(&self, s: &mut S, node: usize, pull: Pull, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        match pull.phase {
            Phase::Down => {
                let Some(at) = state.net().nodes().get(node).map(|node| node.task) else {
                    return;
                };
                let id = state.plan().tasks()[at].id().clone();
                state.edit.grab = Some((id, false));
            }
            Phase::Move => {
                let Some((from, moved)) = state.edit.grab.clone() else {
                    return;
                };
                if !moved {
                    if pull.by.iter().all(|by| by.abs() <= SLOP) {
                        return;
                    }
                    if state.edit.desk.waiting(&from) {
                        state.edit.grab = None;
                        return self.refuse(s, Refusal::Waiting(from), tx);
                    }
                    state.edit.grab = Some((from.clone(), true));
                    state.edit.desk.notice = None;
                    // The drag begins a dependency of its own.
                    state.edit.draft = None;
                    pick(self, s, (NetworkStep::Node(node), false), tx);
                }
                tx.instant();
                let state = (self.get_mut)(s);
                let [x, y, ..] = state.net().rect(node, &state.frame());
                let corner = [x - state.offset[0], y - state.offset[1]];
                let tip = [0, 1].map(|i| corner[i] + pull.at[i]);
                let to = match state.hit(tip, 0.0) {
                    Some(step @ NetworkStep::Node(_)) => match state.item_of(step) {
                        NetworkItem::Task(id) => Some(id).filter(|id| *id != from),
                        NetworkItem::Link(_) => None,
                    },
                    _ => None,
                };
                state.edit.draft = Some(NetworkDraft::Connect {
                    from,
                    to,
                    kind: DependencyKind::default(),
                    tip: Some(tip),
                });
            }
            Phase::Up => {
                let moved = state.edit.grab.take().is_some_and(|(_, moved)| moved);
                if !moved {
                    return;
                }
                let state = (self.get)(s);
                let to = matches!(
                    &state.edit.draft,
                    Some(NetworkDraft::Connect { to: Some(_), .. })
                );
                self.finish_draft(s, to && !pull.cancelled, tx);
            }
        }
    }
}
