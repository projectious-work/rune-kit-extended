//! What the story of the chart of prices shows.

use rune::{El, col, text};
use rune_kit::Kit;

use super::chart::picture;
use super::state::{FinancialState, Pane};
use crate::model::base::{Id, ModelError};
use crate::model::chart::{Average, FinancialSpec, Overlay, Period};
use crate::model::plot::{Candle, PlotInput};

/// The size of the story, and of its panes within.
const CHART: [f32; 2] = [388.0, 420.0];
const PANES: [[f32; 2]; 2] = [[350.0, 218.0], [350.0, 56.0]];
const DAY_MS: i64 = 86_400_000;

fn periods() -> Vec<Period> {
    let closes = [21.0, 23.0, 22.0, 25.0, 24.0, 24.0, 27.0, 26.0, 29.0, 28.0];
    let mut open = 20.0;
    closes
        .into_iter()
        .zip(0..)
        .map(|(close, day)| {
            let candle = Candle {
                t_ms: day * DAY_MS,
                open,
                high: f64::max(open, close) + 1.0,
                low: f64::min(open, close) - 1.0,
                close,
            };
            open = close;
            let volume = (day != 4).then_some((3 + day % 4) as f64 * 100.0);
            Period { candle, volume }
        })
        .collect()
}

fn state() -> Result<FinancialState, ModelError> {
    let average = Overlay::new(Id::new("sma"), "Average of 3", Average::Simple(3));
    let spec = FinancialSpec::new("Share price", periods()).overlay(average);
    let mut state = FinancialState::new("prices", spec)?;
    // A story has no input, which would tell the plots their sizes.
    for (pane, [width, height]) in [Pane::Price, Pane::Volume].into_iter().zip(PANES) {
        state.apply(
            pane,
            PlotInput::Resize {
                width,
                height,
                scale: 1.0,
            },
        );
    }
    Ok(state)
}

/// A chart of ten days, for the stories.
pub(in crate::view) fn story_financial(kit: &Kit) -> El {
    state().map_or_else(
        |error| text(error.to_string()),
        |state| col().size(CHART[0], CHART[1]).child(picture(&state, kit)),
    )
}
