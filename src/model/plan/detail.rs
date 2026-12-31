//! Details of a task that say what should be, and nothing that is calculated from it: a deadline,
//! a constraint on its dates and pauses within it (`gantt-view`). They are facts to compare with
//! the dates of the task; no function here moves one.

use super::{Frame, Kind, Plan, Scheduled, Task, Timing};
use crate::model::base::ModelError;
use crate::model::plot::{PaintRole, Primitive, Span, StrokePattern};
use crate::model::time::{DAY_MS, Date, Instant, Zone};

/// The most pauses of one task.
pub const MOST_PAUSES: usize = 100;
/// The most levels that an outline number shows.
const MOST_LEVELS: usize = 12;
/// The size of the sign of a deadline, and the length of the feet of a bracket.
const FLAG: f32 = 7.0;
const FOOT: f32 = 4.0;

/// Which date of a task a [`Constraint`] is about, and on which side of its date it has to be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConstraintKind {
    /// The first day is the date or later.
    StartNoEarlier,
    /// The first day is the date or earlier.
    StartNoLater,
    /// The first day is the date.
    StartOn,
    /// The last day is the date or later.
    FinishNoEarlier,
    /// The last day is the date or earlier.
    FinishNoLater,
    /// The last day is the date.
    FinishOn,
}

impl ConstraintKind {
    /// Every kind, in the order in which a user goes through them.
    pub const ALL: [ConstraintKind; 6] = [
        ConstraintKind::StartNoEarlier,
        ConstraintKind::StartNoLater,
        ConstraintKind::StartOn,
        ConstraintKind::FinishNoEarlier,
        ConstraintKind::FinishNoLater,
        ConstraintKind::FinishOn,
    ];

    /// Whether it is about the first day, not the last one.
    pub fn is_start(self) -> bool {
        matches!(
            self,
            ConstraintKind::StartNoEarlier | ConstraintKind::StartNoLater | ConstraintKind::StartOn
        )
    }
}

/// A date that a task has to keep.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Constraint {
    /// What has to be.
    pub kind: ConstraintKind,
    /// The day it is about.
    pub date: Date,
}

impl Constraint {
    /// Whether the dates of a task keep it; `None` for a task without a time.
    pub fn holds(&self, task: &Scheduled) -> Option<bool> {
        let day = if self.kind.is_start() {
            task.span?.start_ms.div_euclid(DAY_MS)
        } else {
            task.last_day()?
        };
        let date = self.date.day_number();
        Some(match self.kind {
            ConstraintKind::StartNoEarlier | ConstraintKind::FinishNoEarlier => day >= date,
            ConstraintKind::StartNoLater | ConstraintKind::FinishNoLater => day <= date,
            ConstraintKind::StartOn | ConstraintKind::FinishOn => day == date,
        })
    }
}

/// The time of a task with its pauses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parts {
    /// From its start to its end, pauses included.
    pub timing: Timing,
    /// The pauses, in order; each of the same kind as `timing`.
    pub pauses: Vec<Timing>,
}

/// Both ends of a time as numbers: days, or milliseconds.
fn ends(timing: Timing) -> [i64; 2] {
    match timing {
        Timing::Days { start, end } => [start.day_number(), end.day_number()],
        Timing::Times { start, end } => [start.millis(), end.millis()],
    }
}

/// A time of the same kind as `like`.
fn timing(like: Timing, [start, end]: [i64; 2]) -> Option<Timing> {
    Some(match like {
        Timing::Days { .. } => Timing::Days {
            start: Date::from_day_number(start)?,
            end: Date::from_day_number(end)?,
        },
        Timing::Times { .. } => Timing::Times {
            start: Instant::from_millis(start)?,
            end: Instant::from_millis(end)?,
        },
    })
}

/// The number of milliseconds of one number of [`ends`].
fn unit(timing: Timing) -> i64 {
    match timing {
        Timing::Days { .. } => DAY_MS,
        Timing::Times { .. } => 1,
    }
}

impl Parts {
    /// How long the task is worked on: its length without the pauses, in milliseconds. A day is 24
    /// hours.
    pub fn worked_ms(&self) -> i64 {
        let length = |t: &Timing| {
            let [start, end] = ends(*t);
            (end - start) * unit(*t)
        };
        length(&self.timing) - self.pauses.iter().map(length).sum::<i64>()
    }

    /// The task with a pause of `pause_ms` after `worked_ms` of its work; what comes behind it moves
    /// later. A pause that would touch another one makes that one longer. Of a task of days both
    /// are whole days. `None` where nothing is left to work on before or behind the pause, for no
    /// pause at all, and beyond the calendar.
    pub fn split(&self, worked_ms: i64, pause_ms: i64) -> Option<Parts> {
        let unit = unit(self.timing);
        if worked_ms <= 0 || worked_ms >= self.worked_ms() || pause_ms <= 0 {
            return None;
        }
        if worked_ms % unit != 0 || pause_ms % unit != 0 {
            return None;
        }
        let (work, by) = (worked_ms / unit, pause_ms / unit);
        let [start, end] = ends(self.timing);
        let mut at = start.checked_add(work)?;
        let mut pauses = Vec::with_capacity(self.pauses.len() + 1);
        let mut placed = false;
        for pause in &self.pauses {
            let [from, to] = ends(*pause);
            if placed {
                pauses.push([from.checked_add(by)?, to.checked_add(by)?]);
            } else if from < at {
                // The work before this pause does not reach the place yet.
                at = at.checked_add(to - from)?;
                pauses.push([from, to]);
            } else if from == at {
                pauses.push([from, to.checked_add(by)?]);
                placed = true;
            } else {
                pauses.push([at, at.checked_add(by)?]);
                pauses.push([from.checked_add(by)?, to.checked_add(by)?]);
                placed = true;
            }
        }
        if !placed {
            pauses.push([at, at.checked_add(by)?]);
        }
        self.with([start, end.checked_add(by)?], pauses)
    }

    /// The pause that begins after `worked_ms` of the work, by its position.
    pub fn pause_after(&self, worked_ms: i64) -> Option<usize> {
        let unit = unit(self.timing);
        let mut from = ends(self.timing)[0];
        let mut worked = 0;
        for (at, pause) in self.pauses.iter().enumerate() {
            let [start, end] = ends(*pause);
            worked += (start - from) * unit;
            if worked == worked_ms {
                return Some(at);
            }
            from = end;
        }
        None
    }

    /// The times that are worked on: before, between and behind the pauses.
    pub fn worked(&self) -> Vec<Timing> {
        let [start, end] = ends(self.timing);
        let mut out = Vec::with_capacity(self.pauses.len() + 1);
        let mut from = start;
        for [pause, next] in self.pauses.iter().map(|p| ends(*p)).chain([[end, end]]) {
            out.extend(timing(self.timing, [from, pause]));
            from = next;
        }
        out
    }

    /// The task without the pause at a position; what comes behind it moves earlier.
    pub fn join(&self, pause: usize) -> Option<Parts> {
        let [from, to] = ends(*self.pauses.get(pause)?);
        let by = to - from;
        let [start, end] = ends(self.timing);
        let all = self.pauses.iter().enumerate();
        let pauses = all.filter(|&(at, _)| at != pause).map(|(at, p)| {
            let [from, to] = ends(*p);
            if at > pause {
                [from - by, to - by]
            } else {
                [from, to]
            }
        });
        self.with([start, end - by], pauses.collect())
    }

    fn with(&self, whole: [i64; 2], pauses: Vec<[i64; 2]>) -> Option<Parts> {
        let pauses = pauses.into_iter().map(|p| timing(self.timing, p));
        Some(Parts {
            timing: timing(self.timing, whole)?,
            pauses: pauses.collect::<Option<Vec<_>>>()?,
        })
    }

    /// Whether every pause is of the kind of the task and lies within it, in order, with work
    /// before, between and behind them.
    fn is_ordered(&self) -> bool {
        let [start, end] = ends(self.timing);
        let mut before = start;
        for pause in &self.pauses {
            let [from, to] = ends(*pause);
            if unit(*pause) != unit(self.timing) || from <= before || to <= from {
                return false;
            }
            before = to;
        }
        self.pauses.is_empty() || before < end
    }
}

impl Task {
    /// The same task with a deadline: the last day on which it should be finished.
    #[must_use]
    pub fn deadline(mut self, day: Date) -> Task {
        self.deadline = Some(day);
        self
    }

    /// The same task with a date that it has to keep.
    #[must_use]
    pub fn constraint(mut self, constraint: Constraint) -> Task {
        self.constraint = Some(constraint);
        self
    }

    /// The same task with pauses, in order. They lie within its time and are told as it is: in days
    /// or in instants.
    #[must_use]
    pub fn pauses(mut self, pauses: impl IntoIterator<Item = Timing>) -> Task {
        self.pauses = pauses.into_iter().collect();
        self
    }

    /// The last day on which it should be finished.
    pub fn due(&self) -> Option<Date> {
        self.deadline
    }

    /// The date that it has to keep.
    pub fn constrained(&self) -> Option<Constraint> {
        self.constraint
    }

    /// Its pauses, in order.
    pub fn paused(&self) -> &[Timing] {
        &self.pauses
    }

    /// Its time with its pauses; `None` without a time.
    pub fn parts(&self) -> Option<Parts> {
        Some(Parts {
            timing: self.timing?,
            pauses: self.pauses.clone(),
        })
    }

    pub(super) fn check_pauses(&self, index: usize) -> Result<(), ModelError> {
        if self.pauses.is_empty() {
            return Ok(());
        }
        if self.pauses.len() > MOST_PAUSES {
            return Err(ModelError::LimitExceeded {
                limit: "task_pauses",
            });
        }
        let ordered = self.parts().is_some_and(|parts| parts.is_ordered());
        if self.milestone || !ordered {
            return Err(ModelError::InvalidInterval { index });
        }
        Ok(())
    }

    /// Takes another time. A task that keeps its length moves with its pauses; one that gets
    /// another length leaves them where they are.
    pub(super) fn retime(&mut self, after: Timing) {
        if let Some(before) = self.timing
            && unit(before) == unit(after)
        {
            let ([a, b], [c, d]) = (ends(before), ends(after));
            if b - a == d - c {
                let moved = |p: &Timing| timing(*p, ends(*p).map(|at| at + c - a));
                // Beyond the calendar the task itself could not stand either.
                self.pauses = self.pauses.iter().filter_map(moved).collect();
            }
        }
        self.timing = Some(after);
    }

    /// The nearest time to `after` that leaves at least `step_ms` of work before the first and
    /// behind the last pause, or as little as there was. For a resized task only.
    pub(super) fn around_pauses(&self, after: Timing, step_ms: i64) -> Option<Timing> {
        let (Some(first), Some(last)) = (self.pauses.first(), self.pauses.last()) else {
            return Some(after);
        };
        let [start, end] = ends(self.timing?);
        let step = step_ms / unit(after);
        let ([from, _], [_, to]) = (ends(*first), ends(*last));
        let [a, b] = ends(after);
        let latest = from - step.min(from - start);
        let earliest = to + step.min(end - to);
        timing(after, [a.min(latest), b.max(earliest)])
    }
}

/// By how many days the last day of a task is after a deadline; 0 or less where it is kept, `None`
/// for a task without a time.
pub fn days_late(task: &Scheduled, deadline: Date) -> Option<i64> {
    Some(task.last_day()? - deadline.day_number())
}

/// Whether a task is later than its deadline or breaks its constraint.
pub fn is_off(task: &Task, shown: &Scheduled) -> bool {
    let late = task.due().and_then(|day| days_late(shown, day));
    let held = task.constrained().and_then(|c| c.holds(shown));
    late.is_some_and(|days| days > 0) || held == Some(false)
}

impl Plan {
    /// The outline number of the task at a position, such as `2.1.3`: its place among the parts
    /// of each task above it, in the order of the host. Only the last twelve levels are told.
    pub fn outline(&self, task: usize) -> String {
        let mut levels = Vec::new();
        let mut at = Some(task).filter(|&t| t < self.tasks().len());
        while let Some(task) = at {
            if levels.len() == MOST_LEVELS {
                levels.push("…".to_owned());
                break;
            }
            levels.push((self.rank_of(task) + 1).to_string());
            at = self.parent_of(task);
        }
        levels.reverse();
        levels.join(".")
    }

    /// The pauses of every task as spans of wall-clock time in `zone`, by the position of the
    /// task. Those of a summary are none of its own.
    pub fn pauses(&self, zone: &Zone) -> Vec<Vec<Span>> {
        let all = 0..self.tasks().len();
        all.map(|task| self.pauses_of(task, zone)).collect()
    }

    pub(super) fn pauses_of(&self, task: usize, zone: &Zone) -> Vec<Span> {
        if !self.children_of(task).is_empty() {
            return Vec::new();
        }
        let span = |pause: &Timing| match *pause {
            Timing::Days { start, end } => Span {
                start_ms: start.day_number() * DAY_MS,
                end_ms: end.day_number() * DAY_MS,
            },
            Timing::Times { start, end } => {
                let start_ms = zone.wall_millis(start);
                let end_ms = zone.wall_millis(end).max(start_ms);
                Span { start_ms, end_ms }
            }
        };
        self.tasks()[task].pauses.iter().map(span).collect()
    }
}

/// The marks of the deadlines and constraints of the shown rows: a flag at the end of the last day
/// for a deadline, and for a constraint a bracket that is open to the allowed side. Those that are
/// not kept have the role `Critical`.
pub fn detail_marks(
    plan: &Plan,
    schedule: &[Scheduled],
    rows: &[usize],
    frame: &Frame,
) -> Vec<Primitive> {
    let mut out = Vec::new();
    for row in frame.rows(rows.len()) {
        let Some(&at) = rows.get(row) else { continue };
        let (Some(task), Some(shown)) = (plan.tasks().get(at), schedule.get(at)) else {
            continue;
        };
        if let Some(constraint) = task.constrained() {
            let role = mark_role(constraint.holds(shown) == Some(false));
            out.extend(constraint_mark(constraint, shown.kind, row, frame, role));
        }
        if let Some(day) = task.due() {
            let role = mark_role(days_late(shown, day).is_some_and(|days| days > 0));
            out.extend(deadline_mark(day, shown.kind, row, frame, role));
        }
    }
    out
}

/// Whether something as wide as a mark is seen at `x`.
fn near(x: f32, frame: &Frame) -> bool {
    (-FLAG..=frame.width + FLAG).contains(&x)
}

/// The bracket of a constraint of a task of this kind in a row; nothing outside the shown time.
pub fn constraint_mark(
    constraint: Constraint,
    of: Kind,
    row: usize,
    frame: &Frame,
    role: PaintRole,
) -> Vec<Primitive> {
    let kind = constraint.kind;
    // The end of the last day, but a milestone stands at the start of its day.
    let after = i64::from(!kind.is_start() && of != Kind::Milestone);
    let x = frame.x((constraint.date.day_number() + after) * DAY_MS);
    let middle = frame.y(row) + frame.row_height / 2.0;
    let half = frame.bar_height / 2.0 + 2.0;
    let mut out = Vec::new();
    if near(x, frame) {
        bracket(kind, x, [middle - half, middle + half], role, &mut out);
    }
    out
}

/// The flag of a deadline of a task of this kind in a row; nothing outside the shown time.
pub fn deadline_mark(
    day: Date,
    of: Kind,
    row: usize,
    frame: &Frame,
    role: PaintRole,
) -> Vec<Primitive> {
    let after = i64::from(of != Kind::Milestone);
    let x = frame.x((day.day_number() + after) * DAY_MS);
    let top = frame.y(row);
    let mut out = Vec::new();
    if near(x, frame) {
        flag(x, [top + 2.0, top + frame.row_height - 2.0], role, &mut out);
    }
    out
}

fn mark_role(broken: bool) -> PaintRole {
    if broken {
        PaintRole::Critical
    } else {
        PaintRole::Summary
    }
}

/// A pole with a flag at its top, which points back at the time before it.
fn flag(x: f32, [top, foot]: [f32; 2], role: PaintRole, out: &mut Vec<Primitive>) {
    out.push(Primitive::Segment {
        from: [x, top],
        to: [x, foot],
        width: 1.0,
        role,
    });
    out.push(Primitive::Rect {
        rect: [x - FLAG, top, FLAG, FLAG - 2.0],
        role,
    });
}

/// A bracket whose feet point to where the date of the task may be; both ways for a fixed date.
fn bracket(
    kind: ConstraintKind,
    x: f32,
    [top, foot]: [f32; 2],
    role: PaintRole,
    out: &mut Vec<Primitive>,
) {
    let (back, forth) = match kind {
        ConstraintKind::StartNoEarlier | ConstraintKind::FinishNoEarlier => (0.0, FOOT),
        ConstraintKind::StartNoLater | ConstraintKind::FinishNoLater => (FOOT, 0.0),
        ConstraintKind::StartOn | ConstraintKind::FinishOn => (FOOT, FOOT),
    };
    let mut stroke = |points| {
        out.push(Primitive::Polyline {
            points,
            width: 1.0,
            pattern: StrokePattern::Solid,
            role,
        });
    };
    stroke(vec![[x, top], [x, foot]]);
    for y in [top, foot] {
        stroke(vec![[x - back, y], [x + forth, y]]);
    }
}
