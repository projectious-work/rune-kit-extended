//! The tasks of a network as a list, page by page (`TNW-051`).

use crate::view::tokens::Readable;
use rune::{El, Tx, TxHandler, col, row, text};
use rune_kit::Kit;

use super::common::{PAGE, handled, rule};
use super::network::{Ties, keys, moved, pick};
use super::network_draw::{done, title, warning};
use super::network_state::NetworkState;
use super::network_text::{beside, short_when, task_name};
use super::parts::{button, words};
use crate::model::plan::NetworkStep;
use crate::view::render::clip;
use crate::view::tokens::{ChartTokens, measures, overline};

/// The shares of the columns in the width, for task, dates, progress, before and after.
const SHARES: [f32; 5] = [3.0, 3.0, 1.0, 3.0, 3.0];
/// The width from which all columns have room; a narrower list puts the neighbours below.
const WIDE: f32 = 640.0;

/// The part of a line for the column at `at`.
fn cell(at: usize, content: El) -> El {
    let cell = row()
        .flex_basis(0.0)
        .grow(SHARES[at])
        .min_w(0.0)
        .items_center();
    // Numbers stand below each other by their last digit.
    let cell = if at == 2 { cell.justify_end() } else { cell };
    cell.child(content)
}

/// One task of the list: a row that can be pressed, with everything about the task.
fn entry<S: 'static>(
    link: &Ties<S>,
    state: &NetworkState,
    kit: &Kit,
    (node, wide): (usize, bool),
) -> El {
    let layout = measures(kit);
    let at = state.net().nodes()[node].task;
    let task = &state.plan().tasks()[at];
    let chosen = state.current() == Some(task.id());
    let name = text(title(state, at))
        .readable(kit)
        .font(kit.ty.ui_medium)
        .color(kit.c.text_base)
        .single_line()
        .truncate()
        .min_w(0.0);
    let mut first = row()
        .min_w(0.0)
        .items_center()
        .gap(layout.space.control)
        .child(name);
    if state.critical().tasks.contains(task.id()) {
        first = first.child(warning(kit));
    }
    let plain = |value: String| {
        words(kit, value)
            .color(kit.c.text_muted)
            .truncate()
            .min_w(0.0)
    };
    let dates = short_when(&state.schedule()[at], &link.messages, &link.dates);
    let before = beside(state, state.plan().incoming(at), 0, &link.messages);
    let after = beside(state, state.leaving(at), 1, &link.messages);
    let line = row()
        .self_stretch()
        .min_h(layout.size.row)
        .items_center()
        .gap(layout.space.group)
        .a11y_hidden()
        .child(cell(0, first))
        .child(cell(1, plain(dates)))
        .child(cell(2, plain(done(link, state, at))));
    let face = col()
        .key(format!("{}/list/{}", state.key, task.id()))
        .role("button")
        .label(task.title().to_owned())
        .a11y_selected(chosen)
        .self_stretch()
        .px(layout.space.related)
        .py(layout.space.control);
    let face = if wide {
        let line = line.child(cell(3, plain(before)));
        face.child(line.child(cell(4, plain(after))))
    } else {
        let more = [
            (&link.messages.network_column_before, before),
            (&link.messages.network_column_after, after),
        ];
        let more = more
            .into_iter()
            .filter(|(_, list)| !list.is_empty())
            .map(|(head, list)| plain(format!("{head}: {list}")).a11y_hidden());
        face.gap(layout.space.hairline).child(line).children(more)
    };
    let face = if chosen {
        let selection = kit.ext::<ChartTokens>().selection;
        face.fill(selection.alpha(selection.a * 0.12))
    } else {
        face.hover(kit.c.hover)
    };
    let go = link.clone();
    let face = handled(link.live, face, |face| {
        face.on_press(TxHandler::new(move |s: &mut S, tx| {
            pick(&go, s, (NetworkStep::Node(node), false), tx);
        }))
    });
    col()
        .role("listitem")
        .label(task_name(state, at, &link.messages, &link.dates))
        .self_stretch()
        .child(face)
        .child(rule(kit))
}

fn head<S>(link: &Ties<S>, kit: &Kit, wide: bool) -> El {
    let layout = measures(kit);
    let messages = &link.messages;
    let names = [
        &messages.network_column_task,
        &messages.network_column_when,
        &messages.network_column_done,
        &messages.network_column_before,
        &messages.network_column_after,
    ];
    let shown = if wide { names.len() } else { 3 };
    let cells = names.into_iter().take(shown).enumerate().map(|(at, name)| {
        let name = text(name.clone())
            .readable(kit)
            .font(overline(kit))
            .color(kit.c.text_muted)
            .single_line();
        cell(at, name)
    });
    col()
        .self_stretch()
        .a11y_hidden()
        .gap(layout.space.control)
        .child(
            row()
                .self_stretch()
                .px(layout.space.related)
                .gap(layout.space.group)
                .children(cells.collect::<Vec<_>>()),
        )
        .child(rule(kit))
}

/// The buttons to the page before and to the next one, and which tasks this one shows.
fn ways<S: 'static>(
    link: &Ties<S>,
    state: &NetworkState,
    kit: &Kit,
    (page, end, total): (usize, usize, usize),
) -> Option<El> {
    let ways = [
        (
            page.wrapping_sub(1),
            &link.messages.plan_list_previous,
            "earlier",
            page > 0,
        ),
        (page + 1, &link.messages.plan_list_next, "more", end < total),
    ];
    let buttons: Vec<El> = ways
        .into_iter()
        .filter(|&(.., shown)| shown)
        .map(|(to, label, name, _)| {
            let turn = link.clone();
            let key = format!("{}/list-{name}", state.key);
            let press = move |s: &mut S, tx: &mut Tx| {
                let turn_page = |state: &mut NetworkState| {
                    state.page = to;
                    true
                };
                moved(&turn, s, turn_page, tx);
            };
            button(kit, label, key, None, link.live, press)
        })
        .collect();
    let gap = measures(kit).space.related;
    (!buttons.is_empty()).then(|| row().gap(gap).children(buttons))
}

/// The tasks of the shown network as a list.
pub(super) fn list<S: 'static>(link: &Ties<S>, state: &NetworkState, kit: &Kit) -> El {
    let space = measures(kit).space;
    let total = state.net().nodes().len();
    let page = state.page.min(total.saturating_sub(1) / PAGE);
    let end = (page * PAGE + PAGE).min(total);
    // Before the first layout the picture has no size yet.
    let wide = state.size[0] <= 0.0 || state.size[0] >= WIDE;
    let entries: Vec<El> = (page * PAGE..end)
        .map(|node| entry(link, state, kit, (node, wide)))
        .collect();
    let keys_of = link.clone();
    let list = col()
        .key(format!("{}/list", state.key))
        .focusable(link.live)
        .grow(1.0)
        .self_stretch()
        .min_h(0.0)
        .gap(space.group);
    let table = col().self_stretch().child(head(link, kit, wide)).child(
        col()
            .role("list")
            .label(link.messages.network_list_title.clone())
            .self_stretch()
            .children(entries),
    );
    let mut out = clip(list)
        .child(table)
        .children(ways(link, state, kit, (page, end, total)));
    if link.live {
        out = out.on_key(move |s: &mut S, event, tx| keys(&keys_of, s, event, tx));
    }
    out
}
