//! What the story of the cumulative flow shows.

use rune::{El, col, text};
use rune_kit::Kit;

use super::chart::picture;
use super::state::FlowState;
use crate::model::base::ModelError;
use crate::model::chart::FlowDay;
use crate::model::time::Date;

/// The size of the story, and of its plot within.
const CHART: [f32; 2] = [388.0, 300.0];
const PLOT: [f32; 2] = [348.0, 190.0];

fn state() -> Result<FlowState, ModelError> {
    let days = (0..10_u32)
        .filter_map(|i| {
            Some(FlowDay {
                date: Date::new(2026, 3, i8::try_from(i).ok()? + 2)?,
                waiting: f64::from(12 - i),
                progress: f64::from(2 + i % 3),
                done: f64::from(i * 3 / 2),
            })
        })
        .collect();
    let mut state = FlowState::new("flow", days)?;
    // A story has no input, which would tell the plot its size.
    state.resize(PLOT[0], PLOT[1], 1.0);
    state.plot_box = CHART;
    Ok(state)
}

/// A cumulative flow, for the stories.
pub(in crate::view) fn story_delivery(kit: &Kit) -> El {
    state().map_or_else(
        |error| text(error.to_string()),
        |state| col().size(CHART[0], CHART[1]).child(picture(&state, kit)),
    )
}
