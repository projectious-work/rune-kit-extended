//! What the story of the statistical charts shows.

use rune::{El, col, text};
use rune_kit::Kit;

use super::chart::picture;
use super::state::StatisticalState;
use crate::model::base::ModelError;
use crate::model::chart::{StatSpec, WaterfallKind, WaterfallStep};

/// The size of the story, and of its plot within.
const CHART: [f32; 2] = [388.0, 300.0];
const PLOT: [f32; 2] = [348.0, 176.0];

fn state() -> Result<StatisticalState, ModelError> {
    let step = WaterfallStep::new;
    let change = |v| WaterfallKind::Change(Some(v));
    let spec = StatSpec::waterfall(
        "Cash in the quarter",
        vec![
            step("Start", WaterfallKind::Start(120.0)),
            step("Sales", change(60.0)),
            step("Costs", change(-45.0)),
            step("Other", WaterfallKind::Change(None)),
            step("End", WaterfallKind::End),
        ],
    );
    let mut state = StatisticalState::new("statistics", spec)?;
    // A story has no input, which would tell the plot its size.
    state.resize(PLOT[0], PLOT[1], 1.0);
    // Nor a layout, which would tell where the texts on the marks stand.
    state.plot_box = CHART;
    Ok(state)
}

/// A waterfall, for the stories.
pub(in crate::view) fn story_statistical(kit: &Kit) -> El {
    state().map_or_else(
        |error| text(error.to_string()),
        |state| col().size(CHART[0], CHART[1]).child(picture(&state, kit)),
    )
}
