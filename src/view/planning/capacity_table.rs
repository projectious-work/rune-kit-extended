//! The table of a capacity view: the shown periods of the row of the cursor, in words.

use rune::{El, TxHandler, col, row};
use rune_kit::Kit;

use super::capacity::{Says, Ties, select};
use super::capacity_state::CapacityState;
use super::common::{amount, handled, rule, with_edge};
use super::parts::words;
use super::resource::{COLUMN, NAMES};
use crate::model::base::effort;
use crate::view::messages::{Messages, fill};
use crate::view::patterns::columns;
use crate::view::tokens::{ChartTokens, measures, overline};

/// The widths until the user changes one. The last column takes the rest of the room.
const WIDTHS: [f32; 5] = [NAMES, COLUMN, COLUMN, COLUMN, COLUMN];

/// The cells of a line of the table: the period and its four values. Numbers stand at the right.
fn cells(
    kit: &Kit,
    head: bool,
    height: f32,
    kept: Option<&[f32]>,
    texts: [String; 5],
) -> impl Iterator<Item = El> {
    let layout = measures(kit);
    let role = if head { "columnheader" } else { "cell" };
    texts.into_iter().enumerate().map(move |(at, text)| {
        let color = if head || at == 4 {
            kit.c.text_muted
        } else {
            kit.c.text_base
        };
        let shown = words(kit, text.clone()).color(color).truncate();
        let shown = if head {
            shown.font(overline(kit))
        } else {
            shown
        };
        let cell = row()
            .h(height)
            .items_center()
            .px(layout.space.related)
            .role(role)
            .label(text)
            .child(shown.min_w(0.0).shrink().a11y_hidden());
        let cell = match kept {
            Some(kept) => cell.w(kept[at]),
            None if at == 4 => cell.grow(1.0).w(0.0).min_w(WIDTHS[at]),
            None => cell.w(WIDTHS[at]),
        };
        if (1..4).contains(&at) {
            cell.justify_end()
        } else {
            cell
        }
    })
}

/// A line of the table below the cells.
fn line(kit: &Kit, height: f32, cells: Vec<El>) -> El {
    row()
        .role("row")
        .self_stretch()
        .child(
            rule(kit)
                .absolute(0.0, height - measures(kit).shape.line)
                .w_full(),
        )
        .children(cells)
}

/// The titles of the columns, with the edges that change their widths.
fn heads<S: 'static>(link: &Ties<S>, state: &CapacityState, kit: &Kit, titles: [String; 5]) -> El {
    let kept = state.widths.kept(WIDTHS.len());
    let cells = cells(kit, true, link.high.head, kept, titles.clone());
    let cells = cells.zip(titles).enumerate().map(|(at, (cell, title))| {
        if !link.live {
            return cell;
        }
        let key = format!("{}/table/column/{at}", state.key);
        let (lays, get_mut) = (link.get_mut, link.get_mut);
        let wide = (state.widths.now(at, WIDTHS[at]), columns::COLUMN);
        with_edge(
            kit,
            cell,
            (&key, &title),
            wide,
            move |s: &mut S, what, _| {
                get_mut(s).widths.change(at, what, &WIDTHS);
            },
        )
        .on_layout_tx(move |s: &mut S, [_, _, width, _], tx| {
            if !lays(s).widths.lay(at, WIDTHS.len(), width) {
                tx.live_only();
            }
        })
    });
    line(kit, link.high.head, cells.collect())
}

/// The values of one period.
fn values(says: Says<'_>, at: usize, [from, to]: [i64; 2]) -> [String; 5] {
    let figures = says.state.drawn().1.figures(at, from, to);
    let over = says.excess(figures);
    [
        says.when(from),
        amount(figures.capacity, says.messages),
        amount(figures.load, says.messages),
        says.usage(figures),
        over.map_or_else(
            || says.messages.capacity_none.clone(),
            |over| format!("▲ {over}"),
        ),
    ]
}

/// The table of the row of the cursor. A press on a line selects its period.
pub(super) fn table<S: 'static>(
    link: &Ties<S>,
    state: &CapacityState,
    kit: &Kit,
    name: &str,
) -> El {
    let messages = kit.ext::<Messages>();
    let layout = measures(kit);
    let says = Says::of(link, state);
    let at = state.row;
    let who = state
        .capacity()
        .lines()
        .get(at)
        .map(|l| effort::name(&l.name));
    let who = who.unwrap_or_default();
    let title = fill(&messages.capacity_table_of, &[("name", &who)]);
    let head = [
        &messages.capacity_period,
        &messages.capacity_capacity,
        &messages.capacity_load,
        &messages.capacity_utilization,
        &messages.capacity_over,
    ];
    let kept = state.widths.kept(WIDTHS.len());
    let mut lines = vec![heads(link, state, kit, head.map(Clone::clone))];
    let cursor = state.bounds(state.day, link.first)[0];
    let shown = if state.count() == 0 {
        Vec::new()
    } else {
        state.columns(link.first)
    };
    for from in shown {
        let bounds = state.bounds(from, link.first);
        let cells = cells(kit, false, link.high.road, kept, values(says, at, bounds));
        let mut out = line(kit, link.high.road, cells.collect())
            .key(format!("{}/table/{from}", state.key))
            .a11y_selected(state.selected && from == cursor);
        if from == cursor {
            let selection = kit.ext::<ChartTokens>().selection;
            out = out.fill(selection.alpha(selection.a * 0.12));
        } else {
            out = out.hover(kit.c.hover);
        }
        let press = link.clone();
        out = handled(link.live, out, |out| {
            out.focusable(false)
                .on_press(TxHandler::new(move |s: &mut S, tx| {
                    let focus = format!("{}/grid", (press.get)(s).key);
                    tx.focus(focus, false);
                    select(&press, s, at, from, tx);
                }))
        });
        lines.push(out);
    }
    // Columns without room scroll sideways.
    let wide = kept.unwrap_or(&WIDTHS).iter().sum::<f32>();
    let lines = col().min_w(wide).grow(1.0).children(lines);
    let across = row()
        .key(format!("{}/table/across", state.key))
        .self_stretch()
        .min_w(0.0)
        .scroll_x()
        .scroll_edge_fade(layout.space.section)
        .child(lines);
    // The same key as the histogram, so that the focus stays when one replaces the other.
    col()
        .key(format!("{}/grid", state.key))
        .role("table")
        .label(format!("{name}: {title}"))
        .focusable(true)
        .self_stretch()
        .child(
            words(kit, title)
                .font(kit.ty.ui_medium)
                .px(layout.space.related)
                .a11y_hidden(),
        )
        .child(across)
}
