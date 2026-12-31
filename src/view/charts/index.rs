//! A chart of courses from a common start that the user chooses (`NOT-020` to `NOT-023`).

use std::rc::Rc;

use rune::{El, LiveRegion, Tx};
use rune_kit::Kit;

use super::link::Press;
use super::text::percent_text;
use super::{ChartEvent, ChartState, ChartView};
use crate::model::base::ModelError;
use crate::model::chart::{ChartSpec, indexed};
use crate::model::plot::Window;
use crate::view::messages::ChartMessages;
use crate::view::render::Numbers;

/// The state of an index chart: the host's own values, and the start that all of them are
/// compared with.
#[derive(Clone, Debug)]
pub struct IndexState {
    chart: ChartState,
    source: ChartSpec,
    start: f64,
    label: String,
}

impl IndexState {
    /// The change of each line of `spec` in percent since the place `start` on the x axis, under
    /// the element key `key`. `label` stands at the line that marks the start.
    ///
    /// # Errors
    ///
    /// [`ModelError::InvalidDomain`] for anything but lines on a linear axis and where a line is
    /// zero or negative at the start; also the errors of [`ChartState::new`].
    pub fn new(
        key: impl Into<String>,
        spec: ChartSpec,
        start: f64,
        label: impl Into<String>,
    ) -> Result<IndexState, ModelError> {
        let label = label.into();
        let chart = ChartState::new(key, indexed(&spec, start, &label)?)?;
        Ok(IndexState {
            chart,
            source: spec,
            start,
            label,
        })
    }

    /// The chart that is shown, whose values are the changes in percent.
    pub fn chart(&self) -> &ChartState {
        &self.chart
    }

    /// The chart that is shown, for its viewport, its hidden series and its notes.
    pub fn chart_mut(&mut self) -> &mut ChartState {
        &mut self.chart
    }

    /// Where all lines start from zero.
    pub fn start(&self) -> f64 {
        self.start
    }

    /// Compares with the values at another place. The heights are others now, so all of them are
    /// shown; a window that the user chose on the x axis stays.
    ///
    /// # Errors
    ///
    /// As [`IndexState::new`]; then nothing changes.
    pub fn set_start(&mut self, start: f64) -> Result<(), ModelError> {
        let spec = indexed(&self.source, start, &self.label)?;
        self.show(spec, start)
    }

    /// Replaces the values, with the start where it is. A window that the user chose on the x axis
    /// stays as long as it shows a part of the new values.
    ///
    /// # Errors
    ///
    /// As [`IndexState::new`]; then nothing changes.
    pub fn set_spec(&mut self, spec: ChartSpec) -> Result<(), ModelError> {
        let shown = indexed(&spec, self.start, &self.label)?;
        self.show(shown, self.start)?;
        self.source = spec;
        Ok(())
    }

    fn show(&mut self, spec: ChartSpec, start: f64) -> Result<(), ModelError> {
        let chosen = (!self.chart.shows_all()).then(|| self.chart.plot().viewport().x);
        self.chart.set_spec(spec)?;
        self.chart.reset_viewport();
        let all = self.chart.spec().all_series().iter();
        let mut places = all.flat_map(|s| s.samples.iter()).filter(|s| s.y.is_some());
        let has = |x: &Window| places.any(|s| (x.start()..=x.end()).contains(&s.x));
        if let Some(x) = chosen.filter(has) {
            self.chart.plot_mut().set_x_window(x);
        }
        self.start = start;
        Ok(())
    }
}

/// What the user did with an index chart.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum IndexEvent {
    /// All lines start from this place on the x axis now.
    StartChanged(f64),
    /// Anything else, as every chart reports it.
    Chart(ChartEvent),
}

type Handler<S> = Rc<dyn Fn(&mut S, IndexEvent, &mut Tx)>;

/// A chart of the host's [`IndexState`]. A click on a value, or Enter on the current one, makes
/// its place the start of all lines.
#[must_use = "build gives the element"]
pub struct IndexChart<S> {
    get: fn(&S) -> &IndexState,
    get_mut: fn(&mut S) -> &mut IndexState,
    emit: Option<Handler<S>>,
    format_x: Option<Rc<dyn Fn(f64) -> String>>,
    toolbar: bool,
}

impl<S: 'static> IndexChart<S> {
    /// A chart whose state `get` and `get_mut` find.
    pub fn new(
        get: fn(&S) -> &IndexState,
        get_mut: fn(&mut S) -> &mut IndexState,
    ) -> IndexChart<S> {
        IndexChart {
            get,
            get_mut,
            emit: None,
            format_x: None,
            toolbar: true,
        }
    }

    /// Reports each completed action.
    pub fn on_event(mut self, f: impl Fn(&mut S, IndexEvent, &mut Tx) + 'static) -> Self {
        self.emit = Some(Rc::new(f));
        self
    }

    /// Writes x values in the host's way, also on the axis.
    pub fn format_x(mut self, f: impl Fn(f64) -> String + 'static) -> Self {
        self.format_x = Some(Rc::new(f));
        self
    }

    /// Whether the chart has its buttons; on unless turned off.
    pub fn toolbar(mut self, on: bool) -> Self {
        self.toolbar = on;
        self
    }

    /// The element.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        let (get, get_mut, emit) = (self.get, self.get_mut, self.emit);
        let words = kit.ext::<ChartMessages>().into_owned();
        let numbers = Numbers::of(kit);
        let refused = words.index_refused.clone();
        let mut chart = ChartView::found(
            Rc::new(move |s| &get(s).chart),
            Rc::new(move |s| &mut get_mut(s).chart),
        )
        .toolbar(self.toolbar)
        .press(Press::Activate)
        .percent_axis()
        .format_value(move |_, value| {
            let sign = if value > 0.0 { "+" } else { "" };
            format!("{sign}{}", percent_text(&numbers, &words, value))
        })
        .on_event(move |s: &mut S, event, tx| {
            let event = match event {
                ChartEvent::Activated { sample, .. } => {
                    let state = get_mut(s);
                    if state.start == sample.x {
                        return;
                    }
                    if state.set_start(sample.x).is_err() {
                        tx.announce(refused.clone(), LiveRegion::Polite);
                        return;
                    }
                    IndexEvent::StartChanged(sample.x)
                }
                other => IndexEvent::Chart(other),
            };
            if let Some(emit) = &emit {
                emit(s, event, tx);
            }
        });
        if let Some(format) = self.format_x {
            chart = chart.format_x(move |x| format(x));
        }
        chart.build(s, kit)
    }
}
