//! Changing a value by a drag or a key (`value-dragging`): which value a pointer takes, where the
//! pointer brings it, and how the chart looks until the host answers.

use crate::model::base::Id;
use crate::model::chart::moves::{decimals, key_step, nudged, of_share, snapped, step};
use crate::model::chart::{AxisKind, ChartSpec, Mark, Series, Stacking, bar_width, layers};
use crate::model::plot::{PlotInput, Sample, Scale};

use super::{ChartState, Current};

/// How near a mouse must come to a value to take it, in points.
const NEAR: f32 = 10.0;
/// Values of one line that stand nearer together than this are taken only once chosen, because nobody
/// could say which one a pointer means.
const APART: f32 = 8.0;
/// The most samples that are looked at around a pointer.
const LOOKED: usize = 2_000;

/// A value that the user moves.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ValueMove {
    /// Its series.
    pub series: Id,
    /// Its position in the data of the series.
    pub index: usize,
    /// The sample as the host gave it.
    pub from: Sample,
    /// The sample as the user wants it. Its `x` differs only for points that go both ways.
    pub to: Sample,
}

/// How the place of a value follows from it.
#[derive(Clone, Copy, Debug)]
enum Rise {
    /// From the axis.
    Plain,
    /// From the end of the values below it in a stack.
    On { base: f64, down: bool },
    /// The end of its share, above these values, beside the rest of them.
    Share { below: f64, rest: f64 },
}

/// A value under way.
#[derive(Clone, Debug)]
pub(in crate::view::charts) struct Moving {
    /// The chart without the change.
    before: ChartSpec,
    hold: Hold,
    /// Where the pointer took it.
    grabbed: [f32; 2],
    to: Sample,
}

/// What is known of a value before it moves.
#[derive(Clone, Debug)]
struct Hold {
    series: Id,
    number: usize,
    index: usize,
    from: Sample,
    /// Where the plot draws it.
    at: [f32; 2],
    rise: Rise,
    /// The decimals of the values of the series.
    fine: u32,
    /// The same of its places, where it goes both ways.
    fine_x: Option<u32>,
}

impl Hold {
    fn moved(&self, to: Sample) -> Option<ValueMove> {
        (to != self.from).then(|| ValueMove {
            series: self.series.clone(),
            index: self.index,
            from: self.from,
            to,
        })
    }
}

/// The spec with another sample. The error bar goes with its value.
fn with(spec: &ChartSpec, number: usize, index: usize, to: Sample) -> Option<ChartSpec> {
    let mut spec = spec.clone();
    let series = spec.series_mut().get_mut(number)?;
    let mut samples = series.samples.to_vec();
    let from = std::mem::replace(samples.get_mut(index)?, to);
    series.samples = samples.into();
    if let (Some(ranges), Some((from, to))) = (&series.ranges, from.y.zip(to.y)) {
        let mut ranges = ranges.to_vec();
        if let Some(Some((low, high))) = ranges.get_mut(index) {
            (*low, *high) = ((*low + to - from).min(to), (*high + to - from).max(to));
        }
        series.ranges = Some(ranges.into());
    }
    Some(spec)
}

impl ChartState {
    /// Whether the user may move the values of a series: the host gave them, and they are values of
    /// their own.
    fn movable(&self, series: &Series) -> bool {
        !series.computed && series.mark != Mark::Band && !self.is_live()
    }

    /// Whether a value of the series goes both ways.
    fn both_ways(&self, series: &Series) -> bool {
        matches!(series.mark, Mark::Points | Mark::Bubbles)
            && matches!(self.spec.x().kind, AxisKind::Linear | AxisKind::Log)
            && !self.spec.is_connected()
            && !self.spec.is_horizontal()
    }

    /// Whether there is a series whose values can be moved.
    pub(in crate::view::charts) fn can_move(&self) -> bool {
        self.spec.all_series().iter().any(|s| self.movable(s))
    }

    /// Where the current value is, at which a finger finds its handle.
    pub(in crate::view::charts) fn handle(&self) -> Option<[f32; 2]> {
        let item = self.item()?;
        self.ways()?;
        Some(self.point_anywhere(item.number, item.index, item.sample))
    }

    /// Whether the current value can be moved, and the directions in which it goes.
    pub(in crate::view::charts) fn ways(&self) -> Option<[bool; 2]> {
        let item = self.item()?;
        let hold = self.hold(item.number, item.index)?;
        let across = self.spec.is_horizontal();
        Some([across || hold.fine_x.is_some(), !across])
    }

    fn hold(&self, number: usize, index: usize) -> Option<Hold> {
        let series = self.spec.all_series().get(number)?;
        let &from = series.samples.get(index)?;
        if !self.movable(series) || !self.present(from) {
            return None;
        }
        let value = from.y?;
        let rise = match self.places.get(number) {
            None => Rise::Plain,
            Some(placed) => {
                let &base = placed.base.get(index)?;
                if self.spec.stacking() == Stacking::Shares {
                    let total = self.places.total(&self.spec, series, from.x)?;
                    let (below, rest) = (base / 100.0 * total, total - value);
                    // Alone, its share is always the whole.
                    if rest <= total * 1e-9 {
                        return None;
                    }
                    Rise::Share { below, rest }
                } else {
                    let down = value < 0.0;
                    Rise::On { base, down }
                }
            }
        };
        let fine_x = self
            .both_ways(series)
            .then(|| decimals(series.samples.iter().map(|s| s.x)));
        Some(Hold {
            series: series.id.clone(),
            number,
            index,
            from,
            at: self.point_anywhere(number, index, from),
            rise,
            fine: decimals(series.samples.iter().filter_map(|s| s.y)),
            fine_x,
        })
    }

    /// The value of this hold at a place of the plot, before it goes in steps.
    fn value_there(&self, hold: &Hold, at: [f32; 2]) -> f64 {
        let (width, height) = self.plot.scene().size();
        let [x_axis, y_axis] = self.spec.plot_axes();
        let view = self.plot.viewport();
        let drawn = if self.spec.is_horizontal() {
            Scale::new(x_axis, view.x).value_at(at[0], width)
        } else {
            Scale::new(y_axis, view.y).value_at(height - at[1], height)
        };
        let second = self.spec.all_series()[hold.number].is_on_second_axis();
        let value = self.places.placing().value(second, drawn);
        match hold.rise {
            Rise::Plain => value,
            Rise::On { base, down: false } => (value - base).max(0.0),
            Rise::On { base, down: true } => (value - base).min(0.0),
            // The end of the last share is always the end of the whole, so its height counts.
            Rise::Share { below, rest } if rest - below <= rest * 1e-9 => {
                let from = below / (rest + hold.from.y.unwrap_or_default());
                of_share(value / 100.0 - from, 0.0, rest)
            }
            Rise::Share { below, rest } => of_share(value / 100.0, below, rest),
        }
    }

    fn x_there(&self, at: [f32; 2]) -> f64 {
        let width = self.plot.scene().size().0;
        let scale = Scale::new(self.spec.x().plot_axis(), self.plot.viewport().x);
        scale.value_at(at[0], width)
    }

    /// How much one point of the plot is worth at a place: across it and up it.
    fn worth(&self, hold: &Hold, at: [f32; 2]) -> [f64; 2] {
        let beside = match self.spec.is_horizontal() {
            true => [at[0] + 1.0, at[1]],
            false => [at[0], at[1] - 1.0],
        };
        let up = (self.value_there(hold, beside) - self.value_there(hold, at)).abs();
        let x = (self.x_there([at[0] + 1.0, at[1]]) - self.x_there(at)).abs();
        [x, up]
    }

    /// The sample of this hold at a place of the plot.
    fn sample_there(&self, hold: &Hold, at: [f32; 2]) -> Sample {
        let [wide, high] = self.worth(hold, at);
        let on = |axis: &AxisKind, value: f64, step: f64, was: f64| {
            let snapped = snapped(value, step);
            let fits = *axis != AxisKind::Log || snapped > 0.0;
            match fits && snapped.is_finite() {
                true => snapped,
                // The smallest step that a logarithm shows.
                false if value.is_finite() => step.min(was),
                false => was,
            }
        };
        let was = hold.from.y.unwrap_or_default();
        let value = self.value_there(hold, at);
        let y = on(&self.spec.y().kind, value, step(high, hold.fine), was);
        let x = hold.fine_x.map_or(hold.from.x, |fine| {
            let x = self.x_there(at);
            on(&self.spec.x().kind, x, step(wide, fine), hold.from.x)
        });
        Sample { x, y: Some(y) }
    }

    /// The value that a mouse at this place takes: the current one first, or else the nearest.
    pub(in crate::view::charts) fn graspable(&self, at: [f32; 2]) -> Option<(usize, usize)> {
        if self.selecting || self.is_live() {
            return None;
        }
        let (width, height) = self.plot.scene().size();
        if !(0.0..=width).contains(&at[0]) || !(0.0..=height).contains(&at[1]) {
            return None;
        }
        if let Some(item) = self.item()
            && let Some(point) = self.point(item.number, item.index, item.sample)
            && self.movable(item.series)
            && self.reaches(item.series, point, at).is_some()
        {
            return Some((item.number, item.index));
        }
        let numbers = self.shown_numbers().filter_map(|number| {
            let series = &self.spec.all_series()[number];
            self.movable(series).then(|| self.nearest_of(number, at))?
        });
        let nearest = numbers.min_by(|a, b| a.0.total_cmp(&b.0))?;
        Some((nearest.1, nearest.2))
    }

    /// How far a place is from a value, where a mouse there takes it. A bar is taken at its end, over
    /// its whole width.
    fn reaches(&self, series: &Series, point: [f32; 2], at: [f32; 2]) -> Option<f32> {
        let mut away = [(point[0] - at[0]).abs(), (point[1] - at[1]).abs()];
        if series.mark == Mark::Bars {
            let across = self.spec.is_horizontal();
            let side = usize::from(across);
            let half = self.bar_points(series) / 2.0;
            away[side] = (away[side] - half).max(0.0);
        }
        let far = away[0].hypot(away[1]);
        (far <= NEAR).then_some(far)
    }

    /// The width of a bar on the screen.
    fn bar_points(&self, series: &Series) -> f32 {
        let (width, height) = self.plot.scene().size();
        let view = self.plot.viewport();
        let (window, length) = match self.spec.is_horizontal() {
            true => (view.y, height),
            false => (view.x, width),
        };
        let span = window.end() - window.start();
        (bar_width(&self.spec, series) / span * f64::from(length)) as f32
    }

    /// The value of one series that is nearest to a place, in reach of it.
    fn nearest_of(&self, number: usize, at: [f32; 2]) -> Option<(f32, usize, usize)> {
        let series = &self.spec.all_series()[number];
        let along = self.orders.along(series, number);
        let reach = match series.mark {
            Mark::Bars => NEAR + self.bar_points(series) / 2.0,
            _ => NEAR,
        };
        let (from, to) = if self.spec.categories().is_some() {
            let x = self.x_under(at);
            (x, x)
        } else {
            let edge = |by: f32| self.x_under([at[0] + by, at[1]]);
            (edge(-reach), edge(reach))
        };
        let places = (along.from(from)..along.len()).take_while(|&i| along.sample(i).x <= to);
        let (mut best, mut before): (Option<(f32, usize, usize)>, Option<f32>) = (None, None);
        let free = matches!(series.mark, Mark::Points | Mark::Bubbles);
        for place in places.take(LOOKED) {
            let (index, sample) = (along.index(place), along.sample(place));
            if !self.present(sample) {
                continue;
            }
            let Some(point) = self.point(number, index, sample) else {
                continue;
            };
            let side = point[usize::from(self.spec.is_horizontal())];
            if !free && before.is_some_and(|before| (side - before).abs() < APART) {
                return None;
            }
            before = Some(side);
            if let Some(far) = self.reaches(series, point, at)
                && best.is_none_or(|(nearest, ..)| far < nearest)
            {
                best = Some((far, number, index));
            }
        }
        best
    }

    /// Takes a value with the pointer at this place. Whether it can be moved.
    pub(in crate::view::charts) fn grasp(
        &mut self,
        (number, index): (usize, usize),
        at: [f32; 2],
    ) -> bool {
        let Some(hold) = self.hold(number, index) else {
            return false;
        };
        self.anchor = None;
        self.current = Some(Current {
            series: hold.series.clone(),
            index,
        });
        self.pointer = None;
        self.plot.apply(PlotInput::Hover { at: None });
        self.moving = Some(Box::new(Moving {
            before: self.spec.clone(),
            grabbed: at,
            to: hold.from,
            hold,
        }));
        true
    }

    pub(in crate::view::charts) fn is_moving(&self) -> bool {
        self.moving.is_some()
    }

    /// Brings the value that is under way to where the pointer is now.
    pub(in crate::view::charts) fn carry(&mut self, at: [f32; 2]) {
        let Some(mut moving) = self.moving.take() else {
            return;
        };
        let hold = &moving.hold;
        let by = [at[0] - moving.grabbed[0], at[1] - moving.grabbed[1]];
        let to = match by {
            // Back where it was, it is the value of before, also between two steps.
            [x, y] if x.abs() < 1.0 && y.abs() < 1.0 => hold.from,
            [x, y] => self.sample_there(hold, [hold.at[0] + x, hold.at[1] + y]),
        };
        if to != moving.to
            && let Some(spec) = with(&moving.before, hold.number, hold.index, to)
            && self.swap(spec)
        {
            moving.to = to;
        }
        self.moving = Some(moving);
    }

    /// Ends the drag with the chart as it was before it, and says what the user wants.
    pub(in crate::view::charts) fn put_down(&mut self) -> Option<ValueMove> {
        let moving = self.moving.take()?;
        self.swap(moving.before);
        moving.hold.moved(moving.to)
    }

    /// Another step of the current value: to the right or left, or up or down.
    pub(in crate::view::charts) fn nudged(&self, across: bool, up: bool) -> Option<ValueMove> {
        let item = self.item()?;
        let hold = self.hold(item.number, item.index)?;
        let [wide, high] = self.worth(&hold, hold.at);
        let value = hold.from.y?;
        let on = |axis: &AxisKind, value: f64, per_point: f64, fine: u32| {
            let next = nudged(value, key_step(per_point, fine), up);
            if *axis != AxisKind::Log || next > 0.0 {
                return next;
            }
            // Near zero a logarithm needs ever smaller steps.
            let least = nudged(value, step(0.0, fine), up);
            if least > 0.0 { least } else { value }
        };
        // Where a value goes one way only, both pairs of arrows are for that way.
        let to = if hold.fine_x.is_none() || !across {
            let next = on(&self.spec.y().kind, value, high, hold.fine);
            let next = match hold.rise {
                Rise::On { down: false, .. } | Rise::Share { .. } => next.max(0.0),
                Rise::On { down: true, .. } => next.min(0.0),
                Rise::Plain => next,
            };
            Sample {
                x: hold.from.x,
                y: Some(next),
            }
        } else {
            let x = on(&self.spec.x().kind, hold.from.x, wide, hold.fine_x?);
            Sample { x, y: hold.from.y }
        };
        hold.moved(to)
    }

    /// Keeps a value that was moved the current one, where the host put it in.
    pub(in crate::view::charts) fn settle(&mut self, moved: &ValueMove) {
        let Some(number) = self.position(&moved.series) else {
            return;
        };
        let samples = &self.spec.all_series()[number].samples;
        let same = |&i: &usize| samples.get(i) == Some(&moved.to);
        let index = std::iter::once(moved.index)
            .chain(0..samples.len())
            .find(same);
        if let Some(index) = index.filter(|_| self.is_shown(&moved.series)) {
            self.current = Some(Current {
                series: moved.series.clone(),
                index,
            });
        }
    }

    /// Shows a spec with other values in the same view. Whether the plot could draw it.
    fn swap(&mut self, spec: ChartSpec) -> bool {
        let Ok(layers) = layers(&spec, &self.hidden) else {
            return false;
        };
        for layer in layers {
            // The plot has a layer of this identity.
            let _ = self.plot.replace_layer(layer);
        }
        self.orders = crate::model::chart::Orders::of(&spec);
        self.spec = spec;
        self.compute();
        true
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::model::chart::AxisSpec;

    const SIZE: [f32; 2] = [400.0, 200.0];

    fn axis(kind: AxisKind) -> AxisSpec {
        AxisSpec::new("", kind)
    }

    fn series(id: &str, mark: Mark, values: &[f64]) -> Series {
        let samples = values.iter().enumerate();
        let samples = samples.map(|(i, &y)| Sample {
            x: i as f64,
            y: Some(y),
        });
        Series::new(Id::new(id), id, mark, samples.collect::<Vec<_>>())
    }

    fn state(spec: ChartSpec) -> ChartState {
        let mut state = ChartState::new("c", spec).unwrap();
        state.plot.apply(PlotInput::Resize {
            width: SIZE[0],
            height: SIZE[1],
            scale: 1.0,
        });
        state
    }

    fn names(count: usize) -> AxisKind {
        AxisKind::Categories((0..count).map(|i| i.to_string()).collect())
    }

    /// Takes a value where it is drawn and brings it `by` points farther.
    fn drag(state: &mut ChartState, number: usize, index: usize, by: [f32; 2]) -> ValueMove {
        let sample = state.spec.all_series()[number].samples[index];
        let at = state.point(number, index, sample).unwrap();
        assert!(state.grasp((number, index), at));
        let to = [at[0] + by[0], at[1] + by[1]];
        state.carry(to);
        // What is drawn now is where the pointer is, but for the step.
        let sample = state.spec.all_series()[number].samples[index];
        let there = state.point_anywhere(number, index, sample);
        let side = usize::from(!state.spec.is_horizontal());
        // Only the end of the last share stays at the end of the whole.
        let last = state.spec.stacking() == Stacking::Shares && number == 1;
        assert!(
            last || (there[side] - to[side]).abs() <= 5.0,
            "{there:?} {to:?}"
        );
        state.put_down().unwrap()
    }

    #[test]
    fn drv020_a_value_follows_the_pointer_in_every_arrangement() {
        let bars = |stacking| {
            let plain = ChartSpec::new("", axis(names(3)), axis(AxisKind::Linear));
            plain
                .series(series("a", Mark::Bars, &[30.0, 40.0, 50.0]))
                .series(series("b", Mark::Bars, &[20.0, 10.0, 30.0]))
                .stacked(stacking)
        };
        for stacking in [Stacking::None, Stacking::Values, Stacking::Shares] {
            for (spec, by) in [
                (bars(stacking), [0.0, 24.0]),
                (bars(stacking).horizontal(), [-40.0, 0.0]),
            ] {
                let mut state = state(spec.clone());
                for number in 0..2 {
                    let moved = drag(&mut state, number, 1, by);
                    assert!(moved.to.y < moved.from.y, "{stacking:?} {moved:?}");
                    assert_eq!(moved.to.x, moved.from.x);
                    assert_eq!(moved.to.y.unwrap().fract(), 0.0);
                    assert_eq!(format!("{:?}", state.spec), format!("{spec:?}"));
                }
            }
        }
    }

    #[test]
    fn drv021_points_go_both_ways_and_lines_up_and_down_only() {
        let spec = |mark| {
            ChartSpec::new("", axis(AxisKind::Linear), axis(AxisKind::Linear)).series(series(
                "a",
                mark,
                &[10.0, 20.0, 30.0],
            ))
        };
        let moved = drag(&mut state(spec(Mark::Points)), 0, 1, [130.0, -30.0]);
        assert!(moved.to.x > 1.0 && moved.to.y > Some(20.0), "{moved:?}");
        let moved = drag(&mut state(spec(Mark::Line)), 0, 1, [130.0, -60.0]);
        assert_eq!(moved.to.x, 1.0);
    }

    #[test]
    fn drv022_a_logarithmic_axis_keeps_its_values_above_zero() {
        let spec = ChartSpec::new("", axis(AxisKind::Linear), axis(AxisKind::Log)).series(series(
            "a",
            Mark::Line,
            &[2.0, 300.0, 9000.0],
        ));
        let mut state = state(spec);
        state.current = Some(Current {
            series: Id::new("a"),
            index: 0,
        });
        assert!(state.grasp((0, 0), [0.0, 0.0]));
        state.carry([0.0, 900.0]);
        assert!(state.put_down().unwrap().to.y.unwrap() > 0.0);
        let mut value = 2.0;
        for _ in 0..4 {
            if let Some(moved) = state.nudged(false, false) {
                value = moved.to.y.unwrap();
                assert!(value > 0.0);
            }
        }
        assert!(value <= 2.0);
    }

    #[test]
    fn drv023_computed_values_and_bands_stay() {
        let mut own = series("a", Mark::Line, &[1.0, 2.0]);
        own.computed = true;
        let spec = ChartSpec::new("", axis(AxisKind::Linear), axis(AxisKind::Linear)).series(own);
        let mut state = state(spec);
        assert!(!state.grasp((0, 0), [0.0, 0.0]));
        let at = state.point_anywhere(0, 0, state.spec.all_series()[0].samples[0]);
        assert_eq!(state.graspable(at), None);
    }

    #[test]
    fn drv024_of_values_close_together_only_the_current_one_is_taken() {
        let values: Vec<f64> = (0..200).map(|_| 5.0).collect();
        let spec = ChartSpec::new("", axis(AxisKind::Linear), axis(AxisKind::Linear))
            .series(series("a", Mark::Line, &values));
        let mut state = state(spec);
        let at = state.point_anywhere(0, 90, state.spec.all_series()[0].samples[90]);
        assert_eq!(state.graspable(at), None);
        state.current = Some(Current {
            series: Id::new("a"),
            index: 90,
        });
        assert_eq!(state.graspable(at), Some((0, 90)));
    }

    #[test]
    fn drv025_a_drag_that_ends_where_it_began_changes_nothing() {
        let spec = ChartSpec::new("", axis(AxisKind::Linear), axis(AxisKind::Linear))
            .series(series("a", Mark::Line, &[1.25, 2.5]));
        let mut state = state(spec);
        assert!(state.grasp((0, 0), [10.0, 10.0]));
        state.carry([10.0, 90.0]);
        state.carry([10.0, 10.4]);
        assert_eq!(state.put_down(), None);
    }
}
