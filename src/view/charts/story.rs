//! What the stories of charts and sparklines show; the story catalogue knows no model.

use rune::{El, col, row, text};
use rune_kit::Kit;

#[cfg(feature = "document-embeds")]
use super::chart::block_picture;
use super::chart::picture;
use super::{Change, ChartState, DonutState, SlopeState, Sparkline};
use crate::model::base::{Id, ModelError};
use crate::model::chart::{AxisKind, AxisSpec, ChartSpec, Live, Mark, Series, SharePart};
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
#[cfg(feature = "document-embeds")]
pub(in crate::view) fn story_block_chart(mut state: ChartState, plot: [f32; 2], kit: &Kit) -> El {
    let [width, height] = plot;
    state.plot_mut().apply(PlotInput::Resize {
        width,
        height,
        scale: 1.0,
    });
    block_picture(&state, kit)
}

/// A donut whose smallest parts are one, for the stories.
pub(in crate::view) fn story_donut(kit: &Kit) -> El {
    let values = [48.0, 21.0, 12.0, 9.0, 7.0, 3.0, 2.0];
    let names = [
        "Staff", "Rent", "Software", "Travel", "Events", "Books", "Post",
    ];
    let parts = names.iter().zip(values);
    let parts = parts.map(|(name, value)| SharePart::new(Id::new(*name), *name, value));
    shown(
        DonutState::new("donut", "Costs", parts.collect()),
        |state| super::donut::picture(state, AREA, kit),
    )
}

/// A slope chart in which one line stands out, for the stories.
pub(in crate::view) fn story_slope(kit: &Kit) -> El {
    let line = |name: &str, before, after| Change::new(Id::new(name), name, before, after);
    let all = vec![
        line("Hamburg", 62.0, 81.0).marked(),
        line("Berlin", 71.0, 74.0),
        line("Bremen", 57.0, 52.0),
    ];
    let times = ["2024".to_owned(), "2026".to_owned()];
    shown(
        SlopeState::new("slope", "Satisfaction", times, all),
        |state| super::slope::picture(state, AREA, kit),
    )
}

/// The size of the drawing of a chart that is always shown whole.
const AREA: [f32; 2] = [382.0, 262.0];

fn shown<T>(state: Result<T, ModelError>, picture: impl FnOnce(T) -> El) -> El {
    state.map_or_else(
        |error| text(error.to_string()),
        |state| col().size(CHART[0], CHART[1]).child(picture(state)),
    )
}

/// A quarter as a calendar, with days without a value, for the stories.
#[cfg(feature = "charts-statistical-base")]
pub(in crate::view) fn story_days(kit: &Kit) -> El {
    use super::calendar::{CalendarHeatmapState, picture};
    use crate::model::chart::DayValues;
    use crate::model::time::Date;

    let day = |month, day| Date::new(2026, month, day).ok_or(ModelError::InvalidDomain);
    let days = || {
        let (from, to) = (day(1, 1)?, day(3, 31)?);
        let known = (from.day_number()..=to.day_number()).filter(|n| n % 7 != 3);
        let value = |n: i64| Some((Date::from_day_number(n)?, (n * 37 % 50) as f64));
        DayValues::new(from, to, &known.filter_map(value).collect::<Vec<_>>())
    };
    shown(
        days().map(|days| CalendarHeatmapState::new("days", "Orders per day", days)),
        |state| picture(state, AREA, kit),
    )
}
