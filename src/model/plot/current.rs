//! The current item: the one that the keyboard is on (`PlotState::step`).

use super::hit::{Hit, HitValue};
use super::layer::{Data, Layer};
use super::project::Projection;
use super::samples::Samples;
use super::scale::Scale;
use super::select::interval_visible;
use super::spread::{Bubbles, Ribbon};
use super::state::PlotState;
use super::types::Window;

/// Where [`PlotState::step`] goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Step {
    /// The next present item of the layer; at its last item, that one again.
    Next,
    /// The present item before; at the first, that one again.
    Previous,
    /// The first present item of the layer.
    First,
    /// The last present item of the layer.
    Last,
    /// The nearest item in x of the next layer that has one.
    NextLayer,
    /// The nearest item in x of the layer before that has one.
    PreviousLayer,
}

/// The values of a line that is drawn through more places than it has values.
fn values(layer: &Layer) -> Option<&Samples> {
    let values = layer.extras.values.as_ref();
    values.filter(|_| matches!(layer.data, Data::Line(_)))
}

fn len(layer: &Layer) -> usize {
    if let Some(values) = values(layer) {
        return values.len();
    }
    match &layer.data {
        Data::Line(s) | Data::Scatter(s) | Data::Bars(s, _) | Data::Area(s, _) => s.len(),
        Data::Candles(c) => c.len(),
        Data::Intervals(i) => i.len(),
        Data::Spans(s) => s.samples.len(),
        Data::Ribbon(r) => r.samples.len(),
        Data::Bubbles(b) => b.samples.len(),
        Data::Reference(..) => 0,
    }
}

/// The item at `index`, if it is present and the axes have a place for it.
fn item(layer: &Layer, index: usize, p: &Projection) -> Option<HitValue> {
    if let Some(values) = values(layer) {
        let sample = values.get(index)?;
        return p.shown(sample).map(|_| HitValue::Sample(*sample));
    }
    match &layer.data {
        Data::Line(s) | Data::Scatter(s) | Data::Bars(s, _) | Data::Area(s, _) => {
            let sample = s.get(index)?;
            p.shown(sample).map(|_| HitValue::Sample(*sample))
        }
        Data::Candles(c) => c
            .get(index)
            .filter(|c| p.shows_candle(c))
            .map(|c| HitValue::Candle(*c)),
        Data::Intervals(i) => i
            .get(index)
            .filter(|i| p.x.shows(i.span.start_ms as f64))
            .map(|i| HitValue::Interval(i.clone())),
        Data::Spans(s) => s
            .sample(index)
            .filter(|s| s.y.is_some())
            .map(HitValue::Sample),
        Data::Ribbon(Ribbon { samples, .. }) | Data::Bubbles(Bubbles { samples, .. }) => {
            let sample = samples.get(index)?;
            p.shown(sample).map(|_| HitValue::Sample(*sample))
        }
        Data::Reference(..) => None,
    }
}

/// The x values and the y values that an item covers.
fn covers(value: &HitValue) -> ((f64, f64), (f64, f64)) {
    match value {
        HitValue::Sample(s) => {
            let y = s.y.unwrap_or(0.0);
            ((s.x, s.x), (y, y))
        }
        HitValue::Candle(c) => ((c.t_ms as f64, c.t_ms as f64), (c.close, c.close)),
        HitValue::Interval(i) => {
            let row = f64::from(i.row);
            let x = (i.span.start_ms as f64, i.span.end_ms as f64);
            (x, (row, row + 1.0))
        }
    }
}

fn inside(value: &HitValue, p: &Projection) -> bool {
    match value {
        HitValue::Interval(item) => interval_visible(item, p),
        other => {
            let ((x, _), (y, _)) = covers(other);
            p.view.x.contains(x) && p.view.y.contains(y)
        }
    }
}

fn hit(layer: &Layer, index: usize, value: HitValue) -> Hit {
    Hit {
        layer: layer.id.clone(),
        index,
        value,
    }
}

/// The first of the items of `indices` that is present and that `keep` accepts.
fn first_of(
    layer: &Layer,
    mut indices: impl Iterator<Item = usize>,
    p: &Projection,
    keep: impl Fn(&HitValue) -> bool,
) -> Option<Hit> {
    indices.find_map(|i| {
        let value = item(layer, i, p).filter(&keep)?;
        Some(hit(layer, i, value))
    })
}

/// The window that has `low..high` in it and lies least far from the one of `scale`, with the
/// same width; `None` if they are in it already. A range wider than the window fills it.
fn reveal(scale: Scale, window: Window, low: f64, high: f64) -> Option<Window> {
    let point = low == high;
    let seen = if point {
        window.contains(low)
    } else {
        low < window.end() && high > window.start()
    };
    if seen {
        return None;
    }
    let width = scale.span();
    let fits = scale.transform(high) - scale.transform(low) <= width;
    let from = |start: f64| (start, scale.inverse(scale.transform(start) + width));
    let to = |end: f64| (scale.inverse(scale.transform(end) - width), end);
    let before = high <= window.start();
    let (start, end) = match (before, fits) {
        (true, true) => from(low),
        (true, false) => to(high),
        (false, true) => to(high),
        (false, false) => from(low),
    };
    Window::new(start, end).ok()
}

impl PlotState {
    /// The current item.
    pub fn current(&self) -> Option<&Hit> {
        self.current.as_ref()
    }

    /// Leaves no item current.
    pub fn clear_current(&mut self) {
        if self.current.take().is_some() {
            self.run_overlay();
        }
    }

    /// Makes another item the current one and returns it with its original values; the viewport
    /// moves as little as it takes to show it. Without a current item every step starts at the
    /// first present item inside the viewport of the first layer that has one. `None` if the plot
    /// has no present item.
    pub fn step(&mut self, step: Step) -> Option<Hit> {
        let p = self.projection();
        let next = match &self.current {
            Some(current) => self.stepped(current, step, &p)?,
            None => self.start(&p)?,
        };
        let changed = self.current.as_ref() != Some(&next);
        self.current = Some(next.clone());
        if !self.show_item(&next.value) && changed {
            self.run_overlay();
        }
        Some(next)
    }

    fn start(&self, p: &Projection) -> Option<Hit> {
        let search = |keep: &dyn Fn(&HitValue) -> bool| {
            self.layers
                .iter()
                .find_map(|s| first_of(&s.layer, 0..len(&s.layer), p, keep))
        };
        search(&|value| inside(value, p)).or_else(|| search(&|_| true))
    }

    fn stepped(&self, current: &Hit, step: Step, p: &Projection) -> Option<Hit> {
        let at = self
            .layers
            .iter()
            .position(|s| s.layer.id == current.layer)?;
        let layer = &self.layers[at].layer;
        let all = 0..len(layer);
        let any = |_: &HitValue| true;
        let found = match step {
            Step::Next => first_of(layer, current.index + 1..all.end, p, any),
            Step::Previous => first_of(layer, (0..current.index).rev(), p, any),
            Step::First => first_of(layer, all, p, any),
            Step::Last => first_of(layer, all.rev(), p, any),
            Step::NextLayer => self.nearest(at + 1..self.layers.len(), current, p),
            Step::PreviousLayer => self.nearest((0..at).rev(), current, p),
        };
        Some(found.unwrap_or_else(|| current.clone()))
    }

    /// The item nearest in x to the current one, of the first layer of `layers` that has a
    /// present item; among equals the lowest index.
    fn nearest(
        &self,
        mut layers: impl Iterator<Item = usize>,
        current: &Hit,
        p: &Projection,
    ) -> Option<Hit> {
        let x = |value: &HitValue| p.x.transform(covers(value).0.0);
        let target = x(&current.value);
        layers.find_map(|at| {
            let layer = &self.layers[at].layer;
            (0..len(layer))
                .filter_map(|i| item(layer, i, p).map(|value| (i, value)))
                .min_by(|a, b| {
                    (x(&a.1) - target)
                        .abs()
                        .total_cmp(&(x(&b.1) - target).abs())
                })
                .map(|(i, value)| hit(layer, i, value))
        })
    }

    /// Moves the viewport to the item if it lies outside, which ends following. Whether it moved.
    fn show_item(&mut self, value: &HitValue) -> bool {
        let p = self.projection();
        let (x, y) = covers(value);
        let new_x = reveal(p.x, p.view.x, x.0, x.1);
        let new_y = reveal(p.y, p.view.y, y.0, y.1);
        if new_x.is_none() && new_y.is_none() {
            return false;
        }
        self.viewport.x = new_x.unwrap_or(self.viewport.x);
        self.viewport.y = new_y.unwrap_or(self.viewport.y);
        self.follow = false;
        self.relayout();
        true
    }

    /// Finds the current item again after its layer was replaced: the one with its identity, or
    /// else at its x. Without one, no item stays current.
    pub(super) fn keep_current(&mut self, replaced: &Layer) {
        let Some(current) = self.current.take_if(|c| c.layer == replaced.id) else {
            return;
        };
        let p = self.projection();
        let same = |value: &HitValue| match (&current.value, value) {
            (HitValue::Interval(a), HitValue::Interval(b)) => a.id == b.id,
            (HitValue::Interval(_), _) | (_, HitValue::Interval(_)) => false,
            (before, now) => covers(before).0 == covers(now).0,
        };
        // The same place first, so that samples at one x stay apart.
        let order = std::iter::once(current.index).chain(0..len(replaced));
        self.current = first_of(replaced, order, &p, same);
    }
}
