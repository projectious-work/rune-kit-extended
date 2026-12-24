//! What the stories of charts and sparklines show; the story catalogue knows no model.

use rune::{El, col, row, text};
use rune_kit::Kit;

#[cfg(feature = "embeds")]
use super::chart::block_picture;
use super::chart::picture;
use super::{ChartState, Sparkline};
use crate::model::base::{Id, ModelError};
use crate::model::chart::{AxisKind, AxisSpec, ChartSpec, Live, Mark, Series};
use crate::model::plot::{PlotInput, Sample};
use crate::view::tokens::measures;

/// The size of the story of the chart, and of its plot within.
const CHART: [f32; 2] = [388.0, 300.0];
const PLOT: [f32; 2] = [358.0, 152.0];

fn samples(values: &[Option<f64>]) -> Vec<Sample> {
    (0..)
        .zip(values)
        .map(|(i, &y)| Sample { x: f64::from(i), y })
        .collect()
}

fn state() -> Result<ChartState, ModelError> {
    let axis = |title: &str| AxisSpec::new(title, AxisKind::Linear);
    let north = samples(&[Some(3.0), Some(5.0), None, Some(8.0), Some(6.0), Some(9.0)]);
    let south = samples(&[
        Some(2.0),
        Some(3.0),
        Some(4.0),
        Some(3.0),
        Some(5.0),
        Some(4.0),
    ]);
    let spec = ChartSpec::new("Sales per week", axis("Week"), axis("Thousand"))
        .series(Series::new(Id::new("north"), "North", Mark::Area, north))
        .series(Series::new(Id::new("south"), "South", Mark::Line, south));
    let mut state = ChartState::new("chart", spec)?;
    // A story has no input, which would tell the plot its size.
    state.plot_mut().apply(PlotInput::Resize {
        width: PLOT[0],
        height: PLOT[1],
        scale: 1.0,
    });
    Ok(state)
}

/// A chart of two series, for the stories.
pub(in crate::view) fn story_chart(kit: &Kit) -> El {
    state().map_or_else(
        |error| text(error.to_string()),
        |state| col().size(CHART[0], CHART[1]).child(picture(&state, kit)),
    )
}

/// Sparklines as a line, an area and bars, for the stories.
pub(in crate::view) fn story_sparklines(kit: &Kit) -> El {
    let values = [3.0, 5.0, 4.0, 8.0, 6.0, 9.0].map(Some);
    let one = |name: &str, mark: Mark| {
        let line = Sparkline::new(name, samples(&values))
            .mark(mark)
            .mark_last(true)
            .build(kit);
        col().size(120.0, 32.0).child(line)
    };
    let all = [
        one("Line", Mark::Line),
        one("Area", Mark::Area),
        one("Bars", Mark::Bars),
    ];
    row().gap(measures(kit).space.group).children(all)
}

/// A live chart that was paused while three samples arrived, for the stories.
pub(in crate::view) fn story_live(kit: &Kit) -> El {
    paused().map_or_else(
        |error| text(error.to_string()),
        |state| col().size(CHART[0], CHART[1]).child(picture(&state, kit)),
    )
}

fn paused() -> Result<ChartState, ModelError> {
    let mut state = state()?;
    state.go_live(Live::new())?;
    state.set_follow(false);
    let more = samples(&[Some(9.0), Some(7.0), Some(8.0)]);
    let later: Vec<Sample> = more
        .iter()
        .map(|s| Sample {
            x: s.x + 6.0,
            y: s.y,
        })
        .collect();
    state.append(&Id::new("north"), &later)?;
    Ok(state)
}

/// The chart of a data block, without handlers, in a plot of `plot` points.
#[cfg(feature = "embeds")]
pub(in crate::view) fn story_block_chart(mut state: ChartState, plot: [f32; 2], kit: &Kit) -> El {
    let [width, height] = plot;
    state.plot_mut().apply(PlotInput::Resize {
        width,
        height,
        scale: 1.0,
    });
    block_picture(&state, kit)
}
