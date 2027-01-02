//! The table in the place of the panes: every period, of which only the rows in view are built
//! (`FIN-032`).

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{El, GrowthSpec, ScrollSpec, col, row, text};
use rune_kit::Kit;

use super::input::Link;
use super::state::FinancialState;
use super::text::Formats;
use crate::model::base::effort::name;
use crate::view::messages::Messages;
use crate::view::tokens::{caption, measures};

fn cell(kit: &Kit, role: &'static str, shown: String, first: bool) -> El {
    let ink = if role == "columnheader" {
        kit.c.text_muted
    } else {
        kit.c.text_base
    };
    let content = text(name(&shown).into_owned())
        .readable(kit)
        .font(caption(kit))
        .color(ink)
        .single_line()
        .a11y_hidden();
    let place = row()
        .flex_basis(0.0)
        .grow(1.0)
        .min_w(0.0)
        .px(measures(kit).space.control);
    let place = if first { place } else { place.justify_end() };
    place.role(role).label(shown).child(content)
}

/// The columns for the opening, the direction and the volume, where the chart shows none.
fn left_out(state: &FinancialState, column: usize) -> bool {
    let spec = state.spec();
    match column {
        1 | 5 => !spec.shows_openings(),
        6 => !spec.shows_volumes(),
        _ => false,
    }
}

fn header(state: &FinancialState, kit: &Kit) -> El {
    let layout = measures(kit);
    let m = kit.ext::<Messages>();
    let fixed = [
        &m.financial_period,
        &m.financial_open,
        &m.financial_high,
        &m.financial_low,
        &m.financial_close,
        &m.financial_direction,
        &m.financial_volume,
    ];
    let overlays = state.spec().overlays().iter().map(|o| &o.title);
    let cells = fixed
        .into_iter()
        .chain(overlays)
        .enumerate()
        .filter(|(i, _)| !left_out(state, *i))
        .map(|(i, t)| cell(kit, "columnheader", t.clone(), i == 0));
    row()
        .key(format!("{}/table/header", state.key))
        .role("row")
        .w_full()
        .h(layout.size.row)
        .items_center()
        .border_sides([0.0, 0.0, layout.shape.line, 0.0], kit.c.border_muted)
        .children(cells.collect::<Vec<_>>())
}

fn line<S: 'static>(link: &Link<S>, state: &FinancialState, kit: &Kit, at: usize) -> El {
    let messages = kit.ext::<Messages>();
    let formats = &link.formats;
    let mut shown = Vec::new();
    if let Some(period) = state.spec().periods().get(at) {
        let c = period.candle;
        shown.push(formats.time(c.t_ms));
        shown.extend([c.open, c.high, c.low, c.close].map(|v| formats.price(v)));
        shown.push(Formats::direction(&messages, c.open, c.close));
        shown.push(formats.known_volume(&messages, period.volume));
        shown.extend(state.averages.iter().map(|values| {
            let value = values.get(at).copied().flatten();
            value.map_or_else(
                || messages.chart_missing.clone(),
                |v| formats.average(v, state.places),
            )
        }));
    }
    let cells = shown
        .into_iter()
        .enumerate()
        .filter(|(i, _)| !left_out(state, *i))
        .map(|(i, t)| cell(kit, "cell", t, i == 0));
    row()
        .key(format!("{}/table/row/{at}", state.key))
        .role("row")
        .w_full()
        .h(link.row)
        .items_center()
        .children(cells.collect::<Vec<_>>())
}

/// The table of the chart.
pub(super) fn table<S: 'static>(link: &Link<S>, state: &FinancialState, kit: &Kit) -> El {
    let key = state.key.clone();
    let count = state.spec().periods().len();
    let get = Rc::clone(&link.get);
    let (of_rows, kit_of_rows) = (link.clone(), kit.clone());
    let keys = key.clone();
    let rows = col()
        .role("rowgroup")
        .w_full()
        .growth(GrowthSpec::default())
        .virtual_rows(
            count,
            link.row,
            move |_: &S, i| format!("{keys}/table/row/{i}").into(),
            move |s: &S, i| line(&of_rows, get(s), &kit_of_rows, i),
        );
    let body = col()
        .key(format!("{key}/table/rows"))
        .grow(1.0)
        .min_h(0.0)
        .self_stretch()
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .child(rows);
    col()
        .key(format!("{key}/table"))
        .role("table")
        .label(state.spec().title().to_string())
        .grow(1.0)
        .self_stretch()
        .min_h(0.0)
        .children([header(state, kit), body])
}
