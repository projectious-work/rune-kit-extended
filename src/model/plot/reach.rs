//! How far the data of a plot reaches: the windows that show all of it, the values that have no
//! place on a logarithmic axis, and following the latest data.

use super::layer::Data;
use super::marks::BodyWidth;
use super::scale::Scale;
use super::state::PlotState;
use super::types::{Along, Axis, Viewport, Window};
use crate::model::base::Id;

const DAY_MS: f64 = 86_400_000.0;

/// A closed range of values, or none yet.
type Range = Option<(f64, f64)>;

fn join(a: Range, b: Range) -> Range {
    match (a, b) {
        (Some(a), Some(b)) => Some((a.0.min(b.0), a.1.max(b.1))),
        (one, other) => one.or(other),
    }
}

/// The kinds of both axes.
#[derive(Clone, Copy)]
pub(super) struct Kinds {
    pub(super) x: Axis,
    pub(super) y: Axis,
}

/// What the data step learns about one layer.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Reach {
    /// The x values that its drawing covers.
    x: Range,
    /// The y values that its drawing covers.
    y: Range,
    /// The end of the data: the largest x of an item, without the width of a bar or candle.
    end: Option<f64>,
    /// Values of zero or below on a logarithmic axis.
    left_out: usize,
}

impl Reach {
    /// Adds an item that covers `x` and `y`; a value below zero on a logarithmic axis is left
    /// out of the range.
    fn add(&mut self, axes: Kinds, end: f64, x: (f64, f64), y: (f64, f64)) {
        let held = |axis: Axis, (low, high): (f64, f64)| {
            let low = if axis.shows(low) { low } else { high };
            Some((low, high))
        };
        self.x = join(self.x, held(axes.x, x));
        self.y = join(self.y, held(axes.y, y));
        self.end = Some(self.end.map_or(end, |before| before.max(end)));
    }

    pub(super) fn of(data: &Data, body: BodyWidth, axes: Kinds) -> Reach {
        let mut reach = Reach::default();
        let shows = |x: f64, y: f64| axes.x.shows(x) && axes.y.shows(y);
        match data {
            Data::Line(samples) | Data::Scatter(samples) => {
                for s in samples.iter() {
                    let Some(y) = s.y else { continue };
                    if shows(s.x, y) {
                        reach.add(axes, s.x, (s.x, s.x), (y, y));
                    } else {
                        reach.left_out += 1;
                    }
                }
            }
            Data::Bars(samples, _) | Data::Area(samples, _) => {
                let (half, base) = match data {
                    Data::Bars(_, width) => (width / 2.0, 0.0),
                    Data::Area(_, base) => (0.0, *base),
                    _ => return reach,
                };
                for s in samples.iter() {
                    let Some(y) = s.y else { continue };
                    if shows(s.x, y) {
                        // A base without a place on the axis is its lower edge and adds nothing.
                        let base = if axes.y.shows(base) { base } else { y };
                        let wide = (s.x - half, s.x + half);
                        reach.add(axes, s.x, wide, (y.min(base), y.max(base)));
                    } else {
                        reach.left_out += 1;
                    }
                }
            }
            Data::Candles(candles) => {
                let half = body.map_or(0.0, |ms| 0.35 * ms as f64);
                for c in candles.iter() {
                    let t = c.t_ms as f64;
                    if shows(t, c.low) {
                        reach.add(axes, t, (t - half, t + half), (c.low, c.high));
                    } else {
                        reach.left_out += 1;
                    }
                }
            }
            Data::Reference(along, from, to) => {
                let (axis, range) = match along {
                    Along::X => (axes.x, &mut reach.x),
                    Along::Y => (axes.y, &mut reach.y),
                };
                if axis.shows(*from) {
                    *range = Some((*from, *to));
                } else if axis.shows(*to) {
                    *range = Some((*to, *to));
                }
            }
            Data::Intervals(items) => {
                for item in items.iter() {
                    let (start, end) = (item.span.start_ms as f64, item.span.end_ms as f64);
                    if axes.x.shows(start) {
                        let row = f64::from(item.row);
                        reach.add(axes, end, (start, end), (row, row + 1.0));
                    } else {
                        reach.left_out += 1;
                    }
                }
            }
        }
        reach
    }
}

/// The window from `low` to `high`, widened around them where the axis needs a wider one: by half
/// a unit on each side, half a day on a time axis, and from a half to twice the value on a
/// logarithmic axis.
fn window_of(axis: Axis, (low, high): (f64, f64)) -> Option<Window> {
    if let Ok(window) = Window::new(low, high)
        && axis.accepts(window)
    {
        return Some(window);
    }
    let middle = low / 2.0 + high / 2.0;
    let (start, end) = match axis {
        Axis::Log => (middle / 2.0, middle * 2.0),
        Axis::Time => (middle - DAY_MS / 2.0, middle + DAY_MS / 2.0),
        // Half a unit is nothing beside a very large value.
        _ => {
            let half = (middle.abs() * 1e-12).max(0.5);
            (middle - half, middle + half)
        }
    };
    Window::new(start, end).ok()
}

impl PlotState {
    /// The number of values of a layer that are zero or below on a logarithmic axis and are
    /// therefore drawn as missing; a candle or interval counts once. `None` for an unknown layer.
    pub fn left_out(&self, layer: &Id) -> Option<usize> {
        self.slot(layer).map(|slot| slot.reach.left_out)
    }

    /// The windows that show all data that can be shown; bars and areas include their base.
    /// `None` without data, or for data too far apart for one window.
    pub fn extent(&self) -> Option<Viewport> {
        let (x, y) = self.layers.iter().fold((None, None), |(x, y), slot| {
            (join(x, slot.reach.x), join(y, slot.reach.y))
        });
        Some(Viewport {
            x: window_of(self.x, x?)?,
            y: window_of(self.y, y?)?,
        })
    }

    /// Whether the x window moves along when a replaced or added layer moves the end of the
    /// data. A pan or zoom by the user turns this off.
    pub fn set_follow_latest(&mut self, on: bool) {
        self.follow = on;
    }

    /// Whether the plot follows the latest data.
    pub fn follows_latest(&self) -> bool {
        self.follow
    }

    /// Changes only the x window, so that a host can link the x axes of several plots. Returns
    /// `false`, and changes nothing, for a window that the axis does not allow.
    pub fn set_x_window(&mut self, x: Window) -> bool {
        let y = self.viewport.y;
        self.set_viewport(Viewport { x, y })
    }

    /// The largest x of all layers.
    pub(super) fn data_end(&self) -> Option<f64> {
        self.layers
            .iter()
            .filter_map(|slot| slot.reach.end)
            .reduce(f64::max)
    }

    /// Moves the x window by as far as the end of the data moved since it was at `before`, if the
    /// plot follows it. Whether it moved.
    pub(super) fn follow_end(&mut self, before: Option<f64>) -> bool {
        let (true, Some(before), Some(after)) = (self.follow, before, self.data_end()) else {
            return false;
        };
        let scale = Scale::new(self.x, self.viewport.x);
        let by = scale.transform(after) - scale.transform(before);
        match scale.moved(by).filter(|_| by != 0.0) {
            Some(x) => {
                self.viewport.x = x;
                true
            }
            None => false,
        }
    }
}
