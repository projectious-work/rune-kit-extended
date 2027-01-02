//! The table in the place of the panes: every period, of which only the rows in view are built
//! (`FIN-032`).

use std::rc::Rc;

use rune::El;
use rune_kit::Kit;

use super::input::Link;
use super::state::FinancialState;
use super::text::Formats;
use crate::view::charts::table::{Said, Sheet};
use crate::view::messages::Messages;

/// The columns for the opening, the direction and the volume, where the chart shows none.
fn left_out(state: &FinancialState, column: usize) -> bool {
    let spec = state.spec();
    match column {
        1 | 5 => !spec.shows_openings(),
        6 => !spec.shows_volumes(),
        _ => false,
    }
}

fn titles(state: &FinancialState, kit: &Kit) -> Vec<String> {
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
    fixed
        .into_iter()
        .chain(overlays)
        .enumerate()
        .filter(|(i, _)| !left_out(state, *i))
        .map(|(_, t)| t.clone())
        .collect()
}

fn cells(formats: &Formats, state: &FinancialState, kit: &Kit, at: usize) -> Vec<Said> {
    let messages = kit.ext::<Messages>();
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
    shown
        .into_iter()
        .enumerate()
        .filter(|(i, _)| !left_out(state, *i))
        .map(|(_, t)| (t.clone(), t))
        .collect()
}

/// The table of the chart.
pub(super) fn table<S: 'static>(link: &Link<S>, state: &FinancialState, kit: &Kit) -> El {
    let (formats, of) = (link.formats.clone(), kit.clone());
    Sheet {
        key: &state.key,
        label: state.spec().title().to_string(),
        titles: titles(state, kit),
        count: state.spec().periods().len(),
        row: link.row,
        get: Rc::clone(&link.get),
        get_mut: Rc::clone(&link.get_mut),
        widths: |state| &state.widths,
        widths_mut: |state| &mut state.widths,
        cells: move |state: &FinancialState, at| cells(&formats, state, &of, at),
    }
    .build(state, kit)
}
