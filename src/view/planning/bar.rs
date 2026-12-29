//! What editing adds to the view: its line of actions, its message and the shapes of grips and
//! previews.

use rune::{El, row, text};
use rune_kit::Kit;

use super::edit::{Action, Draft, Notice};
use super::link::Link;
use super::parts::button;
use super::state::GanttState;
use super::words;
use crate::model::base::Id;
use crate::model::plan::{Dependency, DependencyKind, Frame, Kind, PlanChange, line_of};
use crate::model::plot::{MarkerShape, PaintRole, Primitive, StrokePattern};
use crate::view::messages::{Messages, fill};
use crate::view::tokens::{caption, measures};

/// The size of the sign of a handle or grip.
const SIGN: f32 = 8.0;

/// The least width of the line's text, in heights of a row.
const HINT_ROWS: f32 = 8.0;

type Press<S> = Box<dyn Fn(&Link<S>, &mut S, &mut rune::Tx)>;

/// A button of the line: its name in the key, its label and what it does.
type Entry<S> = (&'static str, String, Press<S>);

fn starts<S: 'static>(messages: &Messages) -> Vec<Entry<S>> {
    let entry = |name, label: &str, action: Action| -> Entry<S> {
        let press: Press<S> = Box::new(move |link, s, tx| link.begin(s, action, tx));
        (name, label.to_owned(), press)
    };
    vec![
        entry("edit/move", &messages.gantt_move, Action::Move),
        entry("edit/start", &messages.gantt_change_start, Action::Start),
        entry("edit/end", &messages.gantt_change_end, Action::End),
        entry(
            "edit/progress",
            &messages.gantt_change_progress,
            Action::Progress,
        ),
        entry("edit/link", &messages.gantt_link, Action::Link),
        entry("edit/unlink", &messages.gantt_unlink, Action::Unlink),
    ]
}

/// The buttons of an action in progress, for a pointer that does not drag.
fn steps<S: 'static>(draft: &Draft, messages: &Messages) -> Vec<Entry<S>> {
    let step = |name, label: &str, by: i64| -> Entry<S> {
        let press: Press<S> = Box::new(move |link, s, tx| link.step(s, by, false, tx));
        (name, label.to_owned(), press)
    };
    let mut out = match draft {
        Draft::Time { .. } => vec![
            step("less", &messages.gantt_earlier, -1),
            step("more", &messages.gantt_later, 1),
        ],
        Draft::Progress { .. } => vec![
            step("less", &messages.gantt_less, -1),
            step("more", &messages.gantt_more, 1),
        ],
        Draft::Link { .. } | Draft::Unlink { .. } => vec![
            step("previous", &messages.gantt_previous, -1),
            step("next", &messages.gantt_next, 1),
        ],
    };
    if matches!(draft, Draft::Link { .. }) {
        let press: Press<S> = Box::new(|link, s, tx| link.retype(s, 1, tx));
        out.push(("type", messages.gantt_type.clone(), press));
    }
    let apply: Press<S> = Box::new(|link, s, tx| link.apply(s, tx));
    let cancel: Press<S> = Box::new(|link, s, tx| {
        link.cancel(s, tx);
    });
    out.push(("apply", messages.gantt_apply.clone(), apply));
    out.push(("cancel", messages.gantt_cancel.clone(), cancel));
    out
}

/// The preview of the action in progress, or the keys, and the buttons.
pub(super) fn edit_line<S: 'static>(link: &Link<S>, state: &GanttState, kit: &Kit) -> El {
    let messages = &link.messages;
    let layout = measures(kit);
    let preview = words::preview(state, messages, &link.dates);
    let color = if preview.is_some() {
        kit.c.text_base
    } else {
        kit.c.text_muted
    };
    let said = text(preview.unwrap_or_else(|| messages.gantt_edit_keys.clone()))
        .key(format!("{}/preview", state.key))
        .font(caption(kit))
        .color(color)
        .grow(1.0);
    let said = if kit.touch_controls() {
        // A finger needs large buttons, which leave no room beside them.
        said.w_full().wrap()
    } else {
        // Where the buttons leave less, the line wraps and the text has one of its own.
        said.truncate().min_w(HINT_ROWS * layout.size.row)
    };
    // A drag keeps the buttons as they were, so that nothing moves under the pointer.
    let held = state.grab.is_some();
    let entries = match state.draft.as_ref().filter(|_| !held) {
        Some(draft) => steps(draft, messages),
        None => starts(messages),
    };
    let live = held || state.draft.is_some() || state.current().is_some();
    let buttons = entries.into_iter().map(|(name, label, press)| {
        let link = link.clone();
        let key = format!("{}/toolbar/{name}", state.key);
        button(kit, &label, key, None, live, move |s: &mut S, tx| {
            press(&link, s, tx);
        })
    });
    let escape = link.clone();
    row()
        .key(format!("{}/edit", state.key))
        .role("toolbar")
        .label(messages.gantt_edit_bar.clone())
        .self_stretch()
        .min_h(layout.size.row)
        .items_center()
        .flex_wrap()
        .gap(layout.space.related)
        .on_key(move |s: &mut S, event, tx| event.key == rune::Key::Escape && escape.cancel(s, tx))
        .child(said)
        .children(buttons.collect::<Vec<_>>())
}

/// Why a change was not made, until it is dismissed. Its role makes it heard at once.
pub(super) fn notice<S: 'static>(link: &Link<S>, state: &GanttState, kit: &Kit) -> Option<El> {
    let messages = &link.messages;
    let said = match state.notice.as_ref()? {
        Notice::Rejected { task, reason } => fill(
            &messages.gantt_rejected,
            &[("title", words::title(state, task)), ("reason", reason)],
        ),
        Notice::Refused(refusal) => words::refusal(state, refusal, messages),
    };
    let layout = measures(kit);
    let dismiss = link.clone();
    let dismiss = button(
        kit,
        &messages.gantt_dismiss,
        format!("{}/notice/dismiss", state.key),
        None,
        true,
        move |s: &mut S, tx| {
            dismiss.state(s).notice = None;
            tx.focus(format!("{}/grid", dismiss.state(s).key), false);
        },
    );
    let line = text(said.clone())
        .font(caption(kit))
        .color(kit.c.danger.fg)
        .wrap()
        .grow(1.0)
        .min_w(0.0)
        .a11y_hidden();
    let message = row()
        .key(format!("{}/notice", state.key))
        .role("alert")
        .label(said)
        .grow(1.0)
        .min_w(0.0)
        .child(line);
    Some(
        row()
            .key(format!("{}/message", state.key))
            .self_stretch()
            .items_center()
            .gap(layout.space.related)
            .child(message)
            .child(dismiss),
    )
}

fn stroke(points: Vec<[f32; 2]>, width: f32, pattern: StrokePattern, role: PaintRole) -> Primitive {
    Primitive::Polyline {
        points,
        width,
        pattern,
        role,
    }
}

/// The outline of a mark from `left` to `right` in the row whose top is `top`.
fn outline([left, right]: [f32; 2], top: f32, frame: &Frame, kind: Kind) -> Primitive {
    let middle = top + frame.row_height / 2.0;
    let half = frame.bar_height / 2.0;
    let points = if kind == Kind::Milestone {
        let x = f32::midpoint(left, right);
        vec![
            [x, middle - half],
            [x + half, middle],
            [x, middle + half],
            [x - half, middle],
            [x, middle - half],
        ]
    } else {
        let right = right.max(left + 2.0);
        let (y0, y1) = (middle - half, middle + half);
        vec![[left, y0], [right, y0], [right, y1], [left, y1], [left, y0]]
    };
    stroke(points, 2.0, StrokePattern::Solid, PaintRole::Preview)
}

/// The line of a dependency between two tasks of the plan, if both are shown.
fn link_line(
    state: &GanttState,
    frame: &Frame,
    (from, to): (&Id, &Id),
    kind: DependencyKind,
) -> Option<Vec<[f32; 2]>> {
    let ends = [state.plan().position(from)?, state.plan().position(to)?];
    Some(line_of(state.schedule(), state.row_of(), ends, kind, frame)?.0)
}

fn dependency_line(state: &GanttState, frame: &Frame, d: &Dependency) -> Option<Vec<[f32; 2]>> {
    link_line(state, frame, (d.from(), d.to()), d.dependency_kind())
}

/// The preview of the action in progress.
fn preview(state: &GanttState, frame: &Frame, out: &mut Vec<Primitive>) {
    let place = |task: &Id| {
        let at = state.plan().position(task)?;
        let row = state.row_of().get(at).copied().flatten()?;
        Some((at, frame.y(row)))
    };
    match &state.draft {
        None => {}
        Some(Draft::Time { .. }) => {
            if let Some((task, after)) = state.preview()
                && let Some((at, top)) = place(task)
            {
                let span = words::span(after, state.zone());
                let ends = [frame.x(span.start_ms), frame.x(span.end_ms)];
                out.push(outline(ends, top, frame, state.schedule()[at].kind));
            }
        }
        Some(Draft::Progress { task, value, .. }) => {
            if let Some((at, top)) = place(task)
                && let Some([left, right]) = crate::model::plan::ends(&state.schedule()[at], frame)
            {
                let x = left + (right - left) * *value as f32;
                let y = top + (frame.row_height + frame.bar_height) / 2.0;
                out.push(outline([left, right], top, frame, Kind::Task));
                out.push(Primitive::Rect {
                    rect: [left, y, x - left, 3.0],
                    role: PaintRole::Preview,
                });
            }
        }
        Some(Draft::Link {
            from,
            to,
            kind,
            tip,
        }) => {
            let line = match (to, tip) {
                (Some(to), _) => link_line(state, frame, (from, to), *kind),
                (None, Some(tip)) => place(from).and_then(|(at, top)| {
                    let [left, right] = crate::model::plan::ends(&state.schedule()[at], frame)?;
                    let from_end = matches!(
                        kind,
                        DependencyKind::FinishToStart | DependencyKind::FinishToFinish
                    );
                    let x = if from_end { right } else { left };
                    Some(vec![[x, top + frame.row_height / 2.0], *tip])
                }),
                (None, None) => None,
            };
            if let Some(points) = line {
                out.push(stroke(
                    points,
                    2.0,
                    StrokePattern::Dashed,
                    PaintRole::Preview,
                ));
            }
        }
        Some(Draft::Unlink { choices, at }) => {
            if let Some(points) = choices
                .get(*at)
                .and_then(|d| dependency_line(state, frame, d))
            {
                out.push(stroke(
                    points,
                    3.0,
                    StrokePattern::Solid,
                    PaintRole::Preview,
                ));
            }
        }
    }
}

/// The grips of the current task, which show where a drag changes what (`GED-040`).
fn grips<S: 'static>(link: &Link<S>, state: &GanttState, frame: &Frame, out: &mut Vec<Primitive>) {
    let Some(row) = state.current_row() else {
        return;
    };
    let at = state.rows()[row];
    let id = state.plan().tasks()[at].id();
    let Some(zones) = link.grips(state, frame, at) else {
        return;
    };
    if state.waiting(id) || state.schedule()[at].kind == Kind::Unscheduled {
        return;
    }
    let middle = frame.y(row) + frame.row_height / 2.0;
    let free = state.refuses(Action::Start, id, &link.locked).is_none();
    let [a, b] = zones.body();
    if zones.resizes() && free {
        for x in [a - 4.0, b + 2.0] {
            out.push(Primitive::Rect {
                rect: [x, middle - frame.bar_height / 2.0, 2.0, frame.bar_height],
                role: PaintRole::Preview,
            });
        }
    }
    let reach = 1.25 * frame.row_height;
    for x in [a - reach, b + reach] {
        out.push(Primitive::Marker {
            at: [x, middle],
            size: SIGN,
            shape: MarkerShape::Circle,
            role: PaintRole::Preview,
        });
    }
    if let Some(x) = zones.progress().filter(|_| free) {
        out.push(Primitive::Marker {
            at: [x, middle + frame.bar_height / 2.0],
            size: SIGN,
            shape: MarkerShape::Triangle,
            role: PaintRole::Preview,
        });
    }
}

/// The shapes above the plan: proposed and deleted lines that wait, grips and the preview.
pub(super) fn marks<S: 'static>(
    link: &Link<S>,
    state: &GanttState,
    frame: &Frame,
) -> Vec<Primitive> {
    let mut out = Vec::new();
    for proposal in state.proposals() {
        let (PlanChange::Link(d) | PlanChange::Unlink(d)) = &proposal.change else {
            continue;
        };
        if let Some(points) = dependency_line(state, frame, d) {
            out.push(stroke(
                points,
                2.0,
                StrokePattern::Dashed,
                PaintRole::Pending,
            ));
        }
    }
    if link.editable {
        if state.draft.is_none() {
            grips(link, state, frame, &mut out);
        }
        preview(state, frame, &mut out);
    }
    out
}
