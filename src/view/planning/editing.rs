//! How keys, buttons and the pointer edit: they change the preview in the state, and a finished
//! action becomes one proposal (`GED-020` to `GED-023`).

use rune::{Key, KeyEvent, LiveRegion, Tx};

use super::edit::{Action, Draft, Grab, Notice, PROGRESS_STEPS, Refusal};
use super::link::Link;
use super::state::{GanttEvent, GanttState};
use super::words;
use crate::model::base::Id;
use crate::model::plan::{DependencyKind, Frame, Grip, Grips, ends, line_of};
use crate::view::messages::fill;

/// How far a pointer moves before a press is a drag.
const SLOP: f32 = 3.0;

/// The types in the order in which the keys go through them.
const KINDS: [DependencyKind; 4] = [
    DependencyKind::FinishToStart,
    DependencyKind::StartToStart,
    DependencyKind::FinishToFinish,
    DependencyKind::StartToFinish,
];

/// The type of a dependency from the start or end of one task to the start or end of another.
fn kind_between(from_end: bool, to_end: bool) -> DependencyKind {
    match (from_end, to_end) {
        (true, false) => DependencyKind::FinishToStart,
        (false, false) => DependencyKind::StartToStart,
        (true, true) => DependencyKind::FinishToFinish,
        (false, true) => DependencyKind::StartToFinish,
    }
}

/// How far a point is from a line.
fn distance([x, y]: [f32; 2], line: &[[f32; 2]]) -> f32 {
    let to_segment = |pair: &[[f32; 2]]| {
        let ([ax, ay], [bx, by]) = (pair[0], pair[1]);
        let (dx, dy) = (bx - ax, by - ay);
        let length = dx * dx + dy * dy;
        let along = if length > 0.0 {
            (((x - ax) * dx + (y - ay) * dy) / length).clamp(0.0, 1.0)
        } else {
            0.0
        };
        (x - ax - along * dx).hypot(y - ay - along * dy)
    };
    line.windows(2)
        .map(to_segment)
        .fold(f32::INFINITY, f32::min)
}

impl<S: 'static> Link<S> {
    /// The shown part of the axis.
    pub(super) fn axis_frame(&self, state: &GanttState) -> Frame {
        let [width, height] = state.size();
        Frame {
            left_ms: state.left(),
            ms_per_point: state.ms_per_point(),
            width,
            height,
            top: state.top(),
            row_height: self.row,
            bar_height: self.bar_height,
        }
    }

    /// The zones of the task at a position. A grip is as wide as a row is high (`GED-040`).
    pub(super) fn grips(&self, state: &GanttState, frame: &Frame, at: usize) -> Option<Grips> {
        let task = state.schedule().get(at)?;
        let ends = ends(task, frame)?;
        Some(Grips::new(ends, task.progress, task.kind, self.row))
    }

    /// Says why something is not possible, in a message that stays.
    pub(super) fn refuse(&self, s: &mut S, refusal: Refusal) {
        self.state(s).notice = Some(Notice::Refused(refusal));
    }

    /// The preview or the refusal of the state, said aloud.
    pub(super) fn say(&self, s: &mut S, text: &str, tx: &mut Tx) {
        let state = self.state(s);
        if let Some(value) = words::preview(state, &self.text(&self.messages)) {
            tx.announce(fill(text, &[("value", &value)]), LiveRegion::Polite);
        }
    }

    /// Starts an action on the current task, by a key or a button.
    pub(super) fn begin(&self, s: &mut S, action: Action, tx: &mut Tx) {
        self.settle_title(s, tx);
        let state = self.state(s);
        let task = state.current().cloned();
        state.cancel_draft();
        state.notice = None;
        tx.focus(format!("{}/grid", state.key), false);
        if action.of_tree() {
            return self.arrange(s, action, tx);
        }
        let state = self.state(s);
        let Some(task) = task else {
            return;
        };
        match state.draft_for(action, &task, &self.locked) {
            Ok(draft) => {
                state.draft = Some(draft);
                self.moving(s, tx, GanttState::reveal_row);
                self.say(s, &self.messages.gantt_mode, tx);
            }
            Err(refusal) => self.refuse(s, refusal),
        }
    }

    /// Changes the preview by one step: later, more or the next choice for a positive `by`.
    pub(super) fn step(&self, s: &mut S, by: i64, columns: bool, tx: &mut Tx) {
        let state = self.state(s);
        match &mut state.draft {
            Some(Draft::Time { .. }) => state.step(by, columns),
            Some(Draft::Progress { value, .. }) => {
                let steps = (*value * PROGRESS_STEPS).round() + by as f64;
                *value = (steps / PROGRESS_STEPS).clamp(0.0, 1.0);
            }
            Some(Draft::Unlink { choices, at }) => {
                let count = choices.len().max(1) as i64;
                *at = (*at as i64 + by).rem_euclid(count) as usize;
            }
            Some(Draft::Detail(detail)) if columns => detail.step(by.saturating_mul(7)),
            Some(Draft::Detail(detail)) => detail.step(by),
            Some(Draft::Link { .. }) => return self.choose(s, by, tx),
            Some(Draft::Name(_) | Draft::Carry(_)) | None => return,
        }
        self.say(s, "{value}", tx);
    }

    /// Takes the next or the previous shown task as the other end of a new dependency.
    fn choose(&self, s: &mut S, by: i64, tx: &mut Tx) {
        let state = self.state(s);
        let Some(Draft::Link { from, to, .. }) = &state.draft else {
            return;
        };
        let ids: Vec<usize> = state.rows().to_vec();
        let count = ids.len() as i64;
        let id_at = |row: i64| state.drawn().tasks()[ids[row as usize]].id();
        let row_of = |id: &Id| state.shown().position(|t| t == id).map(|r| r as i64);
        let Some(mut row) = to.as_ref().and_then(row_of).or_else(|| row_of(from)) else {
            return;
        };
        // The next row that is not the task the dependency starts at.
        for _ in 0..count {
            row = (row + by.signum()).rem_euclid(count);
            if id_at(row) != from && state.plan().position(id_at(row)).is_some() {
                break;
            }
        }
        let chosen = id_at(row).clone();
        if chosen == *from || state.plan().position(&chosen).is_none() {
            return;
        }
        if let Some(Draft::Link { to, .. }) = &mut state.draft {
            *to = Some(chosen);
        }
        self.show_row(s, row.unsigned_abs() as usize, tx);
        self.say(s, "{value}", tx);
    }

    /// Scrolls so that a row is whole in the shown part.
    fn show_row(&self, s: &mut S, row: usize, tx: &mut Tx) {
        self.moving(s, tx, |state| {
            let room = f64::from(state.size()[1] / state.row).max(1.0);
            let row = row as f64;
            let top = state.top().min(row).max(row + 1.0 - room);
            state.scroll_to(state.left(), top);
        });
    }

    /// Takes the next type of the new dependency.
    pub(super) fn retype(&self, s: &mut S, by: i64, tx: &mut Tx) {
        if let Some(Draft::Link { kind, .. }) = &mut self.state(s).draft {
            let at = KINDS.iter().position(|k| k == kind).unwrap_or(0) as i64;
            *kind = KINDS[(at + by).rem_euclid(4) as usize];
            self.say(s, "{value}", tx);
        }
    }

    /// Turns a detail: a longer pause, or the constraint before, for a negative `by`.
    pub(super) fn turn(&self, s: &mut S, by: i64, tx: &mut Tx) {
        if let Some(Draft::Detail(detail)) = &mut self.state(s).draft {
            detail.turn(by);
            self.say(s, "{value}", tx);
        }
    }

    /// Clears the deadline or the constraint of the preview.
    pub(super) fn clear(&self, s: &mut S, tx: &mut Tx) {
        if let Some(Draft::Detail(detail)) = &mut self.state(s).draft {
            detail.clear();
            self.say(s, "{value}", tx);
        }
    }

    /// Finishes the action with one proposal, or with none if it changes nothing.
    pub(super) fn apply(&self, s: &mut S, tx: &mut Tx) {
        let state = self.state(s);
        tx.focus(format!("{}/grid", state.key), false);
        match state.finish(&self.locked) {
            Ok(Some(change)) => self.propose(s, change, tx),
            Ok(None) => {}
            Err(refusal) => self.refuse(s, refusal),
        }
    }

    /// Drops the preview, or closes the message.
    pub(super) fn cancel(&self, s: &mut S, tx: &mut Tx) -> bool {
        let state = self.state(s);
        if state.cancel_draft() {
            tx.focus(format!("{}/grid", state.key), false);
            tx.announce(self.messages.gantt_cancelled.clone(), LiveRegion::Polite);
            return true;
        }
        state.notice.take().is_some()
    }

    /// The keys of editing. `None` for a key that keeps its usual meaning.
    pub(super) fn edit_key(&self, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> Option<bool> {
        if !self.editable {
            return None;
        }
        let state = self.state(s);
        if event.key == Key::Escape {
            return Some(self.cancel(s, tx));
        }
        if state.draft.is_none() {
            let action = match &event.key {
                Key::Delete | Key::Backspace if self.structured => Action::Delete,
                Key::Delete | Key::Backspace => Action::Unlink,
                Key::Function(2) if self.structured => Action::Rename,
                Key::Insert if self.structured => Action::New,
                Key::Text(c) => match c.to_ascii_lowercase().as_str() {
                    "n" if self.structured && event.mods.shift => Action::NewMilestone,
                    "n" if self.structured => Action::New,
                    "r" if self.structured => Action::Rename,
                    "u" => Action::Unlink,
                    "m" => Action::Move,
                    "s" => Action::Start,
                    "e" => Action::End,
                    "p" => Action::Progress,
                    "l" => Action::Link,
                    "x" if self.detailed => Action::Split,
                    "j" if self.detailed => Action::Join,
                    "d" if self.detailed => Action::Deadline,
                    "c" if self.detailed => Action::Constraint,
                    _ => return None,
                },
                _ => return None,
            };
            self.begin(s, action, tx);
            return Some(true);
        }
        self.mode_key(s, event, tx)
    }

    /// A key while an action is in progress. The rows do not move meanwhile.
    fn mode_key(&self, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> Option<bool> {
        if matches!(self.state(s).draft, Some(Draft::Name(_) | Draft::Carry(_))) {
            // The field has the keys while a title is written, and a drag has none.
            return Some(false);
        }
        let link = matches!(self.state(s).draft, Some(Draft::Link { .. }));
        let progress = matches!(self.state(s).draft, Some(Draft::Progress { .. }));
        let detail = matches!(self.state(s).draft, Some(Draft::Detail(_)));
        let vertical = link || matches!(self.state(s).draft, Some(Draft::Unlink { .. }));
        match &event.key {
            // Shift with an arrow still pans.
            Key::Left | Key::Right if event.mods.shift => return None,
            Key::Enter => self.apply(s, tx),
            Key::Left if link => self.retype(s, -1, tx),
            Key::Right if link => self.retype(s, 1, tx),
            Key::Left => self.step(s, -1, false, tx),
            Key::Right => self.step(s, 1, false, tx),
            Key::Up if vertical => self.step(s, -1, false, tx),
            Key::Down if vertical => self.step(s, 1, false, tx),
            Key::Up if detail => self.turn(s, -1, tx),
            Key::Down if detail => self.turn(s, 1, tx),
            Key::Delete | Key::Backspace if detail => self.clear(s, tx),
            Key::Delete | Key::Backspace
                if matches!(self.state(s).draft, Some(Draft::Unlink { .. })) =>
            {
                self.apply(s, tx);
            }
            Key::PageUp => self.step(s, -1, true, tx),
            Key::PageDown => self.step(s, 1, true, tx),
            Key::Home if progress => self.step(s, -(PROGRESS_STEPS as i64), false, tx),
            Key::End if progress => self.step(s, PROGRESS_STEPS as i64, false, tx),
            Key::Up | Key::Down | Key::Home | Key::End => {}
            Key::Text(c) if c == " " => {}
            _ => return None,
        }
        Some(true)
    }

    /// The task whose row and mark are at a point, and its row.
    fn mark_at(&self, state: &GanttState, [x, y]: [f32; 2]) -> Option<(usize, Id, Grips)> {
        let (row, _) = state.at([x, y]);
        let at = *state.rows().get(row?)?;
        let frame = self.axis_frame(state);
        let grips = self.grips(state, &frame, at)?;
        Some((row?, state.drawn().tasks()[at].id().clone(), grips))
    }

    /// The task at a point that a dependency can have as its end: not a group of the view.
    fn end_at(&self, state: &GanttState, at: [f32; 2]) -> Option<(usize, Id, Grips)> {
        let found = self.mark_at(state, at)?;
        state.plan().position(&found.1).is_some().then_some(found)
    }

    /// The dependency whose line is at a point.
    fn line_at(&self, state: &GanttState, at: [f32; 2]) -> Option<usize> {
        let frame = self.axis_frame(state);
        let pairs = state
            .drawn()
            .dependencies()
            .iter()
            .zip(state.drawn().links());
        let near = pairs.enumerate().filter_map(|(number, (d, &ends))| {
            let kind = d.dependency_kind();
            let line = line_of(state.schedule(), state.row_of(), ends, kind, &frame)?;
            let far = distance(at, &line);
            (far <= self.row / 4.0).then_some((number, far))
        });
        near.min_by(|a, b| a.1.total_cmp(&b.1)).map(|n| n.0)
    }

    /// What a press at a point of the axis takes hold of. Grips are on the current task only;
    /// every bar can be moved.
    fn grip_at(&self, state: &GanttState, at: [f32; 2]) -> Option<(usize, Id, Grip)> {
        let (row, id, grips) = self.mark_at(state, at)?;
        let [from, to] = grips.body();
        let grip = if state.current_row() == Some(row) && !state.waiting(&id) {
            grips.at(at[0])?
        } else {
            (from..=to).contains(&at[0]).then_some(Grip::Move)?
        };
        Some((row, id, grip))
    }

    /// The preview that a grip starts.
    fn take(&self, state: &GanttState, id: &Id, grip: Grip) -> Result<Draft, Refusal> {
        let action = match grip {
            Grip::Move => Action::Move,
            Grip::Start => Action::Start,
            Grip::End => Action::End,
            Grip::Progress => Action::Progress,
            Grip::LinkStart | Grip::LinkEnd => Action::Link,
        };
        let mut draft = state.draft_for(action, id, &self.locked)?;
        if let Draft::Link { kind, .. } = &mut draft {
            *kind = kind_between(grip == Grip::LinkEnd, false);
        }
        Ok(draft)
    }

    /// Takes the task at a point as the other end of a dependency chosen with the buttons.
    fn take_target(&self, s: &mut S, at: [f32; 2], tx: &mut Tx) -> bool {
        let state = self.state(s);
        let found = self.end_at(state, at);
        let Some(Draft::Link { from, to, kind, .. }) = &mut state.draft else {
            return false;
        };
        let Some((_, id, grips)) = found else {
            return false;
        };
        let [a, b] = grips.body();
        if id == *from || !(a..=b).contains(&at[0]) {
            return false;
        }
        let from_end = matches!(
            kind,
            DependencyKind::FinishToStart | DependencyKind::FinishToFinish
        );
        *kind = kind_between(from_end, at[0] > f32::midpoint(a, b));
        *to = Some(id);
        self.say(s, "{value}", tx);
        true
    }

    /// A press on the axis. Returns whether editing takes the gesture, so that nothing pans.
    pub(super) fn press_edit(&self, s: &mut S, at: [f32; 2], tx: &mut Tx) -> bool {
        if !self.editable {
            return false;
        }
        if self.take_target(s, at, tx) {
            return true;
        }
        self.settle_title(s, tx);
        let state = self.state(s);
        state.cancel_draft();
        let Some((row, id, grip)) = self.grip_at(state, at) else {
            return self.press_line(s, at, tx);
        };
        let taken = self.take(state, &id, grip);
        // A grip that is not shown, as of a locked task, takes nothing.
        if taken.is_err() && grip != Grip::Move {
            return self.press_line(s, at, tx);
        }
        let ms = state.left() + f64::from(at[0]) * state.ms_per_point();
        let (draft, refused) = match taken {
            Ok(draft) => (Some(draft), None),
            Err(refusal) => (None, Some(refusal)),
        };
        state.draft = draft;
        state.grab = Some(Grab {
            press: at,
            ms,
            moved: false,
            refused,
        });
        if state.select(row) {
            self.send(s, GanttEvent::CurrentChanged(id), tx);
        }
        true
    }

    /// A press on a line offers to delete its dependency (`GED-041`).
    fn press_line(&self, s: &mut S, at: [f32; 2], tx: &mut Tx) -> bool {
        let state = self.state(s);
        let Some(number) = self.line_at(state, at) else {
            return false;
        };
        let choices = vec![state.drawn().dependencies()[number].clone()];
        state.draft = Some(Draft::Unlink { choices, at: 0 });
        state.notice = None;
        self.say(s, &self.messages.gantt_mode, tx);
        true
    }

    /// A move of the pointer that holds a grip.
    pub(super) fn drag_edit(&self, s: &mut S, at: [f32; 2]) {
        let state = self.state(s);
        let Some(grab) = &mut state.grab else {
            return;
        };
        let [dx, dy] = [at[0] - grab.press[0], at[1] - grab.press[1]];
        if !grab.moved && dx.abs() <= SLOP && dy.abs() <= SLOP {
            return;
        }
        grab.moved = true;
        let held = grab.ms;
        if let Some(refusal) = grab.refused.take() {
            state.notice = Some(Notice::Refused(refusal));
            return;
        }
        if state.draft.is_some() {
            state.notice = None;
        }
        match &state.draft {
            Some(Draft::Time { before, .. }) => {
                let step = state.step_ms(*before);
                let under = state.left() + f64::from(at[0]) * state.ms_per_point();
                let steps = ((under - held) / step as f64).round() as i64;
                if let Some(Draft::Time { delta, .. }) = &mut state.draft {
                    *delta = steps.saturating_mul(step);
                }
            }
            Some(Draft::Progress { task, .. }) => {
                let frame = self.axis_frame(state);
                let position = state.drawn().position(task);
                let grips = position.and_then(|p| self.grips(state, &frame, p));
                if let (Some(grips), Some(Draft::Progress { value, .. })) =
                    (grips, &mut state.draft)
                {
                    let [left, right] = grips.ends();
                    let share = f64::from((at[0] - left) / (right - left).max(1.0));
                    *value = (share * PROGRESS_STEPS).round().clamp(0.0, PROGRESS_STEPS)
                        / PROGRESS_STEPS;
                }
            }
            Some(Draft::Link { .. }) => self.drag_link(state, at),
            Some(Draft::Unlink { .. } | Draft::Detail(_) | Draft::Name(_) | Draft::Carry(_))
            | None => {}
        }
    }

    /// The free end of a new dependency follows the pointer and holds on to a mark under it.
    fn drag_link(&self, state: &mut GanttState, at: [f32; 2]) {
        let found = self.end_at(state, at);
        // The side of the task that the drag started at, which its kind remembers.
        let Some(Draft::Link {
            from,
            to,
            kind,
            tip,
        }) = &mut state.draft
        else {
            return;
        };
        let from_end = matches!(
            kind,
            DependencyKind::FinishToStart | DependencyKind::FinishToFinish
        );
        *tip = Some(at);
        let over = found.filter(|(_, id, grips)| {
            let [a, b] = grips.body();
            id != from && (a - self.row..=b + self.row).contains(&at[0])
        });
        let to_end = over.as_ref().is_some_and(|(_, _, grips)| {
            let [a, b] = grips.body();
            at[0] > f32::midpoint(a, b)
        });
        *kind = kind_between(from_end, to_end);
        *to = over.map(|(_, id, _)| id);
    }

    /// The end of a gesture that holds a grip.
    pub(super) fn release_edit(&self, s: &mut S, at: [f32; 2], tx: &mut Tx) {
        self.drag_edit(s, at);
        let state = self.state(s);
        let Some(grab) = state.grab.take() else {
            return;
        };
        // A click, and a new dependency dropped on nothing, change nothing.
        let dropped = matches!(state.draft, Some(Draft::Link { to: None, .. }));
        if !grab.moved || dropped {
            state.draft = None;
        } else if state.draft.is_some() {
            self.apply(s, tx);
        }
    }
}
