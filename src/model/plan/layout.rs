//! The plan layout: the shapes of the shown part of a calendar axis (`GNT-021` to `GNT-024`).

use std::collections::BTreeSet;

use super::{Critical, DependencyKind, Kind, Plan, Scheduled, baseline_marks};
use crate::model::base::Id;
use crate::model::plot::{MarkerShape, PaintRole, Primitive, Span, StrokePattern};
use crate::model::time::{DAY_MS, Date, Unit, WorkCalendar, ticks, ticks_from};

/// The height of a summary bar and the length of the points at its ends.
const SUMMARY: f32 = 5.0;
const POINT: f32 = 5.0;
/// The width of the edge around the open part of a task, and around that of a critical one, which so
/// differs by more than color.
const EDGE: f32 = 1.0;
const CRITICAL_EDGE: f32 = 2.0;
/// The length of the piece of a dependency line that leaves or reaches a task.
const STUB: f32 = 8.0;
/// How far behind the start of a task a line reaches it from above or below.
const INTO: f32 = 6.0;
/// The length of an arrow head and half its width.
const ARROW: f32 = 5.0;
const ARROW_HALF: f32 = 3.5;
/// The least width of a day on which non-working days are shaded.
const LEAST_DAY: f32 = 6.0;
/// Half the height of the stop at the end of the room of a task.
const SLACK_STOP: f32 = 4.0;
/// Positions stay within this, so that values far outside the window remain drawable.
const FARTHEST: f64 = 100_000.0;

/// Which part of the axis is shown, and its size in points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    /// The wall-clock milliseconds at the left edge.
    pub left_ms: f64,
    /// The milliseconds of one point.
    pub ms_per_point: f64,
    /// Width of the axis.
    pub width: f32,
    /// Height of the axis.
    pub height: f32,
    /// The row at the top edge; a fraction while between two rows.
    pub top: f64,
    /// The height of a row.
    pub row_height: f32,
    /// The height of a task bar.
    pub bar_height: f32,
}

impl Frame {
    /// The position of a time, from the left edge.
    pub fn x(&self, ms: i64) -> f32 {
        ((ms as f64 - self.left_ms) / self.ms_per_point).clamp(-FARTHEST, FARTHEST) as f32
    }

    /// The top of a row, from the top edge.
    pub fn y(&self, row: usize) -> f32 {
        ((row as f64 - self.top) * f64::from(self.row_height)) as f32
    }

    /// The rows that are shown at least in part, out of `count`.
    pub fn rows(&self, count: usize) -> std::ops::Range<usize> {
        if self.height <= 0.0 || self.row_height <= 0.0 {
            return 0..0;
        }
        let first = (self.top.floor().max(0.0) as usize).min(count);
        let end = self.top + f64::from(self.height / self.row_height);
        first..(end.ceil().max(0.0) as usize).min(count)
    }

    /// The first day at or before the left edge and the first one beyond the right edge.
    pub fn days(&self) -> Option<(Date, Date)> {
        let day = |ms: f64| (ms / DAY_MS as f64).floor() as i64;
        let end = self.left_ms + f64::from(self.width) * self.ms_per_point;
        let from = Date::from_day_number(day(self.left_ms))?;
        Some((from, Date::from_day_number(day(end) + 1)?))
    }
}

/// What is drawn besides the tasks.
#[derive(Clone, Copy, Debug)]
pub struct Look<'a> {
    /// The unit whose starts have a grid line.
    pub grid: Unit,
    /// The weekday that weeks start on, 0 for Monday.
    pub first_day: u8,
    /// Shades its non-working days.
    pub calendar: Option<&'a WorkCalendar>,
    /// Has a line in its middle.
    pub today: Option<Date>,
    /// The row that is highlighted.
    pub current: Option<usize>,
    /// Tasks with an outline.
    pub pending: &'a BTreeSet<Id>,
    /// Tasks and dependencies that delay the end.
    pub critical: Option<&'a Critical>,
    /// By the position of the task, the wall-clock time at which it must be finished so that the
    /// end does not move; a line shows the room up to it. Empty for none.
    pub latest: &'a [Option<i64>],
    /// The pauses of each task, by its position, as [`Plan::pauses`] gives them. Empty for none.
    pub pauses: &'a [Vec<Span>],
    /// The planned time of each task, by its position, as [`Baseline::schedule`](super::Baseline::schedule)
    /// gives it. Empty for none.
    pub planned: &'a [Option<Scheduled>],
}

impl<'a> Look<'a> {
    /// Grid lines at the starts of this unit, in weeks from Monday, and nothing else.
    pub fn new(grid: Unit, pending: &'a BTreeSet<Id>) -> Look<'a> {
        Look {
            grid,
            first_day: 0,
            calendar: None,
            today: None,
            current: None,
            pending,
            critical: None,
            latest: &[],
            pauses: &[],
            planned: &[],
        }
    }
}

/// The shapes of the shown part, in their order: ground, today, planned dates, dependency lines, tasks.
/// `rows` holds the position of the task of each row, and `row_of` the row of each task.
pub fn draw(
    plan: &Plan,
    schedule: &[Scheduled],
    rows: &[usize],
    row_of: &[Option<usize>],
    frame: &Frame,
    look: &Look<'_>,
) -> Vec<Primitive> {
    let mut out = Vec::new();
    let shown = frame.rows(rows.len());
    ground(frame, look, &mut out);
    for row in shown.clone() {
        let foot = frame.y(row + 1);
        out.push(rect(0.0, foot - 1.0, frame.width, 1.0, PaintRole::Grid));
    }
    if let Some(day) = look.today {
        let x = frame.x(day.day_number() * DAY_MS + DAY_MS / 2);
        if (0.0..=frame.width).contains(&x) {
            out.push(line(
                vec![[x, 0.0], [x, frame.height]],
                1.5,
                PaintRole::Today,
            ));
        }
    }
    out.extend(baseline_marks(rows, look.planned, frame));
    dependencies(plan, schedule, row_of, &shown, frame, look, &mut out);
    for row in shown {
        let Some(&at) = rows.get(row) else { continue };
        let id = plan.tasks()[at].id();
        let marked = Marked {
            pending: look.pending.contains(id),
            critical: look.critical.is_some_and(|c| c.tasks.contains(id)),
            pauses: look.pauses.get(at).map_or(&[], Vec::as_slice),
            planned: matches!(look.planned.get(at), Some(Some(t)) if t.span.is_some()),
        };
        if let Some(task) = schedule.get(at) {
            if let Some(latest) = look.latest.get(at).copied().flatten() {
                slack(task, latest, frame.y(row), frame, &mut out);
            }
            mark(task, frame.y(row), marked, frame, &mut out);
        }
    }
    out
}

fn line(points: Vec<[f32; 2]>, width: f32, role: PaintRole) -> Primitive {
    Primitive::Polyline {
        points,
        width,
        pattern: StrokePattern::Solid,
        role,
    }
}

fn rect(x: f32, y: f32, width: f32, height: f32, role: PaintRole) -> Primitive {
    Primitive::Rect {
        rect: [x, y, width, height],
        role,
    }
}

/// Non-working days, the current row and the grid lines.
fn ground(frame: &Frame, look: &Look<'_>, out: &mut Vec<Primitive>) {
    let Some((from, to)) = frame.days() else {
        return;
    };
    let day_width = (DAY_MS as f64 / frame.ms_per_point) as f32;
    if let Some(calendar) = look.calendar.filter(|_| day_width >= LEAST_DAY) {
        for day in ticks(Unit::Day, from, to) {
            if !calendar.is_working(day) {
                let x = frame.x(day.day_number() * DAY_MS);
                out.push(rect(x, 0.0, day_width, frame.height, PaintRole::NonWorking));
            }
        }
    }
    if let Some(row) = look.current {
        out.push(rect(
            0.0,
            frame.y(row),
            frame.width,
            frame.row_height,
            PaintRole::Selection,
        ));
    }
    for day in ticks_from(look.grid, from, to, look.first_day) {
        let x = frame.x(day.day_number() * DAY_MS);
        out.push(Primitive::Segment {
            from: [x, 0.0],
            to: [x, frame.height],
            width: 1.0,
            role: PaintRole::Grid,
        });
    }
}

/// The left and right end of the mark of a task, from the left edge of the axis.
pub fn ends(task: &Scheduled, frame: &Frame) -> Option<[f32; 2]> {
    let span = task.span?;
    Some(if task.kind == Kind::Milestone {
        let half = (frame.bar_height - 2.0) / 2.0;
        let x = frame.x(span.start_ms);
        [x - half, x + half]
    } else {
        [frame.x(span.start_ms), frame.x(span.end_ms)]
    })
}

/// How the mark of a task stands out.
#[derive(Clone, Copy)]
struct Marked<'a> {
    pending: bool,
    critical: bool,
    pauses: &'a [Span],
    /// Whether the planned dates lie behind it.
    planned: bool,
}

/// The room of a task up to the time at which it must be finished: a dotted line from its end and
/// a stop.
fn slack(task: &Scheduled, latest: i64, top: f32, frame: &Frame, out: &mut Vec<Primitive>) {
    let (Some([_, from]), Some(span)) = (ends(task, frame), task.span) else {
        return;
    };
    let to = frame.x(latest);
    if latest <= span.end_ms || to - from < 2.0 * SLACK_STOP || to < 0.0 || from > frame.width {
        return;
    }
    let middle = top + frame.row_height / 2.0;
    out.push(Primitive::Polyline {
        // A line far outside would be cut into very many dots.
        points: vec![[from.max(0.0), middle], [to.min(frame.width), middle]],
        width: 1.0,
        pattern: StrokePattern::Dotted,
        role: PaintRole::Dependency,
    });
    let stop = vec![[to, middle - SLACK_STOP], [to, middle + SLACK_STOP]];
    out.push(line(stop, 1.0, PaintRole::Dependency));
}

/// The mark of one task in the row whose top is `top`.
fn mark(task: &Scheduled, top: f32, marked: Marked<'_>, frame: &Frame, out: &mut Vec<Primitive>) {
    let (Some([left, right]), Some(Span { start_ms, .. })) = (ends(task, frame), task.span) else {
        return;
    };
    if right < -frame.row_height || left > frame.width + frame.row_height {
        return;
    }
    let middle = top + frame.row_height / 2.0;
    let width = (right - left).max(2.0);
    let height = frame.bar_height;
    let done = task.progress as f32;
    let paint = if marked.critical {
        Paint {
            done: PaintRole::Critical,
            open: PaintRole::CriticalOpen,
            edge: CRITICAL_EDGE,
        }
    } else {
        Paint {
            done: PaintRole::Task,
            open: PaintRole::Open,
            edge: EDGE,
        }
    };
    let bar = [left, middle - height / 2.0, width, height];
    match task.kind {
        Kind::Milestone => out.push(Primitive::Marker {
            at: [frame.x(start_ms), middle],
            size: height - 2.0,
            shape: MarkerShape::Diamond,
            role: if marked.critical {
                PaintRole::Critical
            } else {
                PaintRole::Summary
            },
        }),
        Kind::Summary => summary([left, width], middle, done, marked.planned, out),
        Kind::Task if !marked.pauses.is_empty() => {
            split(bar, marked.pauses, done, paint, frame, out);
        }
        Kind::Task | Kind::Unscheduled => filled(bar, done, paint, out),
    }
    if marked.pending {
        let (x0, x1) = (left - 2.0, left + width + 2.0);
        let (y0, y1) = (middle - height / 2.0 - 3.0, middle + height / 2.0 + 3.0);
        out.push(Primitive::Polyline {
            points: vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1], [x0, y0]],
            width: 1.5,
            pattern: StrokePattern::Dashed,
            role: PaintRole::Pending,
        });
    }
}

/// A bar in pieces with a dotted line over each pause. The finished part fills the pieces from the
/// first one on, as if there were no pauses.
fn split(
    [left, top, width, height]: [f32; 4],
    pauses: &[Span],
    done: f32,
    paint: Paint,
    frame: &Frame,
    out: &mut Vec<Primitive>,
) {
    let mut pieces = Vec::with_capacity(pauses.len() + 1);
    let mut from = left;
    for pause in pauses {
        pieces.push([from, frame.x(pause.start_ms)]);
        from = frame.x(pause.end_ms);
    }
    pieces.push([from, left + width]);
    let middle = top + height / 2.0;
    for pair in pieces.windows(2) {
        let (from, to) = (pair[0][1].max(0.0), pair[1][0].min(frame.width));
        if from < to {
            out.push(Primitive::Polyline {
                points: vec![[from, middle], [to, middle]],
                width: 1.0,
                pattern: StrokePattern::Dotted,
                role: paint.done,
            });
        }
    }
    let total: f32 = pieces.iter().map(|[a, b]| b - a).sum();
    let mut finished = done * total;
    for [a, b] in pieces {
        let width = (b - a).max(2.0);
        let share = (finished / width).clamp(0.0, 1.0);
        finished = (finished - width).max(0.0);
        if b < 0.0 || a > frame.width {
            continue;
        }
        filled([a, top, width, height], share, paint, out);
    }
}

/// A thin bar with a point down at each end, in full color as far as its tasks are finished.
/// With `edged` the rest has an edge, because the planned dates behind it are as gray as it is.
fn summary([left, width]: [f32; 2], middle: f32, done: f32, edged: bool, out: &mut Vec<Primitive>) {
    let top = middle - SUMMARY;
    let bottom = top + SUMMARY;
    let right = left + width;
    if edged {
        let paint = Paint {
            done: PaintRole::Summary,
            open: PaintRole::SummaryOpen,
            edge: EDGE,
        };
        filled([left, top, width, SUMMARY], done, paint, out);
    } else {
        out.push(rect(left, top, width, SUMMARY, PaintRole::SummaryOpen));
        if done > 0.0 {
            out.push(rect(left, top, width * done, SUMMARY, PaintRole::Summary));
        }
    }
    let point = POINT.min(width / 2.0);
    let end = if done < 1.0 && !edged {
        PaintRole::SummaryOpen
    } else {
        PaintRole::Summary
    };
    let start = if done > 0.0 { PaintRole::Summary } else { end };
    for (points, role) in [
        (vec![[left, bottom + POINT], [left + point, bottom]], start),
        (vec![[right - point, bottom], [right, bottom + POINT]], end),
    ] {
        out.push(Primitive::Area {
            points,
            base: bottom,
            role,
        });
    }
}

/// How the bar of a task is painted.
#[derive(Clone, Copy)]
struct Paint {
    done: PaintRole,
    open: PaintRole,
    edge: f32,
}

/// A bar in full color as far as the task is finished, and pale with an edge behind that.
fn filled([left, top, width, height]: [f32; 4], done: f32, paint: Paint, out: &mut Vec<Primitive>) {
    out.push(rect(left, top, width, height, paint.done));
    let inside = width - 2.0 * paint.edge;
    let rest = inside * (1.0 - done);
    if rest > 0.0 {
        out.push(rect(
            left + paint.edge + inside - rest,
            top + paint.edge,
            rest,
            height - 2.0 * paint.edge,
            paint.open,
        ));
    }
}

/// The corners of a line from `start` to `end`. `out` and `into` say on which side of its task the
/// line leaves and arrives: -1 left, 1 right.
fn route(start: [f32; 2], end: [f32; 2], out: f32, into: f32, row_height: f32) -> Vec<[f32; 2]> {
    let ([x0, y0], [x3, y3]) = (start, end);
    let (x1, x2) = (x0 + out * STUB, x3 + into * STUB);
    let turn = if out == into {
        // Both on the same side: one upright part beyond both.
        Some(if out < 0.0 { x1.min(x2) } else { x1.max(x2) })
    } else {
        // Straight across only if the line need not turn back.
        ((x2 - x1) * out >= 0.0).then_some(x1)
    };
    match turn {
        Some(x) => vec![start, [x, y0], [x, y3], end],
        None => {
            // Back between the two rows next to the first task.
            let between = y0 + (y3 - y0).signum() * row_height / 2.0;
            vec![start, [x1, y0], [x1, between], [x2, between], [x2, y3], end]
        }
    }
}

/// The corners of the line of a dependency of the task at position `to` on the one at `from`, if
/// both are shown. Its last part points at the second task.
pub fn line_of(
    schedule: &[Scheduled],
    row_of: &[Option<usize>],
    [from, to]: [usize; 2],
    kind: DependencyKind,
    frame: &Frame,
) -> Option<Vec<[f32; 2]>> {
    let row = |task: usize| row_of.get(task).copied().flatten();
    let mark = |task: usize| schedule.get(task).and_then(|t| ends(t, frame));
    let (first, second) = (mark(from)?, mark(to)?);
    let (leaves, arrives) = match kind {
        DependencyKind::FinishToStart => (1.0, -1.0),
        DependencyKind::StartToStart => (-1.0, -1.0),
        DependencyKind::FinishToFinish => (1.0, 1.0),
        DependencyKind::StartToFinish => (-1.0, 1.0),
    };
    let at = |ends: [f32; 2], side: f32, row: usize| {
        let x = if side < 0.0 { ends[0] } else { ends[1] };
        [x, frame.y(row) + frame.row_height / 2.0]
    };
    let start = at(first, leaves, row(from)?);
    let end = at(second, arrives, row(to)?);
    if kind == DependencyKind::FinishToStart {
        let shown = schedule.get(to)?.kind;
        if let Some(points) = over(start, end[1], second, shown, frame) {
            return Some(points);
        }
    }
    Some(route(start, end, leaves, arrives, frame.row_height))
}

/// The line with at most one bend from the end of a task to the upper or lower edge of a later one, near
/// its start; `None` where the second one starts before the first one ends.
fn over(
    start: [f32; 2],
    middle: f32,
    second: [f32; 2],
    kind: Kind,
    frame: &Frame,
) -> Option<Vec<[f32; 2]>> {
    let ([x0, y0], [left, right]) = (start, second);
    let x = if kind == Kind::Milestone {
        // One at the very end of the first task is straight below or above it.
        Some(f32::midpoint(left, right)).filter(|&x| x >= x0 - 0.5)
    } else {
        // Not at the very edge, where the head would hang over; in the middle of a very short bar.
        let behind = left + INTO;
        let short = behind + ARROW_HALF > right;
        let x = if short {
            f32::midpoint(left, right)
        } else {
            behind
        };
        (left >= x0 - 0.5).then_some(x)
    }?;
    let down = middle > y0;
    let half = match kind {
        Kind::Milestone => frame.bar_height / 2.0 - 1.0,
        Kind::Summary if down => SUMMARY,
        Kind::Summary => 0.0,
        Kind::Task | Kind::Unscheduled => frame.bar_height / 2.0,
    };
    let edge = if down { middle - half } else { middle + half };
    Some(vec![start, [x, y0], [x, edge]])
}

/// The head of an arrow at the last of `points`.
fn head(points: &[[f32; 2]], role: PaintRole) -> Option<Primitive> {
    let [.., before, end] = points else {
        return None;
    };
    let ([x, y], along) = (*end, [end[0] - before[0], end[1] - before[1]]);
    let (upper, lower) = if along[1] == 0.0 {
        let back = x - ARROW.copysign(along[0]);
        (
            vec![[back, y - ARROW_HALF], [x, y]],
            vec![[back, y + ARROW_HALF], [x, y]],
        )
    } else {
        let back = y - ARROW.copysign(along[1]);
        let corners = [x - ARROW_HALF, x, x + ARROW_HALF];
        (
            corners.map(|x| [x, back]).to_vec(),
            vec![[corners[0], back], [x, y], [corners[2], back]],
        )
    };
    Some(Primitive::Ribbon { upper, lower, role })
}

fn dependencies(
    plan: &Plan,
    schedule: &[Scheduled],
    row_of: &[Option<usize>],
    shown: &std::ops::Range<usize>,
    frame: &Frame,
    look: &Look<'_>,
    out: &mut Vec<Primitive>,
) {
    // Critical lines come last, so that no other line covers them.
    let mut above = Vec::new();
    let row = |task: usize| row_of.get(task).copied().flatten();
    for (dependency, &[from, to]) in plan.dependencies().iter().zip(plan.links()) {
        let (Some(a), Some(b)) = (row(from), row(to)) else {
            continue;
        };
        if a.max(b) < shown.start || a.min(b) >= shown.end {
            continue;
        }
        let kind = dependency.dependency_kind();
        let Some(points) = line_of(schedule, row_of, [from, to], kind, frame) else {
            continue;
        };
        let beyond = |p: &[f32; 2]| p[0] > frame.width;
        if points.iter().all(|p| p[0] < 0.0) || points.iter().all(beyond) {
            continue;
        }
        let critical = look
            .critical
            .is_some_and(|c| c.links.contains(dependency.id()));
        // Wider too, so that it shows without color.
        let (width, role, out) = if critical {
            (1.5, PaintRole::Critical, &mut above)
        } else {
            (1.0, PaintRole::Dependency, &mut *out)
        };
        let head = head(&points, role);
        out.push(line(points, width, role));
        out.extend(head);
    }
    out.append(&mut above);
}

#[cfg(test)]
mod tests {
    use super::route;

    #[test]
    fn gnt022_a_line_that_would_turn_back_goes_between_the_rows() {
        let forward = route([10.0, 14.0], [60.0, 42.0], 1.0, -1.0, 28.0);
        let expected = [[10.0, 14.0], [18.0, 14.0], [18.0, 42.0], [60.0, 42.0]];
        assert_eq!(forward, expected);
        let back = route([60.0, 42.0], [10.0, 14.0], 1.0, -1.0, 28.0);
        let expected = [
            [60.0, 42.0],
            [68.0, 42.0],
            [68.0, 28.0],
            [2.0, 28.0],
            [2.0, 14.0],
            [10.0, 14.0],
        ];
        assert_eq!(back, expected);
        let starts = route([60.0, 14.0], [10.0, 42.0], -1.0, -1.0, 28.0);
        assert_eq!(starts[1..3], [[2.0, 14.0], [2.0, 42.0]]);
    }
}
