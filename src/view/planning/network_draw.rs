//! The boxes and lines of a network view (`TNW-020`, `TNW-021`).

use crate::view::tokens::Readable;
use rune::{El, col, el, icon, row, text};
use rune_kit::{Kit, glyphs};

use super::common::waiting_outline;
use super::network::Ties;
use super::network_state::{NetworkState, TITLE_ZOOM};
use super::network_text::{short_when, sign, task_name};
use super::parts::words;
use crate::model::base::effort;
use crate::model::plan::{Kind, NetworkStep};
use crate::view::messages::fill;
use crate::view::render::{Arrow, clipped};
use crate::view::tokens::{ArrowTip, ChartTokens, PlanningTokens, edged, measures};

/// The zoom from which a box has its dates and a line its sign.
const DETAIL_ZOOM: f32 = 0.8;
/// How much of their color the lines keep that the selection does not touch.
const ASIDE: f32 = 0.4;

/// The title of a task with the sign of its kind, which does not depend on color.
pub(super) fn title(state: &NetworkState, at: usize) -> String {
    let kind = match state.schedule()[at].kind {
        Kind::Milestone => "◆ ",
        Kind::Summary => "Σ ",
        _ => "",
    };
    format!("{kind}{}", effort::name(state.plan().tasks()[at].title()))
}

/// How much of a task is done; nothing for a milestone, which is a point in time.
pub(super) fn done<S>(link: &Ties<S>, state: &NetworkState, at: usize) -> String {
    let scheduled = &state.schedule()[at];
    if scheduled.kind == Kind::Milestone {
        return String::new();
    }
    let progress = format!("{:.0}", scheduled.progress * 100.0);
    fill(&link.messages.network_done, &[("progress", &progress)])
}

/// The sign of a critical task.
pub(super) fn warning(kit: &Kit) -> El {
    let color = kit.ext::<PlanningTokens>().conflict;
    icon(&glyphs::WARNING, measures(kit).icon.regular)
        .color(color)
        .a11y_hidden()
}

/// The box of the task of a node, where the view stands: its title, below it when it is and, at
/// the right, how much of it is done.
pub(super) fn node_el<S>(link: &Ties<S>, state: &NetworkState, kit: &Kit, node: usize) -> El {
    let layout = measures(kit);
    let tokens = kit.ext::<PlanningTokens>();
    let net = state.net();
    let zoom = state.zoom();
    let [x, y, w, h] = net.rect(node, &state.frame());
    let at = net.nodes()[node].task;
    let id = state.plan().tasks()[at].id();
    let critical = state.critical().tasks.contains(id);
    let selected = state.current() == Some(id);
    let (width, color) = if selected {
        (layout.shape.line_strong, kit.c.border_focus)
    } else if critical {
        (layout.shape.line_strong, tokens.conflict)
    } else {
        (layout.shape.line, kit.c.border_base)
    };
    let frame = col()
        .key(format!("{}/task/{id}", state.key))
        .role("option")
        .label(task_name(state, at, &link.messages, &link.dates))
        .a11y_selected(selected)
        .focusable(false)
        .size(w, h)
        .fill(kit.c.layer_01)
        .border(width, color)
        .radius(layout.shape.control);
    let mut out = clipped(frame, layout.shape.control)
        .justify_center()
        .gap(layout.space.hairline * zoom)
        .px((layout.space.related + layout.space.control) * zoom);
    if selected {
        let selection = kit.ext::<ChartTokens>().selection;
        let tint = el().w(w).h(h).fill(selection.alpha(selection.a * 0.12));
        out = out.child(tint.a11y_hidden().absolute(0.0, 0.0));
    }
    if zoom >= TITLE_ZOOM {
        let name = text(title(state, at))
            .readable(kit)
            .font(kit.ty.ui_medium)
            .color(kit.c.text_base)
            .single_line()
            .truncate()
            .grow(1.0)
            .min_w(0.0);
        let mut line = row()
            .self_stretch()
            .items_center()
            .min_w(0.0)
            .gap(layout.space.control)
            .a11y_hidden()
            .child(name);
        if critical {
            line = line.child(warning(kit));
        }
        out = out.child(line);
    }
    if zoom >= DETAIL_ZOOM {
        let muted = |value: String| words(kit, value).color(kit.c.text_muted);
        let dates = short_when(&state.schedule()[at], &link.messages, &link.dates);
        out = out.child(
            row()
                .self_stretch()
                .min_w(0.0)
                .gap(layout.space.control)
                .a11y_hidden()
                .child(muted(dates).truncate().grow(1.0).min_w(0.0))
                .child(muted(done(link, state, at))),
        );
    }
    if state.edit.desk.waiting(id) {
        out = out.child(waiting_outline(kit));
    }
    out.absolute(x - state.offset[0], y - state.offset[1])
}

/// The lines of the shown links with their arrows, and what is written on them. Those of the
/// selection stand above the others, which step back while there is one.
pub(super) fn lines<S>(link: &Ties<S>, state: &NetworkState, kit: &Kit) -> (Vec<Arrow>, Vec<El>) {
    let layout = measures(kit);
    let (tokens, looks) = (kit.ext::<PlanningTokens>(), kit.ext::<ChartTokens>());
    let net = state.net();
    let frame = state.frame();
    let size = state.zoom().clamp(0.5, 1.0);
    let [left, top] = state.offset;
    let (mut drawn, mut signs) = (Vec::new(), Vec::new());
    let selected = state.selected_step();
    for at in net.links_in(state.shown().0) {
        let points: Vec<[f32; 2]> = net
            .route(at, &frame)
            .into_iter()
            .map(|[x, y]| [x - left, y - top])
            .collect();
        let above = points.iter().all(|p| p[1] < 0.0);
        if above || points.iter().all(|p| p[1] > state.size[1]) {
            continue;
        }
        let [.., before, end] = points.as_slice() else {
            continue;
        };
        let (before, end) = (*before, *end);
        let ends = &net.links()[at];
        let id = state.plan().dependencies()[ends.dependency].id();
        let critical = state.critical().links.contains(id);
        let chosen = match selected {
            Some(NetworkStep::Link(link)) => link == at,
            Some(NetworkStep::Node(node)) => node == ends.from || node == ends.to,
            None => false,
        };
        let color = match (chosen, critical) {
            (true, false) => kit.c.border_focus,
            (_, true) => tokens.conflict,
            (false, false) => tokens.dependency,
        };
        let color = if selected.is_some() && !chosen {
            color.alpha(color.a * ASIDE)
        } else {
            color
        };
        // A critical line is wider, a chosen one wider still, so that both show without color.
        let width = match (critical, chosen) {
            (false, false) => looks.axis_width,
            (true, false) | (false, true) => looks.line_width,
            (true, true) => looks.strong_width,
        };
        let text = sign(state, ends.dependency, &link.messages);
        if state.zoom() >= DETAIL_ZOOM && !text.is_empty() {
            let high = layout.icon.regular;
            let room = (end[0] - before[0] - layout.space.related).max(0.0);
            let label = edged(kit.c.text_muted, kit.c.bg_base, |ink| {
                words(kit, text.clone()).color(ink).truncate().min_w(0.0)
            });
            let place = row()
                .size(room, high)
                .justify_center()
                .items_center()
                .a11y_hidden()
                .child(label);
            // Above its line, not on it.
            signs.push(place.absolute(before[0], end[1] - high - layout.space.hairline));
        }
        let arrow = Arrow {
            points,
            width,
            color,
            head: ArrowTip::of(width).scaled(size),
            bend: layout.shape.control * size,
        };
        drawn.push(((chosen, critical), arrow));
    }
    drawn.sort_by_key(|(place, _)| *place);
    (drawn.into_iter().map(|(_, arrow)| arrow).collect(), signs)
}
