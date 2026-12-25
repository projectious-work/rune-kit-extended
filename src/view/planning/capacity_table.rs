//! The table of a capacity view: the shown periods of the row of the cursor, in words.

use rune::{El, TxHandler, col, row};
use rune_kit::Kit;

use super::capacity::{Says, Ties, select};
use super::capacity_state::CapacityState;
use super::common::{amount, handled};
use super::parts::words;
use super::resource::{COLUMN, NAMES};
use crate::view::messages::{Messages, fill};
use crate::view::tokens::measures;

/// One line of the table: the period and its four values.
fn line(kit: &Kit, role: &'static str, height: f32, texts: [String; 5]) -> El {
    let space = measures(kit).space;
    let widths = [NAMES, COLUMN, COLUMN, COLUMN, NAMES];
    let cell_role = if role == "columnheader" { role } else { "cell" };
    let cells = texts.into_iter().zip(widths).map(|(text, width)| {
        col()
            .w(width)
            .h(height)
            .justify_center()
            .px(space.control)
            .role(cell_role)
            .label(text.clone())
            .child(words(kit, text).truncate().a11y_hidden())
    });
    row().role("row").children(cells.collect::<Vec<_>>())
}

/// The values of one period.
fn values(says: Says<'_>, at: usize, [from, to]: [i64; 2]) -> [String; 5] {
    let figures = says.state.capacity().figures(at, from, to);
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
    let who = state.capacity().lines().get(at).map(|l| l.name.clone());
    let who = who.unwrap_or_default();
    let title = fill(&messages.capacity_table_of, &[("name", &who)]);
    let head = [
        &messages.capacity_period,
        &messages.capacity_capacity,
        &messages.capacity_load,
        &messages.capacity_utilization,
        &messages.capacity_over,
    ];
    let mut lines = vec![line(
        kit,
        "columnheader",
        link.high.head,
        head.map(Clone::clone),
    )];
    let cursor = state.bounds(state.day, link.first)[0];
    let shown = if state.count() == 0 {
        Vec::new()
    } else {
        state.columns(link.first)
    };
    for from in shown {
        let bounds = state.bounds(from, link.first);
        let mut out = line(kit, "row", link.high.head, values(says, at, bounds))
            .key(format!("{}/table/{from}", state.key))
            .a11y_selected(state.selected && from == cursor)
            .border(
                layout.shape.line,
                if from == cursor {
                    kit.c.border_focus
                } else {
                    kit.c.border_muted
                },
            );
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
    // The same key as the histogram, so that the focus stays when one replaces the other.
    col()
        .key(format!("{}/grid", state.key))
        .role("table")
        .label(format!("{name}: {title}"))
        .focusable(true)
        .self_stretch()
        .child(words(kit, title).a11y_hidden())
        .children(lines)
}
