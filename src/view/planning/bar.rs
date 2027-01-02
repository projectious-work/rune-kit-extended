//! What editing adds to the view: its line of actions, its message and the shapes of grips and
//! previews.

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{El, Icon, col, row, text};
use rune_kit::{Kit, glyphs};

use super::arranging::Aim;
use super::common::{is_narrow, sign_button};
use super::detailing::Detail;
use super::edit::{Action, Draft, Notice};
use super::link::Link;
use super::parts::button;
use super::state::GanttState;
use super::words;
use crate::model::base::{Id, effort};
use crate::model::plan::{
    Dependency, DependencyKind, Frame, Kind, PlanChange, constraint_mark, deadline_mark, line_of,
};
use crate::model::plot::{MarkerShape, PaintRole, Primitive, StrokePattern};
use crate::view::messages::fill;
use crate::view::patterns::{FoldedToolbar, ToolItem};
use crate::view::tokens::{caption, measures};

/// The size of the sign of a handle or grip.
const SIGN: f32 = 8.0;

/// The least width of the line's text, in heights of a row.
const HINT_ROWS: f32 = 8.0;

type Press<S> = Box<dyn Fn(&Link<S>, &mut S, &mut rune::Tx)>;

/// A button of an action in progress: its name in the key, its label, its sign where it shows that
/// alone, and what it does.
type Entry<S> = (&'static str, String, Option<&'static Icon>, Press<S>);

/// An action that can start: its name in the key, its label and its key.
type Start<'a> = (&'static str, &'a str, String, Action);

/// The actions that can start with the current task, or without one: the frequent ones, which stand
/// in the line, and those in its menu.
fn starts<S>(link: &Link<S>, any: bool) -> [Vec<Start<'_>>; 2] {
    let (messages, details, tree) = (&link.messages, &link.details, &link.tree);
    let own = |name, label, key: &str, action| -> Start<'_> { (name, label, key.into(), action) };
    let milestone = own(
        "milestone",
        &tree.new_milestone,
        &tree.milestone_key,
        Action::NewMilestone,
    );
    let mut frequent = Vec::new();
    if link.structured {
        frequent.push(own("new", &tree.new_task, "N", Action::New));
        if !any {
            return [frequent, vec![milestone]];
        }
        frequent.push(own("rename", &tree.rename, "R", Action::Rename));
    }
    frequent.extend([
        own("move", &messages.gantt_move, "M", Action::Move),
        own(
            "progress",
            &messages.gantt_change_progress,
            "P",
            Action::Progress,
        ),
        own("link", &messages.gantt_link, "L", Action::Link),
    ]);
    let mut rest = vec![
        own("start", &messages.gantt_change_start, "S", Action::Start),
        own("end", &messages.gantt_change_end, "E", Action::End),
    ];
    let unlink = if link.structured {
        "U"
    } else {
        &messages.gantt_delete_key
    };
    rest.push(own(
        "unlink",
        &messages.gantt_unlink,
        unlink,
        Action::Unlink,
    ));
    if link.structured {
        let arrow = |arrow: &str| format!("{}{arrow}", tree.arrange_key);
        rest.push(milestone);
        rest.extend([
            ("deeper", &*tree.deeper, arrow("→"), Action::Deeper),
            ("higher", &*tree.higher, arrow("←"), Action::Higher),
            ("earlier", &*tree.earlier, arrow("↑"), Action::Earlier),
            ("later", &*tree.later, arrow("↓"), Action::Later),
        ]);
    }
    if link.detailed {
        rest.extend([
            own("split", &details.split, "X", Action::Split),
            own("join", &details.join, "J", Action::Join),
            own("deadline", &details.set_deadline, "D", Action::Deadline),
            own(
                "constraint",
                &details.set_constraint,
                "C",
                Action::Constraint,
            ),
        ]);
    }
    if link.structured {
        let key = &messages.gantt_delete_key;
        rest.push(own("delete", &tree.delete, key, Action::Delete));
    }
    [frequent, rest]
}

/// The keys of the actions that the view offers.
pub(super) fn keys<S>(link: &Link<S>) -> String {
    let keys = if link.structured {
        &link.tree.keys
    } else {
        &link.messages.gantt_edit_keys
    };
    if link.detailed {
        format!("{keys}, {}", link.details.keys)
    } else {
        keys.clone()
    }
}

/// The buttons of an action on a detail.
fn detail_steps<S: 'static>(detail: &Detail, link: &Link<S>) -> Vec<Entry<S>> {
    let (messages, details) = (&link.messages, &link.details);
    let entry =
        |name, label: &str, press: Press<S>| -> Entry<S> { (name, label.into(), None, press) };
    let sign = |name, label: &str, icon, press: Press<S>| -> Entry<S> {
        (name, label.into(), Some(icon), press)
    };
    let (back, on) = (&glyphs::CHEVRON_LEFT, &glyphs::CHEVRON_RIGHT);
    let step = |by: i64| -> Press<S> { Box::new(move |link, s, tx| link.step(s, by, false, tx)) };
    let turn = |by: i64| -> Press<S> { Box::new(move |link, s, tx| link.turn(s, by, tx)) };
    if matches!(detail, Detail::Join { .. }) {
        return vec![
            sign("previous", &messages.gantt_previous, back, step(-1)),
            sign("next", &messages.gantt_next, on, step(1)),
        ];
    }
    let mut out = vec![
        sign("less", &messages.gantt_earlier, back, step(-1)),
        sign("more", &messages.gantt_later, on, step(1)),
    ];
    match detail {
        Detail::Split { .. } => {
            out.push(entry("shorter", &details.shorter, turn(1)));
            out.push(entry("longer", &details.longer, turn(-1)));
        }
        Detail::Constraint { .. } => out.push(entry("type", &messages.gantt_type, turn(1))),
        Detail::Deadline { .. } | Detail::Join { .. } => {}
    }
    if !matches!(detail, Detail::Split { .. }) {
        let clear: Press<S> = Box::new(|link, s, tx| link.clear(s, tx));
        out.push(entry("clear", &details.clear, clear));
    }
    out
}

/// The buttons of an action in progress, for a pointer that does not drag.
fn steps<S: 'static>(draft: &Draft, link: &Link<S>) -> Vec<Entry<S>> {
    let messages = &link.messages;
    let step = |name, label: &str, icon, by: i64| -> Entry<S> {
        let press: Press<S> = Box::new(move |link, s, tx| link.step(s, by, false, tx));
        (name, label.to_owned(), Some(icon), press)
    };
    let (back, on) = (&glyphs::CHEVRON_LEFT, &glyphs::CHEVRON_RIGHT);
    let mut out = match draft {
        Draft::Time { .. } => vec![
            step("less", &messages.gantt_earlier, back, -1),
            step("more", &messages.gantt_later, on, 1),
        ],
        Draft::Progress { .. } => vec![
            step("less", &messages.gantt_less, &glyphs::MINUS, -1),
            step("more", &messages.gantt_more, &glyphs::PLUS, 1),
        ],
        Draft::Detail(detail) => detail_steps(detail, link),
        Draft::Link { .. } | Draft::Unlink { .. } => vec![
            step("previous", &messages.gantt_previous, back, -1),
            step("next", &messages.gantt_next, on, 1),
        ],
        Draft::Name(_) | Draft::Carry(_) => Vec::new(),
    };
    if matches!(draft, Draft::Link { .. }) {
        let press: Press<S> = Box::new(|link, s, tx| link.retype(s, 1, tx));
        out.push(("type", messages.gantt_type.clone(), None, press));
    }
    let apply: Press<S> = Box::new(|link, s, tx| link.apply(s, tx));
    let cancel: Press<S> = Box::new(|link, s, tx| {
        link.cancel(s, tx);
    });
    out.push(("apply", messages.gantt_apply.clone(), None, apply));
    out.push(("cancel", messages.gantt_cancel.clone(), None, cancel));
    out
}

/// What can be done with the current task: the frequent actions and a menu of the others with their
/// keys. While one is in progress, its steps and its preview; without a task, how to begin.
pub(super) fn edit_line<S: 'static>(
    link: &Link<S>,
    state: &GanttState,
    kit: &Kit,
    layer: &mut Vec<El>,
) -> El {
    let messages = &link.messages;
    let layout = measures(kit);
    let line = || {
        row()
            .key(format!("{}/edit/line", state.key))
            .self_stretch()
            // The same with and without buttons, so that the plan does not move.
            .min_h(layout.size.row.max(layout.target))
            .items_center()
            .gap(layout.space.related)
    };
    let said = words::preview(state, &link.text(messages));
    let Some(said) = said else {
        if state.current().is_some() {
            return line().child(actions(link, state, kit, layer).grow(1.0));
        }
        let choose = text(messages.gantt_choose.clone())
            .readable(kit)
            .key(format!("{}/edit/choose", state.key))
            .font(caption(kit))
            .color(kit.c.text_muted)
            .wrap();
        if !link.structured {
            return line().child(choose.grow(1.0).min_w(0.0));
        }
        // The first task of a plan has none before it.
        let new = actions(link, state, kit, layer);
        if is_narrow(state.wide, kit) {
            // Beside the buttons there is no room for the words.
            let both = col().gap(layout.space.related).grow(1.0).min_w(0.0);
            return line().child(both.child(choose).child(new.self_stretch()));
        }
        let new = new.min_w(HINT_ROWS * layout.size.row);
        return line().child(new).child(choose.grow(1.0).min_w(0.0));
    };
    let said = text(said)
        .readable(kit)
        .key(format!("{}/preview", state.key))
        .font(caption(kit))
        .color(kit.c.text_base);
    // A drag has no buttons: nobody can press them.
    let held = state.grab.is_some() || state.carried().is_some();
    let entries = match state.draft.as_ref().filter(|_| !held) {
        Some(draft) => steps(draft, link),
        None => return line().child(said.wrap().grow(1.0).min_w(0.0)),
    };
    let buttons = entries.into_iter().map(|(name, label, sign, press)| {
        let link = link.clone();
        let key = format!("{}/toolbar/{name}", state.key);
        let press = move |s: &mut S, tx: &mut rune::Tx| press(&link, s, tx);
        match sign {
            Some(sign) => sign_button(kit, sign, &label, key, true, press),
            // One button stands out: the one that ends the action.
            None if name == "apply" => button(kit, &label, key, Some(true), true, press),
            None => button(kit, &label, key, None, true, press),
        }
    });
    let escape = link.clone();
    let buttons = row()
        .key(format!("{}/edit", state.key))
        .role("toolbar")
        .label(messages.gantt_edit_bar.clone())
        .items_center()
        .flex_wrap()
        .gap(layout.space.related)
        .on_key(move |s: &mut S, event, tx| event.key == rune::Key::Escape && escape.cancel(s, tx))
        .children(buttons.collect::<Vec<_>>());
    if is_narrow(state.wide, kit) {
        // The text has a line of its own, so that it can be read whole.
        let both = col().gap(layout.space.related).grow(1.0).min_w(0.0);
        return line().child(both.child(said.wrap()).child(buttons));
    }
    line()
        .flex_wrap()
        .child(buttons)
        .child(said.grow(1.0).truncate().min_w(HINT_ROWS * layout.size.row))
}

/// The actions that can start with the current task.
fn actions<S: 'static>(link: &Link<S>, state: &GanttState, kit: &Kit, layer: &mut Vec<El>) -> El {
    let (get, get_mut) = (Rc::clone(&link.get), Rc::clone(&link.get_mut));
    let mut tools = FoldedToolbar::new(
        link.messages.gantt_edit_bar.clone(),
        move |s: &S| &get(s).edits,
        move |s: &mut S| &mut get_mut(s).edits,
    );
    let any = state.current().is_some();
    let [frequent, rest] = starts(link, any);
    for (name, label, key, _) in frequent {
        tools = tools.item(ToolItem::action(Id::new(name), label).shortcut(key));
    }
    for (name, label, key, _) in rest {
        tools = tools.item(
            ToolItem::action(Id::new(name), label)
                .shortcut(key)
                .in_menu(),
        );
    }
    let link = link.clone();
    #[cfg(feature = "stories")]
    let tools = if link.still { tools.still() } else { tools };
    let tools = tools.on_choose(move |s: &mut S, id, tx| {
        let action = starts(&link, any)
            .into_iter()
            .flatten()
            .find(|start| start.0 == id.as_str());
        if let Some((.., action)) = action {
            link.begin(s, action, tx);
        }
    });
    tools.build_of(&state.edits, kit, layer)
}

/// Why a change was not made, until it is dismissed. Its role makes it heard at once.
pub(super) fn notice<S: 'static>(link: &Link<S>, state: &GanttState, kit: &Kit) -> Option<El> {
    let messages = &link.messages;
    let said = match state.notice.as_ref()? {
        Notice::Rejected { title, reason, .. } => fill(
            &messages.gantt_rejected,
            &[("title", &effort::name(title)), ("reason", reason)],
        ),
        Notice::Refused(refusal) => words::refusal(state, refusal, &link.text(messages)),
    };
    let said = effort::brief(said);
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
        .readable(kit)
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
    let ends = [state.drawn().position(from)?, state.drawn().position(to)?];
    line_of(state.schedule(), state.row_of(), ends, kind, frame)
}

fn dependency_line(state: &GanttState, frame: &Frame, d: &Dependency) -> Option<Vec<[f32; 2]>> {
    link_line(state, frame, (d.from(), d.to()), d.dependency_kind())
}

/// The preview of a detail: the parts of the task, its flag or its bracket.
fn detail(state: &GanttState, detail: &Detail, frame: &Frame, out: &mut Vec<Primitive>) {
    let Some(at) = state.drawn().position(detail.task()) else {
        return;
    };
    let Some(row) = state.row_of().get(at).copied().flatten() else {
        return;
    };
    let kind = state.schedule()[at].kind;
    match detail {
        Detail::Split { .. } | Detail::Join { .. } => {
            let parts = detail.parts().map_or_else(Vec::new, |parts| parts.worked());
            for part in parts {
                let span = words::span(part, state.zone());
                let ends = [frame.x(span.start_ms), frame.x(span.end_ms)];
                out.push(outline(ends, frame.y(row), frame, kind));
            }
        }
        Detail::Deadline { value, .. } => {
            let mark = value.map(|day| deadline_mark(day, kind, row, frame, PaintRole::Preview));
            out.extend(mark.into_iter().flatten());
        }
        Detail::Constraint { .. } => {
            let of = detail.constraint();
            let mark = of.map(|of| constraint_mark(of, kind, row, frame, PaintRole::Preview));
            out.extend(mark.into_iter().flatten());
        }
    }
}

/// The preview of the action in progress.
fn preview(state: &GanttState, frame: &Frame, out: &mut Vec<Primitive>) {
    let place = |task: &Id| {
        let at = state.drawn().position(task)?;
        let row = state.row_of().get(at).copied().flatten()?;
        Some((at, frame.y(row)))
    };
    match &state.draft {
        // The title is written in its row.
        None | Some(Draft::Name(_)) => {}
        Some(Draft::Carry(carried)) => {
            if let Some(Aim::Above { row, .. }) = carried.aim {
                let y = frame.y(row);
                let line = vec![[0.0, y], [frame.width, y]];
                out.push(stroke(line, 2.0, StrokePattern::Solid, PaintRole::Preview));
            }
        }
        Some(Draft::Detail(changed)) => detail(state, changed, frame, out),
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
    let id = state.drawn().tasks()[at].id();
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
