//! Where the values of a chart are, for what other views lay over it.

use rune_kit::Kit;

use super::link::Link;
use super::parts::start_beside;
use super::state::ChartState;
use crate::model::base::Id;
use crate::model::plot::{Sample, Scale};
use crate::view::messages::{ChartMessages, fill};

/// The most values that are told at once. Of more, each of the same number of them stands for its
/// neighbors.
const MOST: usize = 1_000;
/// Half the side of the box around a value, in points.
const HALF: f32 = 7.0;
/// A place nearer to the edge of the plot than this share of its width goes to the middle.
const EDGE: f64 = 0.1;

/// A value of a chart and where it is, in shares of the element with the plot.
pub(in crate::view) struct ChartPlace {
    pub(in crate::view) series: Id,
    pub(in crate::view) x: f64,
    pub(in crate::view) area: [f32; 4],
    /// The box from the value to one unit more on both axes.
    pub(in crate::view) unit: [f32; 4],
    pub(in crate::view) says: String,
}

/// The values of a chart by their series and their x.
pub(in crate::view) struct ChartPlaces<S> {
    pub(super) link: Link<S>,
    pub(super) kit: Kit,
    /// The room at the right of the plot.
    pub(super) right: f32,
}

impl<S: 'static> ChartPlaces<S> {
    /// The key of the element with the plot.
    pub(in crate::view) fn key(&self, s: &S) -> String {
        format!("{}/plot", (self.link.get)(s).key)
    }

    fn place(&self, state: &ChartState, (number, index): (usize, usize)) -> Option<ChartPlace> {
        let spec = state.spec();
        let series = spec.all_series().get(number)?;
        let sample: Sample = *series.samples.get(index)?;
        let [wide, high] = state.plot_box;
        let (width, height) = state.plot().scene().size();
        if state.shows_table() || wide <= 0.0 || high <= 0.0 || width <= 0.0 || height <= 0.0 {
            return None;
        }
        let start = start_beside(&self.kit, wide, width, self.right);
        let at = state.point_anywhere(number, index, sample);
        let [x_axis, y_axis] = spec.plot_axes();
        let view = state.plot().viewport();
        // How many points one unit is; on a logarithmic axis a factor of ten.
        let along = width / Scale::new(x_axis, view.x).span() as f32;
        let down = height / Scale::new(y_axis, view.y).span() as f32;
        let down = if spec.is_horizontal() { down } else { -down };
        let (x, y) = (start[0] + at[0], start[1] + at[1]);
        let share = |[a, b, c, d]: [f32; 4]| [a / wide, b / high, c / wide, d / high];
        let (area, unit) = (
            share([x - HALF, y - HALF, 2.0 * HALF, 2.0 * HALF]),
            share([x, y, along, down]),
        );
        let finite = area.iter().chain(&unit).all(|side| side.is_finite());
        finite.then(|| {
            let formats = &self.link.formats;
            let value = sample.y.map(|y| formats.value(&series.id, y));
            let place = &self.kit.ext::<ChartMessages>().note_place;
            let place = fill(
                place,
                &[
                    ("series", &*series.title),
                    ("x", &*formats.x(spec, sample.x)),
                ],
            );
            ChartPlace {
                series: series.id.clone(),
                x: sample.x,
                area,
                unit,
                says: format!("{place}: {}", value.unwrap_or_default()),
            }
        })
    }

    /// The values that show now.
    pub(in crate::view) fn shown(&self, s: &S) -> Vec<ChartPlace> {
        let state = (self.link.get)(s);
        let all = state.spec().all_series().iter().enumerate();
        let seen = all.filter(|(_, series)| state.is_shown(&series.id));
        let seen = seen.flat_map(|(number, series)| {
            let samples = series.samples.iter().enumerate();
            samples.filter_map(move |(index, sample)| {
                sample.y?;
                state.point(number, index, *sample)?;
                Some((number, index))
            })
        });
        let seen: Vec<(usize, usize)> = seen.collect();
        let step = seen.len().div_ceil(MOST).max(1);
        let told = seen.into_iter().step_by(step);
        told.filter_map(|value| self.place(state, value)).collect()
    }

    fn find(&self, s: &S, series: &Id, x: f64) -> Option<(usize, usize)> {
        let state = (self.link.get)(s);
        let mut all = state.spec().all_series().iter().enumerate();
        let (number, series) = all.find(|(_, own)| own.id == *series)?;
        let index = series.samples.iter().position(|sample| sample.x == x)?;
        Some((number, index))
    }

    /// One value, also where it does not show.
    pub(in crate::view) fn of(&self, s: &S, series: &Id, x: f64) -> Option<ChartPlace> {
        let state = (self.link.get)(s);
        let found = self.find(s, series, x).filter(|_| state.is_shown(series))?;
        self.place(state, found)
    }

    pub(in crate::view) fn has(&self, s: &S, series: &Id, x: f64) -> bool {
        self.find(s, series, x).is_some()
    }

    /// Makes a value the current one and brings a place into view that is this many units beside it.
    pub(in crate::view) fn show(&self, s: &mut S, series: &Id, x: f64, beside: f32) -> bool {
        let Some((number, index)) = self.find(s, series, x) else {
            return false;
        };
        let state = (self.link.get_mut)(s);
        state.set_table(false);
        state.set_shown(series, true);
        state.show_value(series, index);
        let Some(sample) = state.spec().all_series()[number]
            .samples
            .get(index)
            .copied()
        else {
            return false;
        };
        let (width, _) = state.plot().scene().size();
        let scale = Scale::new(state.spec().plot_axes()[0], state.plot().viewport().x);
        let units = f64::from(beside) / scale.span();
        let at = f64::from(state.point_anywhere(number, index, sample)[0] / width) + units;
        if at.is_finite() && !(EDGE..=1.0 - EDGE).contains(&at) {
            state.pan(at - 0.5);
        }
        true
    }
}
