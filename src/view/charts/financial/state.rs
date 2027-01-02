//! `FinancialState`: what the host keeps of one chart. It holds two plots, of prices and of
//! volumes, which always show the same window of time (`FIN-010`).

mod feed;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use feed::Following;

use crate::model::base::{Id, ModelError};
use crate::model::chart::{FinancialSpec, FinancialSummary, Period, PeriodMark};
use crate::model::plot::{Axis, Candle, Layer, PlotInput, PlotState, Sample, Viewport, Window};
use crate::view::patterns::columns::Widths;

/// The x units of one period where each takes one slot.
pub(super) const SLOT: i64 = 1000;
/// The least width in points that a mark gets (`FIN-013`).
const LEAST_SLOT: f64 = 7.0;
/// The least number of periods in view.
const LEAST_PERIODS: f64 = 5.0;
/// The room above and below the prices, as a share of their range.
const HEADROOM: f64 = 0.05;
/// The narrowest window of a time axis.
const MINUTE_MS: f64 = 60_000.0;

/// What the user did with a chart of prices.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum FinancialEvent {
    /// Other periods are in view, from `first` to `last`.
    ViewportChanged {
        /// The first period in view.
        first: usize,
        /// The last one.
        last: usize,
    },
    /// An overlay was hidden or shown.
    OverlayToggled {
        /// Which one.
        id: Id,
        /// Whether it is shown now.
        shown: bool,
    },
    /// The table took the place of the panes, or gave them back.
    TableToggled(bool),
    /// The user paused a live chart or let it follow its data again.
    FollowChanged(bool),
    /// The user chose a mark.
    Activated {
        /// Its first period.
        first: usize,
        /// Its last period.
        last: usize,
    },
}

/// One of the two panes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Pane {
    Price,
    Volume,
}

/// The marks when so many periods make one.
#[derive(Debug)]
pub(super) struct Level {
    pub(super) marks: Vec<PeriodMark>,
    /// The x of each mark.
    pub(super) at: Vec<i64>,
    /// The lowest and highest of each mark and of the shown overlays over its periods.
    range: Vec<(f64, f64)>,
}

/// The state of one chart of prices and volumes. The host keeps it and passes it to
/// [`FinancialChart`].
///
/// [`FinancialChart`]: super::FinancialChart
#[derive(Clone, Debug)]
pub struct FinancialState {
    pub(super) key: String,
    spec: FinancialSpec,
    /// The decimal places that averages are written with: those of the closes, at least 2.
    pub(super) places: usize,
    closes: Places,
    /// The time of each period.
    times: Arc<[i64]>,
    pub(super) averages: Arc<[Vec<Option<f64>>]>,
    summary: FinancialSummary,
    price: PlotState,
    volume: PlotState,
    hidden: BTreeSet<Id>,
    levels: BTreeMap<usize, Arc<Level>>,
    /// The periods of one mark.
    group: usize,
    /// The period that the current mark starts at or holds.
    pub(super) current: Option<usize>,
    table_shown: bool,
    /// How wide the columns of the table are.
    pub(super) widths: Widths,
    pub(super) pointer: Option<(Pane, [f32; 2])>,
    pub(super) size: [f32; 2],
    /// Whether the tools that have no room beside the title are shown.
    pub(super) tools: bool,
    pub(super) boxed: [f32; 2],
    /// Width, height and device scale of each plot.
    sizes: [[f32; 3]; 2],
    /// The window where the running drag began.
    pub(super) dragging: Option<Window>,
    /// What a live chart keeps.
    pub(super) following: Option<Following>,
}

/// What a window showed, to show the same after the data changed.
struct Seen {
    first_time: i64,
    first_at: i64,
    x: Window,
    /// Whether the window moves with the end.
    at_end: bool,
    /// Whether it shows all periods and keeps doing so.
    all: bool,
    gaps: bool,
}

#[cfg(test)]
thread_local! {
    /// How many closes were written out to count their decimal places.
    static WRITTEN: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many closes have each number of decimal places; the last counts 8 and more. Kept, so
/// that an update reads only the closes that it changes.
#[derive(Clone, Debug, Default)]
struct Places([usize; 9]);

/// The decimal places of a close, at most 8.
fn decimals(close: f64) -> usize {
    #[cfg(test)]
    WRITTEN.set(WRITTEN.get() + 1);
    let text = close.to_string();
    text.split_once('.')
        .map_or(0, |(_, after)| after.len())
        .min(8)
}

impl Places {
    fn of(spec: &FinancialSpec) -> Places {
        let mut places = Places::default();
        for period in spec.periods() {
            places.0[decimals(period.candle.close)] += 1;
        }
        places
    }

    /// The places that averages are written with: the most of a close, between 2 and 8.
    fn most(&self) -> usize {
        self.0.iter().rposition(|&n| n > 0).unwrap_or(0).max(2)
    }

    /// Follows the change from `old` to `new`, which is `old` with `incoming` merged in and
    /// the oldest periods dropped.
    fn follow(&mut self, old: &FinancialSpec, new: &FinancialSpec, incoming: &[Period]) {
        let close = |spec: &FinancialSpec, t: i64| {
            let periods = spec.periods();
            let at = periods.binary_search_by_key(&t, |p| p.candle.t_ms).ok()?;
            Some(periods[at].candle.close)
        };
        let from = new.periods().first().map_or(i64::MAX, |p| p.candle.t_ms);
        let dropped = old.periods().partition_point(|p| p.candle.t_ms < from);
        for period in &old.periods()[..dropped] {
            self.0[decimals(period.candle.close)] -= 1;
        }
        let times = incoming.iter().map(|p| p.candle.t_ms);
        for t in times.filter(|&t| t >= from).collect::<BTreeSet<_>>() {
            if let Some(value) = close(old, t) {
                self.0[decimals(value)] -= 1;
            }
            if let Some(value) = close(new, t) {
                self.0[decimals(value)] += 1;
            }
        }
    }
}

/// The smallest time between two periods.
fn least_step(spec: &FinancialSpec) -> i64 {
    let steps = spec.periods().windows(2);
    steps
        .map(|p| p[1].candle.t_ms.saturating_sub(p[0].candle.t_ms))
        .min()
        .unwrap_or(86_400_000)
}

impl FinancialState {
    /// The state of a chart under the element key `key`, which shows all periods.
    ///
    /// # Errors
    ///
    /// The first error of the description, as [`FinancialSpec::check`].
    pub fn new(key: impl Into<String>, spec: FinancialSpec) -> Result<FinancialState, ModelError> {
        spec.check()?;
        let axis = if spec.keeps_gaps() {
            Axis::Time
        } else {
            Axis::Linear
        };
        let unit = Window::new(0.0, 1.0)?;
        let view = Viewport { x: unit, y: unit };
        let averages: Arc<[_]> = spec.averages().into();
        let closes = Places::of(&spec);
        let mut state = FinancialState {
            key: key.into(),
            places: closes.most(),
            closes,
            times: spec.periods().iter().map(|p| p.candle.t_ms).collect(),
            summary: FinancialSummary::of(&spec, &averages),
            spec,
            averages,
            price: PlotState::new(axis, Axis::Linear, view),
            volume: PlotState::new(axis, Axis::Linear, view),
            hidden: BTreeSet::new(),
            levels: BTreeMap::new(),
            group: 1,
            current: None,
            table_shown: false,
            widths: Widths::default(),
            pointer: None,
            size: [0.0, 0.0],
            tools: false,
            boxed: [0.0, 0.0],
            sizes: [[0.0; 3]; 2],
            dragging: None,
            following: None,
        };
        state.fill()?;
        state.fit(state.full());
        Ok(state)
    }

    /// Replaces the data. The window keeps its periods, and moves with the end if the last one
    /// was in view (`FIN-025`); hidden overlays and the current mark stay.
    ///
    /// # Errors
    ///
    /// As [`FinancialState::new`]; then nothing changes.
    pub fn set_spec(&mut self, spec: FinancialSpec) -> Result<(), ModelError> {
        let mut next = FinancialState::new(self.key.clone(), spec)?;
        next.hidden = self
            .hidden
            .iter()
            .filter(|id| next.spec.overlays().iter().any(|o| &o.id == *id))
            .cloned()
            .collect();
        next.sizes = self.sizes;
        next.size = self.size;
        next.boxed = self.boxed;
        next.table_shown = self.table_shown;
        next.following = self.following.clone();
        for (pane, size) in [Pane::Price, Pane::Volume].into_iter().zip(self.sizes) {
            next.tell_size(pane, size);
        }
        next.levels.clear();
        next.redraw()?;
        let x = self.seen().and_then(|seen| next.kept_window(&seen));
        let x = x.unwrap_or_else(|| next.full());
        next.fit(x);
        next.current = self.current_time().and_then(|time| next.period_at(time));
        next.retell();
        *self = next;
        Ok(())
    }

    fn seen(&self) -> Option<Seen> {
        let (first, last) = self.shown_periods()?;
        let paused = self.following.as_ref().is_some_and(|f| f.paused);
        let at_end = last + 1 == self.spec.periods().len() && !paused;
        Some(Seen {
            first_time: self.spec.periods()[first].candle.t_ms,
            first_at: self.at(first),
            x: self.x(),
            at_end,
            all: first == 0 && at_end,
            gaps: self.spec.keeps_gaps(),
        })
    }

    /// The window that shows what `seen` did; `None` for all periods.
    fn kept_window(&self, seen: &Seen) -> Option<Window> {
        if seen.all || seen.gaps != self.spec.keeps_gaps() {
            return None;
        }
        let x = seen.x;
        let width = x.end() - x.start();
        let shift = if seen.at_end {
            self.full().end() - x.end()
        } else {
            let found = self
                .spec
                .periods()
                .partition_point(|p| p.candle.t_ms < seen.first_time);
            self.at(found) as f64 - seen.first_at as f64
        };
        Window::new(x.start() + shift, x.start() + shift + width).ok()
    }

    fn current_time(&self) -> Option<i64> {
        let period = self.spec.periods().get(self.current?)?;
        Some(period.candle.t_ms)
    }

    pub(super) fn period_at(&self, time: i64) -> Option<usize> {
        let periods = self.spec.periods();
        periods.binary_search_by_key(&time, |p| p.candle.t_ms).ok()
    }

    /// The time of the first period of the mark under the pointer.
    fn pointed_time(&self) -> Option<i64> {
        self.pointer?;
        let number = super::parts::pointed(self)?.number;
        let first = self.marks()?.marks.get(number)?.first;
        Some(self.spec.periods().get(first)?.candle.t_ms)
    }

    /// Puts other data in place; the layers and the window are still those of the old.
    fn take(&mut self, spec: FinancialSpec) {
        self.times = spec.periods().iter().map(|p| p.candle.t_ms).collect();
        self.averages = spec.averages().into();
        self.summary = FinancialSummary::of(&spec, &self.averages);
        self.spec = spec;
        self.levels.clear();
        self.level(self.group);
    }

    /// The description of the chart.
    pub fn spec(&self) -> &FinancialSpec {
        &self.spec
    }

    /// The facts of the data.
    pub fn summary(&self) -> &FinancialSummary {
        &self.summary
    }

    /// The plot of the price pane.
    pub fn price_plot(&self) -> &PlotState {
        &self.price
    }

    /// The plot of the volume pane.
    pub fn volume_plot(&self) -> &PlotState {
        &self.volume
    }

    /// How many periods one mark stands for.
    pub fn grouping(&self) -> usize {
        self.group
    }

    /// The time of each period, shared.
    pub(super) fn times(&self) -> Arc<[i64]> {
        Arc::clone(&self.times)
    }

    /// The x of the period at `i`.
    pub(super) fn at(&self, i: usize) -> i64 {
        let periods = self.spec.periods();
        if self.spec.keeps_gaps() {
            periods
                .get(i)
                .or(periods.last())
                .map_or(0, |p| p.candle.t_ms)
        } else {
            i as i64 * SLOT
        }
    }

    /// The x units between two periods that follow each other.
    pub(super) fn step(&self) -> i64 {
        if self.spec.keeps_gaps() {
            least_step(&self.spec)
        } else {
            SLOT
        }
    }

    /// The window of all periods, with half a period on each side.
    fn full(&self) -> Window {
        let count = self.spec.periods().len();
        let half = self.step() as f64 / 2.0;
        let start = self.at(0) as f64 - half;
        let end = self.at(count.saturating_sub(1)) as f64 + half;
        let least = if self.spec.keeps_gaps() {
            MINUTE_MS
        } else {
            1.0
        };
        Window::new(start, end.max(start + least)).unwrap_or_else(|_| self.price.viewport().x)
    }

    /// `x` kept within the data and no narrower than the least number of periods (`FIN-021`).
    fn held(&self, x: Window) -> Window {
        let full = self.full();
        let whole = full.end() - full.start();
        let mut least = LEAST_PERIODS * self.step() as f64;
        if self.spec.keeps_gaps() {
            least = least.max(MINUTE_MS);
        }
        let width = (x.end() - x.start()).clamp(least.min(whole), whole);
        // A zoom that was too deep stays about its middle.
        let middle = x.start() / 2.0 + x.end() / 2.0;
        let start = if x.end() - x.start() < width {
            middle - width / 2.0
        } else {
            x.start()
        };
        let start = start.clamp(full.start(), (full.end() - width).max(full.start()));
        Window::new(start, start + width).unwrap_or(full)
    }

    pub(super) fn x(&self) -> Window {
        self.price.viewport().x
    }

    /// The first and last period in view; `None` without one.
    pub fn shown_periods(&self) -> Option<(usize, usize)> {
        let x = self.x();
        let count = self.spec.periods().len();
        // Both searches rely on the x of the periods, which increase.
        let below = |limit: f64, or_equal: bool| {
            let (mut low, mut high) = (0, count);
            while low < high {
                let middle = low + (high - low) / 2;
                let at = self.at(middle) as f64;
                if at < limit || (or_equal && at == limit) {
                    low = middle + 1;
                } else {
                    high = middle;
                }
            }
            low
        };
        let first = below(x.start(), false);
        let end = below(x.end(), true);
        (first < end).then(|| (first, end - 1))
    }

    /// Shows the periods from `first` to `last`, as far as the data and the least number allow.
    /// Whether the window changed.
    pub fn show_periods(&mut self, first: usize, last: usize) -> bool {
        let count = self.spec.periods().len();
        if first > last || first >= count {
            return false;
        }
        let half = self.step() as f64 / 2.0;
        let start = self.at(first) as f64 - half;
        let end = self.at(last.min(count - 1)) as f64 + half;
        Window::new(start, end).is_ok_and(|x| self.fit(x))
    }

    /// Shows all periods; whether the window changed.
    pub fn show_all(&mut self) -> bool {
        self.fit(self.full())
    }

    /// How many periods make one mark in this window.
    fn grouping_for(&self, x: Window) -> usize {
        let width = f64::from(self.sizes[0][0]);
        if width <= 0.0 {
            return 1;
        }
        let points = width * self.step() as f64 / (x.end() - x.start());
        let wanted = (LEAST_SLOT / points).ceil().max(1.0) as usize;
        // Steps of about a fifth, so that zooming does not build marks for every width.
        let mut group = 1;
        while group < wanted.min(self.spec.periods().len()) {
            group += (group / 5).max(1);
        }
        group
    }

    fn level(&mut self, group: usize) -> Arc<Level> {
        if let Some(level) = self.levels.get(&group) {
            return Arc::clone(level);
        }
        let count = self.spec.periods().len();
        let marks: Vec<PeriodMark> = (0..count)
            .step_by(group)
            .filter_map(|first| {
                let last = (first + group - 1).min(count - 1);
                self.spec.mark(first, last)
            })
            .collect();
        let shown: Vec<&Vec<Option<f64>>> = self
            .spec
            .overlays()
            .iter()
            .zip(self.averages.iter())
            .filter(|(o, _)| !self.hidden.contains(&o.id))
            .map(|(_, values)| values)
            .collect();
        let range = marks.iter().map(|m| {
            let lines = shown
                .iter()
                .flat_map(|v| v[m.first..=m.last].iter().flatten());
            lines.fold((m.low, m.high), |(low, high), &v| (low.min(v), high.max(v)))
        });
        let range = range.collect();
        let at = marks
            .iter()
            .map(|m| self.at(m.first) / 2 + self.at(m.last) / 2)
            .collect();
        let level = Arc::new(Level { marks, at, range });
        self.levels.insert(group, Arc::clone(&level));
        level
    }

    /// The marks of the grouping in use.
    pub(super) fn marks(&self) -> Option<&Level> {
        self.levels.get(&self.group).map(Arc::as_ref)
    }

    /// The layers of the grouping in use: candles and overlays above, volumes below.
    fn layers(&mut self) -> Result<(Vec<Layer>, Layer), ModelError> {
        let level = self.level(self.group);
        let spacing = self.step().saturating_mul(self.group as i64);
        let candle = |t_ms, open, high, low, close| Candle {
            t_ms,
            open,
            high,
            low,
            close,
        };
        let prices: Vec<Candle> = level
            .marks
            .iter()
            .zip(&level.at)
            .map(|(m, &t)| candle(t, m.open, m.high, m.low, m.close))
            .collect();
        let volumes: Vec<Candle> = level
            .marks
            .iter()
            .zip(&level.at)
            .filter_map(|(m, &t)| {
                let v = m.volume?.min(f64::MAX);
                // A bar from zero, whose direction is that of the price.
                let rising = m.close >= m.open || v == 0.0;
                let (open, close) = if rising { (0.0, v) } else { (v, 0.0) };
                Some(candle(t, open, v, 0.0, close))
            })
            .collect();
        let prices = Layer::candles(Id::new("price"), prices.into())?.spaced(spacing);
        let openings = self.spec.shows_openings();
        let prices = match (openings, self.spec.is_ohlc()) {
            (false, _) => prices.closes(),
            (true, true) => prices.ohlc(),
            (true, false) => prices.hollow_rising(),
        };
        let volumes = Layer::candles(Id::new("volume"), volumes.into())?.spaced(spacing);
        let volumes = match openings {
            true => volumes.hollow_rising(),
            false => volumes.plain(),
        };
        let mut upper = vec![prices];
        for (number, overlay) in self.spec.overlays().iter().enumerate() {
            upper.push(self.line(number, &overlay.id)?);
        }
        Ok((upper, volumes))
    }

    /// The line of an overlay; a hidden one is empty, so that the others keep their look.
    fn line(&self, number: usize, id: &Id) -> Result<Layer, ModelError> {
        let hidden = self.hidden.contains(id);
        let samples: Vec<Sample> = self.averages[number]
            .iter()
            .enumerate()
            .filter(|_| !hidden)
            .map(|(i, &y)| Sample {
                x: self.at(i) as f64,
                y,
            })
            .collect();
        // Its own prefix, so that no identity of the host can meet the one of the candles.
        Layer::line(Id::new(format!("overlay/{id}")), samples.into())
    }

    /// Puts the layers of the first grouping into the plots.
    fn fill(&mut self) -> Result<(), ModelError> {
        let (upper, volumes) = self.layers()?;
        for layer in upper {
            self.price.add_layer(layer)?;
        }
        self.volume.add_layer(volumes)
    }

    /// Puts the layers of the grouping in use in place of those in the plots.
    fn redraw(&mut self) -> Result<(), ModelError> {
        let (upper, volumes) = self.layers()?;
        for layer in upper {
            self.price.replace_layer(layer)?;
        }
        self.volume.replace_layer(volumes)
    }

    /// The candle layers of another grouping.
    fn regroup(&mut self, group: usize) {
        if group == self.group {
            return;
        }
        self.group = group;
        // The data were checked when the state was made, so this cannot fail.
        if let Ok((upper, volumes)) = self.layers() {
            for layer in upper.into_iter().take(1) {
                let _ = self.price.replace_layer(layer);
            }
            let _ = self.volume.replace_layer(volumes);
        }
    }

    /// Shows the window `x` as far as allowed, with the value axes fitted to what is then in
    /// view (`FIN-012`). Whether the window of time changed.
    fn fit(&mut self, x: Window) -> bool {
        let x = self.held(x);
        let before = self.x();
        self.regroup(self.grouping_for(x));
        let level = self.level(self.group);
        let reach = self.step().saturating_mul(self.group as i64) as f64 / 2.0;
        let first = level
            .at
            .partition_point(|&t| (t as f64) < x.start() - reach);
        let (mut low, mut high, mut most) = (f64::INFINITY, f64::NEG_INFINITY, 0.0_f64);
        for i in (first..level.at.len()).take_while(|&i| level.at[i] as f64 <= x.end() + reach) {
            low = low.min(level.range[i].0);
            high = high.max(level.range[i].1);
            most = most.max(level.marks[i].volume.unwrap_or(0.0));
        }
        let price = price_window(low, high).unwrap_or_else(|| self.price.viewport().y);
        let top = if most > 0.0 {
            most * (1.0 + HEADROOM)
        } else {
            1.0
        };
        let volume =
            Window::new(0.0, top.min(f64::MAX)).unwrap_or_else(|_| self.volume.viewport().y);
        self.price.fit_viewport(Viewport { x, y: price });
        self.volume.fit_viewport(Viewport { x, y: volume });
        before != x
    }

    fn tell_size(&mut self, pane: Pane, [width, height, scale]: [f32; 3]) {
        let (plot, at) = match pane {
            Pane::Price => (&mut self.price, 0),
            Pane::Volume => (&mut self.volume, 1),
        };
        self.sizes[at] = [width, height, scale];
        plot.apply(PlotInput::Resize {
            width,
            height,
            scale,
        });
    }

    /// An input of one pane, which both follow. Whether the window of time changed.
    pub(super) fn apply(&mut self, pane: Pane, input: PlotInput) -> bool {
        let before = self.x();
        if let PlotInput::Resize {
            width,
            height,
            scale,
        } = input
        {
            self.tell_size(pane, [width, height, scale]);
            self.fit(before);
        } else {
            let plot = match pane {
                Pane::Price => &mut self.price,
                Pane::Volume => &mut self.volume,
            };
            plot.apply(input);
            let x = plot.viewport().x;
            // Only a change of time moves the other pane; the engine does not move the values.
            if x != before {
                self.fit(x);
            }
        }
        self.x() != before
    }

    /// Whether the overlay is shown; `false` for an unknown one.
    pub fn is_shown(&self, id: &Id) -> bool {
        self.spec.overlays().iter().any(|o| &o.id == id) && !self.hidden.contains(id)
    }

    /// Hides or shows an overlay; `false`, and nothing changes, for an unknown one and one that
    /// is so already.
    pub fn set_shown(&mut self, id: &Id, shown: bool) -> bool {
        let overlays = self.spec.overlays();
        let Some(number) = overlays.iter().position(|o| &o.id == id) else {
            return false;
        };
        if self.is_shown(id) == shown {
            return false;
        }
        if shown {
            self.hidden.remove(id);
        } else {
            self.hidden.insert(id.clone());
        }
        // The ranges of the marks count the shown overlays only.
        self.levels.clear();
        let x = self.x();
        self.level(self.group);
        if let Ok(line) = self.line(number, id) {
            // The plot has a layer of this identity.
            let _ = self.price.replace_layer(line);
        }
        self.fit(x);
        true
    }

    /// Whether the table takes the place of the panes.
    pub fn shows_table(&self) -> bool {
        self.table_shown
    }

    /// Shows the table or the panes.
    pub fn set_table(&mut self, on: bool) {
        self.table_shown = on;
        self.pointer = None;
        self.dragging = None;
        self.price.apply(PlotInput::Cancel);
        self.volume.apply(PlotInput::Cancel);
    }

    /// The number of the current mark.
    pub(super) fn current_mark(&self) -> Option<usize> {
        self.current.map(|i| i / self.group)
    }

    /// Makes the mark at `number` current and brings it into view.
    fn make_current(&mut self, number: usize) {
        let Some(level) = self.marks() else { return };
        let Some((&mark, &at)) = level.marks.get(number).zip(level.at.get(number)) else {
            return;
        };
        self.current = Some(mark.first);
        let x = self.x();
        let half = self.step() as f64 / 2.0 * self.group as f64;
        let (low, high) = (at as f64 - half, at as f64 + half);
        let shift = (low - x.start()).min(0.0) + (high - x.end()).max(0.0);
        let inside = (x.start()..=x.end()).contains(&(at as f64));
        if !inside && let Ok(moved) = Window::new(x.start() + shift, x.end() + shift) {
            self.fit(moved);
        }
    }

    /// The numbers of the marks in view.
    pub(super) fn marks_in_view(&self) -> Option<(usize, usize)> {
        let level = self.marks()?;
        let x = self.x();
        let first = level.at.partition_point(|&t| (t as f64) < x.start());
        let end = level.at.partition_point(|&t| (t as f64) <= x.end());
        (first < end).then(|| (first, end - 1))
    }

    /// The current mark one to the left or right, or the first or last of all. Without a current
    /// one a step starts inside the view. Whether there is a current mark.
    pub(super) fn step_mark(&mut self, by: Option<bool>, to_end: Option<bool>) -> bool {
        let count = self.marks().map_or(0, |l| l.marks.len());
        if count == 0 {
            return false;
        }
        let next = match (to_end, self.current_mark(), by) {
            (Some(end), ..) => {
                if end {
                    count - 1
                } else {
                    0
                }
            }
            (None, Some(at), Some(true)) => (at + 1).min(count - 1),
            (None, Some(at), _) => at.saturating_sub(1),
            (None, None, forward) => {
                let (first, last) = self.marks_in_view().unwrap_or((0, count - 1));
                if forward == Some(true) { first } else { last }
            }
        };
        self.make_current(next);
        true
    }

    /// Leaves no mark current; `false` without one.
    pub(super) fn clear_current(&mut self) -> bool {
        self.current.take().is_some()
    }

    /// Zooms time by `factor` about the current mark, or else the middle.
    pub(super) fn zoom(&mut self, factor: f64) -> bool {
        let x = self.x();
        let current = self
            .current_mark()
            .and_then(|m| self.marks()?.at.get(m).copied())
            .map(|t| t as f64)
            .filter(|t| (x.start()..=x.end()).contains(t));
        let about = current.unwrap_or(x.start() / 2.0 + x.end() / 2.0);
        let start = about + (x.start() - about) / factor;
        let end = about + (x.end() - about) / factor;
        Window::new(start, end).is_ok_and(|x| self.fit(x))
    }

    /// Moves time by the width of the window, `by` times.
    pub(super) fn pan(&mut self, by: f64) -> bool {
        let x = self.x();
        let shift = (x.end() - x.start()) * by;
        Window::new(x.start() + shift, x.end() + shift).is_ok_and(|x| self.fit(x))
    }
}

/// The window of prices from `low` to `high` with headroom; a flat price gets room around it.
fn price_window(low: f64, high: f64) -> Option<Window> {
    if !(low.is_finite() && high.is_finite()) {
        return None;
    }
    // A range that is only the noise of an average is a flat price.
    let spread = if Window::new(low, high).is_ok() {
        high - low
    } else {
        0.0
    };
    let room = if spread > 0.0 {
        spread * HEADROOM
    } else {
        (low.abs() * 0.01).max(0.5)
    };
    Window::readable(Axis::Linear, low - room, high + room)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;
    use crate::model::chart::{Average, Overlay};

    #[test]
    fn fin041_marks_are_built_only_when_the_grouping_changes() {
        let periods: Vec<Period> = (0..1000)
            .map(|i| Period {
                candle: Candle {
                    t_ms: i * 86_400_000,
                    open: 1.0,
                    high: 2.0,
                    low: 0.5,
                    close: 1.5,
                },
                volume: None,
            })
            .collect();
        let spec = FinancialSpec::new("Price", periods);
        let mut state = FinancialState::new("chart", spec).unwrap();
        assert!(state.show_periods(100, 199));
        let group = state.grouping();
        let built = Arc::clone(&state.levels[&group]);
        assert!(state.pan(1.0));
        assert_eq!(state.grouping(), group);
        assert!(Arc::ptr_eq(&built, &state.levels[&group]));
    }

    fn period(t: i64, close: f64) -> Period {
        let candle = Candle {
            t_ms: t * 86_400_000,
            open: close,
            high: close,
            low: close,
            close,
        };
        Period {
            candle,
            volume: None,
        }
    }

    #[test]
    fn liv043_an_update_writes_out_only_the_closes_it_changes() {
        let periods: Vec<Period> = (0..1000).map(|i| period(i, 1.5)).collect();
        let spec = FinancialSpec::new("Price", periods);
        let mut state = FinancialState::new("chart", spec).unwrap();
        WRITTEN.set(0);
        state.update(&[period(1000, 1.25)]).unwrap();
        assert!(WRITTEN.get() <= 1, "{}", WRITTEN.get());
        assert_eq!(state.places, 2);
    }

    #[test]
    fn liv043_the_places_follow_replaced_and_dropped_closes() {
        let spec = FinancialSpec::new("Price", vec![period(0, 1.125), period(1, 1.5)]);
        let mut state = FinancialState::new("chart", spec).unwrap();
        assert_eq!(state.places, 3);
        state
            .update(&[period(1, 1.000_05), period(1, 1.000_005)])
            .unwrap();
        assert_eq!(state.places, 6);
        state.update(&[period(1, 1.5)]).unwrap();
        assert_eq!(state.places, 3);
        state.set_history(Some(2)).unwrap();
        state.update(&[period(2, 2.5)]).unwrap();
        assert_eq!(state.places, 2);
        // An older period that the history drops at once leaves no trace.
        state.update(&[period(0, 1.000_000_1)]).unwrap();
        assert_eq!(state.places, 2);
    }

    #[test]
    fn fin012_nearly_flat_prices_are_in_view() {
        for price in [1e-12, 100.1, 1234.1, 1e17] {
            let periods: Vec<Period> = (0..5).map(|i| period(i, price)).collect();
            let average = Overlay::new(Id::new("a"), "A", Average::Simple(3));
            let spec = FinancialSpec::new("Price", periods).overlay(average);
            let state = FinancialState::new("chart", spec).unwrap();
            let y = state.price.viewport().y;
            assert!(y.start() <= price && price <= y.end(), "{price:e}: {y:?}");
        }
        // A spread far below what one can zoom to is still shown.
        let spec = FinancialSpec::new("Price", vec![period(0, 100.0), period(1, 100.0 + 2e-11)]);
        let state = FinancialState::new("chart", spec).unwrap();
        let y = state.price.viewport().y;
        assert!(
            y.start() < 100.0 + 1.0 && y.end() > 100.0 && y.end() < 102.0,
            "{y:?}"
        );
    }
}
