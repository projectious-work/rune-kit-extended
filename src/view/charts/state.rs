//! `ChartState`: what the host keeps of one chart, and what each action does to it.

use std::cell::OnceCell;
use std::collections::BTreeSet;

mod feed;

use feed::Following;

use super::window::change_x;
use crate::model::base::{Id, ModelError};
use crate::model::chart::{
    AxisKind, ChartSpec, ChartSummary, ChartTable, Feed, Mark, Orders, Reach, Series, SeriesValue,
    drawn_x, home, layers, values_at,
};
use crate::model::plot::{DragMode, Layer, PlotInput, PlotState, Sample, Scale, Viewport, Window};

/// What the user did with a chart. Everything but [`ChartEvent::Activated`] is in the
/// [`ChartState`] already when it is reported.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum ChartEvent {
    /// The chart shows other windows now.
    ViewportChanged(Viewport),
    /// The selected range of x, or nothing. On an axis of categories the category `i` covers
    /// `i` to `i + 1`, as in the viewport.
    SelectionChanged(Option<Window>),
    /// A series was hidden or shown.
    SeriesToggled {
        /// Which one.
        series: Id,
        /// Whether it is shown now.
        shown: bool,
    },
    /// The table took the place of the plot, or gave it back.
    TableToggled(bool),
    /// The user paused a live chart or let it follow its data again.
    FollowChanged(bool),
    /// The user chose a value.
    Activated {
        /// Its series.
        series: Id,
        /// Its position in the data of the series.
        index: usize,
        /// The sample as the host gave it.
        sample: Sample,
    },
}

/// Where the keyboard goes.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Step {
    Previous,
    Next,
    First,
    Last,
    SeriesBefore,
    SeriesAfter,
}

/// The current item: a sample of a shown series.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Current {
    pub(super) series: Id,
    pub(super) index: usize,
}

/// A current item with its series.
#[derive(Clone, Copy)]
pub(super) struct Item<'a> {
    pub(super) series: &'a Series,
    /// The number of the series among all, which gives it its look.
    pub(super) number: usize,
    pub(super) index: usize,
    pub(super) sample: Sample,
}

/// The state of one chart (`CHT-001`). The host keeps it and passes it to [`ChartView`].
///
/// [`ChartView`]: super::ChartView
#[derive(Clone, Debug)]
pub struct ChartState {
    pub(super) key: String,
    spec: ChartSpec,
    plot: PlotState,
    hidden: BTreeSet<Id>,
    orders: Orders,
    summary: ChartSummary,
    /// Made when it is first read.
    table: OnceCell<ChartTable>,
    /// What appending needs, of a live chart.
    feed: Option<Feed>,
    pub(super) following: Following,
    /// How often the summary and table were computed.
    computed: u64,
    table_shown: bool,
    pub(super) current: Option<Current>,
    /// The x range of the item where a selection by keyboard began.
    anchor: Option<(f64, f64)>,
    pub(super) selecting: bool,
    /// The place of the pointer in the plot.
    pub(super) pointer: Option<[f32; 2]>,
    /// The size of the chart and of the box of its plot, as last laid out.
    pub(super) size: [f32; 2],
    pub(super) plot_box: [f32; 2],
    scale: f32,
    /// The size of the plot as last told by the surface.
    plot_size: [f32; 2],
    /// Whether a running drag has moved the viewport; `None` without a drag.
    pub(super) dragging: Option<bool>,
}

fn fresh(spec: &ChartSpec, hidden: &BTreeSet<Id>) -> Result<Viewport, ModelError> {
    home(spec, hidden).ok_or(ModelError::InvalidDomain)
}

fn plot_of(spec: &ChartSpec, view: Viewport, layers: Vec<Layer>) -> Result<PlotState, ModelError> {
    let mut plot = PlotState::new(spec.x().plot_axis(), spec.y().plot_axis(), view);
    for layer in layers {
        plot.add_layer(layer)?;
    }
    Ok(plot)
}

/// Whether there is nothing that a viewport could be for.
fn no_data(spec: &ChartSpec) -> bool {
    spec.references().is_empty() && spec.all_series().iter().all(|s| s.samples.is_empty())
}

impl ChartState {
    /// The state of a chart under the element key `key`, which shows all its data.
    ///
    /// # Errors
    ///
    /// The first error of the description, as [`ChartSpec::check`]; also
    /// [`ModelError::InvalidDomain`] for data too far apart for one window.
    pub fn new(key: impl Into<String>, spec: ChartSpec) -> Result<ChartState, ModelError> {
        spec.check()?;
        let hidden = BTreeSet::new();
        let view = fresh(&spec, &hidden)?;
        let plot = plot_of(&spec, view, layers(&spec, &hidden)?)?;
        let mut state = ChartState {
            key: key.into(),
            orders: Orders::of(&spec),
            spec,
            plot,
            hidden,
            summary: ChartSummary::default(),
            table: OnceCell::new(),
            feed: None,
            following: Following::default(),
            computed: 0,
            table_shown: false,
            current: None,
            anchor: None,
            selecting: false,
            pointer: None,
            size: [0.0, 0.0],
            plot_box: [0.0, 0.0],
            scale: 1.0,
            plot_size: [0.0, 0.0],
            dragging: None,
        };
        state.compute();
        Ok(state)
    }

    /// The summary and table, which change with the data and the shown series only
    /// (`CHT-060`).
    fn compute(&mut self) {
        self.computed += 1;
        self.summary = ChartSummary::of(&self.spec, &self.orders, &self.hidden);
        self.table = OnceCell::new();
    }

    /// Replaces the chart. The viewport, hidden series, selection and current item stay where
    /// the new data have them; a chart without data takes the viewport of the new ones
    /// (`CHT-005`).
    ///
    /// # Errors
    ///
    /// As [`ChartState::new`]; then nothing changes.
    pub fn set_spec(&mut self, mut spec: ChartSpec) -> Result<(), ModelError> {
        spec.check()?;
        // A live chart stays live, so the new data must be fit for it too.
        let feed = match &self.feed {
            Some(old) => {
                let mut feed = Feed::new(&mut spec, old.live)?;
                feed.work += old.work;
                Some(feed)
            }
            None => None,
        };
        let ids = || spec.all_series().iter().map(|s| &s.id);
        let mut hidden: BTreeSet<Id> = ids()
            .filter(|id| self.hidden.contains(id))
            .cloned()
            .collect();
        if hidden.len() == spec.all_series().len() {
            hidden.clear();
        }
        let same_axes = spec.x().plot_axis() == self.spec.x().plot_axis()
            && spec.y().plot_axis() == self.spec.y().plot_axis();
        let keep = same_axes && !no_data(&self.spec);
        let view = if keep {
            self.plot.viewport()
        } else {
            fresh(&spec, &hidden)?
        };
        let layers = layers(&spec, &hidden)?;
        let names = |s: &ChartSpec| {
            let series = s.all_series().iter().map(|s| s.id.clone());
            let references = s.references().iter().map(|r| r.id.clone());
            references.chain(series).collect::<Vec<_>>()
        };
        if keep && names(&spec) == names(&self.spec) {
            // In place, so that a plot that follows the latest data moves with them.
            for layer in layers {
                self.plot.replace_layer(layer)?;
            }
        } else {
            let mut plot = plot_of(&spec, view, layers)?;
            if keep {
                plot.set_selection(self.plot.selection());
                plot.set_follow_latest(self.plot.follows_latest());
            }
            self.plot = plot;
            self.apply_size();
            self.apply_drag_mode();
        }
        let before = self.current_sample();
        self.orders = Orders::of(&spec);
        self.spec = spec;
        self.hidden = hidden;
        self.anchor = None;
        self.keep_current(before);
        self.feed = feed;
        self.compute();
        let view = self.follows().then(|| self.followed(false));
        self.refill(view);
        self.retell();
        Ok(())
    }

    fn apply_size(&mut self) {
        let (width, height) = (self.plot_size[0], self.plot_size[1]);
        let scale = self.scale;
        self.plot.apply(PlotInput::Resize {
            width,
            height,
            scale,
        });
    }

    fn apply_drag_mode(&mut self) {
        self.plot.set_drag_mode(if self.selecting {
            DragMode::Select
        } else {
            DragMode::Pan
        });
    }

    /// The description of the chart.
    pub fn spec(&self) -> &ChartSpec {
        &self.spec
    }

    /// The plot: viewport, selection and following. The items that it draws and hits are not
    /// always at the positions of the data; [`ChartState::values_at`] gives those.
    pub fn plot(&self) -> &PlotState {
        &self.plot
    }

    /// The plot, to set the viewport, selection or following.
    pub fn plot_mut(&mut self) -> &mut PlotState {
        &mut self.plot
    }

    /// Shows all data of the shown series and all reference marks.
    pub fn reset_viewport(&mut self) {
        let Some(view) = home(&self.spec, &self.hidden) else {
            return;
        };
        if !self.plot.set_viewport(view) {
            // Data closer together than one can zoom to still are shown.
            let layers = layers(&self.spec, &self.hidden);
            if let Ok(mut plot) = layers.and_then(|l| plot_of(&self.spec, view, l)) {
                plot.set_selection(self.plot.selection());
                plot.set_follow_latest(self.plot.follows_latest());
                self.plot = plot;
                self.apply_size();
                self.apply_drag_mode();
            }
        }
        self.refill(None);
    }

    /// Whether the series is shown; `false` for an unknown one.
    pub fn is_shown(&self, series: &Id) -> bool {
        self.position(series).is_some() && !self.hidden.contains(series)
    }

    fn position(&self, series: &Id) -> Option<usize> {
        self.spec.all_series().iter().position(|s| &s.id == series)
    }

    /// Hides or shows a series without changing the viewport. `false`, and nothing changes, for
    /// an unknown series, one that is so already, and the last shown one (`CHT-006`).
    pub fn set_shown(&mut self, series: &Id, shown: bool) -> bool {
        let last = !shown && self.spec.all_series().len() == self.hidden.len() + 1;
        if self.position(series).is_none() || self.is_shown(series) == shown || last {
            return false;
        }
        if shown {
            self.hidden.remove(series);
        } else {
            self.hidden.insert(series.clone());
        }
        if self.current.as_ref().is_some_and(|c| &c.series == series) && !shown {
            self.current = None;
            self.anchor = None;
        }
        // Hiding a series is no new data, so a plot that follows them stays.
        let follows = self.plot.follows_latest();
        self.plot.set_follow_latest(false);
        for layer in layers(&self.spec, &self.hidden).unwrap_or_default() {
            // The plot has a layer of this identity.
            let _ = self.plot.replace_layer(layer);
        }
        self.plot.set_follow_latest(follows);
        self.compute();
        self.refill(None);
        self.retell();
        true
    }

    /// For each shown series, the original sample nearest to `x`: of the same category, or else
    /// drawn at most 8 points away while the plot has a size (`CHT-007`). On an axis of
    /// categories `x` is the position of a category.
    pub fn values_at(&self, x: f64) -> Vec<SeriesValue> {
        let reach = if self.spec.categories().is_some() {
            Reach::Category
        } else {
            let scale = Scale::new(self.spec.x().plot_axis(), self.plot.viewport().x);
            Reach::Points(scale, self.plot.scene().size().0)
        };
        values_at(&self.spec, &self.orders, &self.hidden, &reach, x)
    }

    /// The facts of the shown series.
    pub fn summary(&self) -> &ChartSummary {
        &self.summary
    }

    /// The values of the shown series as a table.
    pub fn table(&self) -> &ChartTable {
        self.table
            .get_or_init(|| ChartTable::of(&self.spec, &self.orders, &self.hidden))
    }

    /// Whether the table takes the place of the plot.
    pub fn shows_table(&self) -> bool {
        self.table_shown
    }

    /// Shows the table or the plot.
    pub fn set_table(&mut self, on: bool) {
        self.table_shown = on;
        self.pointer = None;
        self.dragging = None;
        if on {
            self.plot.apply(PlotInput::Cancel);
            self.plot.apply(PlotInput::Hover { at: None });
        }
    }

    pub(super) fn set_selecting(&mut self, on: bool) {
        self.selecting = on;
        self.apply_drag_mode();
    }

    pub(super) fn resized(&mut self, width: f32, height: f32, scale: f32) {
        self.plot_size = [width, height];
        self.scale = scale;
    }

    /// Whether the value of a sample can be current: present, with a place on both axes.
    fn present(&self, sample: Sample) -> bool {
        let x_log = self.spec.x().kind == AxisKind::Log;
        let y_log = self.spec.y().kind == AxisKind::Log;
        sample
            .y
            .is_some_and(|y| (!y_log || y > 0.0) && (!x_log || sample.x > 0.0))
    }

    pub(super) fn item(&self) -> Option<Item<'_>> {
        let current = self.current.as_ref()?;
        let number = self.position(&current.series)?;
        let series = &self.spec.all_series()[number];
        let sample = *series.samples.get(current.index)?;
        Some(Item {
            series,
            number,
            index: current.index,
            sample,
        })
    }

    fn current_sample(&self) -> Option<(Current, f64)> {
        let item = self.item()?;
        Some((self.current.clone()?, item.sample.x))
    }

    /// The current item of the new data: of its series, at its x, the same position first.
    fn keep_current(&mut self, before: Option<(Current, f64)>) {
        self.current = before.and_then(|(current, x)| {
            let number = self.position(&current.series)?;
            if self.hidden.contains(&current.series) {
                return None;
            }
            let samples = &self.spec.all_series()[number].samples;
            let same = |&i: &usize| samples.get(i).is_some_and(|&s| s.x == x && self.present(s));
            let index = std::iter::once(current.index)
                .chain(0..samples.len())
                .find(same)?;
            Some(Current {
                series: current.series,
                index,
            })
        });
    }

    /// The x of a sample as the plot draws it, and its value.
    pub(super) fn drawn(&self, series: &Series, sample: Sample) -> (f64, f64) {
        (
            drawn_x(&self.spec, series, sample.x),
            sample.y.unwrap_or(0.0),
        )
    }

    /// The first present sample of the series at `number` among these places of its order.
    fn first_present(
        &self,
        number: usize,
        mut places: impl Iterator<Item = usize>,
        keep: impl Fn(Sample) -> bool,
    ) -> Option<Current> {
        let series = &self.spec.all_series()[number];
        let along = self.orders.along(series, number);
        let at = places.find(|&at| {
            let sample = along.sample(at);
            self.present(sample) && keep(sample)
        })?;
        Some(Current {
            series: series.id.clone(),
            index: along.index(at),
        })
    }

    fn shown_numbers(&self) -> impl DoubleEndedIterator<Item = usize> + '_ {
        let all = self.spec.all_series().iter().enumerate();
        all.filter(|(_, s)| !self.hidden.contains(&s.id))
            .map(|(n, _)| n)
    }

    /// The first present sample inside the viewport, or else the first present one.
    fn start(&self) -> Option<Current> {
        let view = self.plot.viewport();
        let search = |inside: bool| {
            self.shown_numbers().find_map(|n| {
                let series = &self.spec.all_series()[n];
                self.first_present(n, 0..series.samples.len(), |s| {
                    let (x, y) = self.drawn(series, s);
                    !inside
                        || ((view.x.start()..=view.x.end()).contains(&x)
                            && (view.y.start()..=view.y.end()).contains(&y))
                })
            })
        };
        search(true).or_else(|| search(false))
    }

    /// The nearest present sample in x of the first of these series that has one.
    fn nearest(&self, numbers: impl Iterator<Item = usize>, x: f64) -> Option<Current> {
        let mut numbers = numbers;
        numbers.find_map(|n| {
            let series = &self.spec.all_series()[n];
            let along = self.orders.along(series, n);
            let from = along.from(x);
            let after = self.first_present(n, from..along.len(), |_| true);
            let before = self.first_present(n, (0..from).rev(), |_| true);
            let distance = |c: &Current| (series.samples[c.index].x - x).abs();
            match (before, after) {
                (Some(a), Some(b)) => Some(if distance(&b) < distance(&a) { b } else { a }),
                (a, b) => a.or(b),
            }
        })
    }

    fn stepped(&self, step: Step) -> Option<Current> {
        let Some(item) = self.item() else {
            return self.start();
        };
        let n = item.number;
        let along = self.orders.along(item.series, n);
        let place = along.place(item.index)?;
        let any = |_: Sample| true;
        let found = match step {
            Step::Next => self.first_present(n, place + 1..along.len(), any),
            Step::Previous => self.first_present(n, (0..place).rev(), any),
            Step::First => self.first_present(n, 0..along.len(), any),
            Step::Last => self.first_present(n, (0..along.len()).rev(), any),
            Step::SeriesBefore => {
                self.nearest(self.shown_numbers().rev().filter(|&m| m < n), item.sample.x)
            }
            Step::SeriesAfter => {
                self.nearest(self.shown_numbers().filter(|&m| m > n), item.sample.x)
            }
        };
        found.or_else(|| self.current.clone())
    }

    /// Makes another item current and shows it. Whether there is a current item.
    pub(super) fn step(&mut self, step: Step) -> bool {
        self.anchor = None;
        self.walk(step)
    }

    fn walk(&mut self, step: Step) -> bool {
        let Some(next) = self.stepped(step) else {
            return false;
        };
        self.current = Some(next);
        self.show_current();
        true
    }

    /// Moves the viewport as little as it takes to show the current item.
    fn show_current(&mut self) {
        let Some(item) = self.item() else { return };
        let (x, y) = self.drawn(item.series, item.sample);
        let view = self.plot.viewport();
        let along = |window: Window, axis, value: f64| {
            if (window.start()..=window.end()).contains(&value) {
                return window;
            }
            let scale = Scale::new(axis, window);
            let at = scale.position(value, 1.0);
            // The share by which the value lies outside, as a share of the window.
            let by = if at < 0.0 { at } else { at - 1.0 };
            let edge = |v: f64| scale.value_at(scale.position(v, 1.0) + by, 1.0);
            let moved = Window::new(edge(window.start()), edge(window.end()));
            moved.unwrap_or(window)
        };
        let next = Viewport {
            x: along(view.x, self.spec.x().plot_axis(), x),
            y: along(view.y, self.spec.y().plot_axis(), y),
        };
        if next != view && self.plot.set_viewport(next) {
            self.plot.set_follow_latest(false);
        }
    }

    /// Extends the selection from the current item to the next one. Whether the selection
    /// changed.
    pub(super) fn extend(&mut self, step: Step) -> bool {
        if self.current.is_none() && !self.walk(step) {
            return false;
        }
        let categories = self.spec.categories().is_some();
        let covered = |state: &ChartState| {
            let x = state.item()?.sample.x;
            // A category is selected as a whole.
            Some(if categories { (x, x + 1.0) } else { (x, x) })
        };
        let anchor = self.anchor.or_else(|| covered(self));
        self.walk(step);
        self.anchor = anchor;
        let (Some(a), Some(b)) = (anchor, covered(self)) else {
            return false;
        };
        let range = Window::new(a.0.min(b.0), a.1.max(b.1)).ok();
        self.select(range)
    }

    fn select(&mut self, range: Option<Window>) -> bool {
        let changed = range != self.plot.selection();
        self.plot.set_selection(range);
        changed
    }

    /// Clears the selection; `false` without one.
    pub(super) fn clear_selection(&mut self) -> bool {
        self.anchor = None;
        self.select(None)
    }

    /// Leaves no item current; `false` without one.
    pub(super) fn clear_current(&mut self) -> bool {
        self.anchor = None;
        self.current.take().is_some()
    }

    fn change_x(&mut self, f: impl Fn(f64, f64) -> (f64, f64)) -> bool {
        let log = self.spec.x().kind == AxisKind::Log;
        change_x(&mut self.plot, log, f)
    }

    /// Zooms x by `factor` about the current item, or else the middle.
    pub(super) fn zoom(&mut self, factor: f64, at_current: bool) -> bool {
        let about = self.item().filter(|_| at_current).map(|item| {
            let x = self.drawn(item.series, item.sample).0;
            if self.spec.x().kind == AxisKind::Log {
                x.log10()
            } else {
                x
            }
        });
        self.change_x(|start, end| {
            let about = about.unwrap_or(start / 2.0 + end / 2.0);
            (
                about + (start - about) / factor,
                about + (end - about) / factor,
            )
        })
    }

    /// Moves x by the width of the window, `by` times.
    pub(super) fn pan(&mut self, by: f64) -> bool {
        self.change_x(|start, end| {
            let shift = (end - start) * by;
            (start + shift, end + shift)
        })
    }

    /// Shows all data; whether the viewport changed.
    pub(super) fn show_all(&mut self) -> bool {
        let before = self.plot.viewport();
        self.reset_viewport();
        self.follow_all();
        self.plot.viewport() != before
    }

    /// Whether the chart draws several bar series, which then need a sign of their own.
    pub(super) fn several_bars(&self) -> bool {
        let bars = self
            .spec
            .all_series()
            .iter()
            .filter(|s| s.mark == Mark::Bars);
        bars.count() > 1
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::model::chart::{AxisSpec, Mark};

    fn spec() -> ChartSpec {
        let samples: Vec<Sample> = (0..50)
            .map(|i| Sample {
                x: f64::from(i),
                y: Some(1.0),
            })
            .collect();
        ChartSpec::new(
            "c",
            AxisSpec::new("", AxisKind::Linear),
            AxisSpec::new("", AxisKind::Linear),
        )
        .series(Series::new(Id::new("a"), "A", Mark::Line, samples.clone()))
        .series(Series::new(Id::new("b"), "B", Mark::Points, samples))
    }

    #[test]
    fn cht060_summary_and_table_are_computed_for_new_data_and_shown_series_only() {
        let mut state = ChartState::new("c", spec()).unwrap();
        state.plot_mut().apply(PlotInput::Resize {
            width: 300.0,
            height: 200.0,
            scale: 1.0,
        });
        assert_eq!(state.computed, 1);
        state.plot_mut().apply(PlotInput::Hover {
            at: Some([10.0, 10.0]),
        });
        state.step(Step::Next);
        state.zoom(2.0, true);
        state.pan(1.0);
        state.show_all();
        assert_eq!(state.computed, 1);
        assert!(state.set_shown(&Id::new("a"), false));
        assert_eq!(state.computed, 2);
        state.set_spec(spec()).unwrap();
        assert_eq!(state.computed, 3);
    }
}
