//! `FlowState`: what the host keeps of one cumulative flow.

use crate::view::patterns::columns::Widths;
use crate::model::base::ModelError;
use crate::model::chart::{BESIDE, FlowDay, wider};
use crate::model::plot::{Axis, PlotInput, PlotState, Scale, Viewport, Window};
use crate::model::time::Date;

/// The room above the highest band, as a share of it.
const HEADROOM: f64 = 1.05;

/// What the user did with a cumulative flow.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum FlowEvent {
    /// The user chose a day, by Enter or a click.
    Activated(Date),
    /// The table took the place of the plot, or gave it back.
    TableToggled(bool),
}

/// Where the keyboard goes.
#[derive(Clone, Copy)]
pub(super) enum Step {
    By(isize),
    First,
    Last,
}

/// The state of one cumulative flow. The host keeps it and passes it to [`FlowChart`].
///
/// [`FlowChart`]: super::FlowChart
#[derive(Clone, Debug)]
pub struct FlowState {
    pub(super) key: String,
    days: Vec<FlowDay>,
    /// The highest sum of the bands, kept so that a frame does not walk all days.
    top: f64,
    plot: PlotState,
    table_shown: bool,
    /// How wide the columns of the table are.
    pub(super) widths: Widths,
    pub(super) current: Option<usize>,
    pub(super) pointer: Option<[f32; 2]>,
    /// The size of the chart and of the box of its plot, as last laid out.
    pub(super) size: [f32; 2],
    pub(super) plot_box: [f32; 2],
}

fn top_of(days: &[FlowDay]) -> f64 {
    days.iter().map(FlowDay::total).fold(0.0, f64::max)
}

/// From the first day to the last, and from zero to above the highest band. A window of no
/// width does not exist, so nothing to show is a window of one.
fn view_of(days: &[FlowDay], top: f64) -> Option<Viewport> {
    let days = (0.0, days.len().max(1) as f64);
    let (first, last) = wider(Axis::Linear, days, BESIDE);
    let x = Window::new(first, last).ok()?;
    let top = if top > 0.0 { top * HEADROOM } else { 1.0 };
    let y = Window::new(0.0, top).ok()?;
    Some(Viewport { x, y })
}

impl FlowState {
    /// The state of a flow under the element key `key`, with the days of
    /// [`Delivery::flow`](crate::model::chart::Delivery::flow).
    ///
    /// # Errors
    ///
    /// [`ModelError::InvalidDomain`] for bands whose sum no axis can show.
    pub fn new(key: impl Into<String>, days: Vec<FlowDay>) -> Result<FlowState, ModelError> {
        let top = top_of(&days);
        let view = view_of(&days, top).ok_or(ModelError::InvalidDomain)?;
        Ok(FlowState {
            key: key.into(),
            plot: PlotState::new(Axis::Linear, Axis::Linear, view),
            top,
            days,
            table_shown: false,
            widths: Widths::default(),
            current: None,
            pointer: None,
            size: [0.0, 0.0],
            plot_box: [0.0, 0.0],
        })
    }

    /// Replaces the days. The current day stays where the new ones have it.
    ///
    /// # Errors
    ///
    /// As [`FlowState::new`]; then nothing changes.
    pub fn set_days(&mut self, days: Vec<FlowDay>) -> Result<(), ModelError> {
        let current = self.current();
        let top = top_of(&days);
        let view = view_of(&days, top).ok_or(ModelError::InvalidDomain)?;
        self.top = top;
        self.plot.fit_viewport(view);
        self.current = current.and_then(|date| days.iter().position(|d| d.date == date));
        self.days = days;
        self.pointer = None;
        Ok(())
    }

    /// The days.
    pub fn days(&self) -> &[FlowDay] {
        &self.days
    }

    /// The day that the keyboard is at.
    pub fn current(&self) -> Option<Date> {
        self.current
            .and_then(|at| self.days.get(at))
            .map(|d| d.date)
    }

    /// Whether the table takes the place of the plot.
    pub fn shows_table(&self) -> bool {
        self.table_shown
    }

    /// Shows the table or the plot.
    pub fn set_table(&mut self, on: bool) {
        self.table_shown = on;
        self.pointer = None;
    }

    pub(super) fn plot(&self) -> &PlotState {
        &self.plot
    }

    pub(super) fn has_work(&self) -> bool {
        self.top > 0.0
    }

    pub(super) fn resize(&mut self, width: f32, height: f32, scale: f32) {
        self.plot.apply(PlotInput::Resize {
            width,
            height,
            scale,
        });
    }

    /// The day under a place of the plot.
    pub(super) fn day_under(&self, at: [f32; 2]) -> Option<usize> {
        let (width, height) = self.plot.scene().size();
        if !(0.0..=width).contains(&at[0]) || !(0.0..=height).contains(&at[1]) {
            return None;
        }
        let x = Scale::new(Axis::Linear, self.plot.viewport().x).value_at(at[0], width);
        let last = self.days.len().checked_sub(1)?;
        Some((x.max(0.0) as usize).min(last))
    }

    /// Moves the current day. Without one, a step back begins at the last day and a step on at
    /// the first. Whether there is a current day.
    pub(super) fn step(&mut self, step: Step) -> bool {
        let Some(last) = self.days.len().checked_sub(1) else {
            return false;
        };
        self.pointer = None;
        self.current = Some(match (step, self.current) {
            (Step::First, _) => 0,
            (Step::Last, _) => last,
            (Step::By(by), Some(at)) => at.saturating_add_signed(by).min(last),
            (Step::By(by), None) if by < 0 => last,
            (Step::By(_), None) => 0,
        });
        true
    }
}
