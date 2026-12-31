//! The small picture of all data below a chart, on which the user chooses what is shown
//! (`range-overview`).

use super::{ChartState, plot_of};
use crate::model::base::Id;
use crate::model::chart::{home, layers};
use crate::model::plot::{Axis, PlotInput, PlotState, Samples, Scale, Viewport, Window};

/// How far from an edge of the window a press still takes it, in points: half of what a finger
/// needs.
const REACH: f32 = 22.0;
/// The part of a narrow window at each end that takes the edge; the middle moves the window.
const EDGE_SHARE: f32 = 0.25;

/// What the user holds of the window, with how far from its place.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Grip {
    Start(f32),
    End(f32),
    Whole(f32),
}

/// Which edge of the window a key moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::view::charts) enum Part {
    Start,
    Whole,
    End,
}

/// The picture of all data, and what the user does to the window on it.
#[derive(Clone, Debug)]
pub(in crate::view::charts) struct Overview {
    pub(in crate::view::charts) plot: PlotState,
    axis: Axis,
    grip: Option<Grip>,
    /// The viewport of the chart when the user took the window.
    before: Viewport,
}

impl Overview {
    fn scale(&self) -> Scale {
        Scale::new(self.axis, self.plot.viewport().x)
    }

    fn width(&self) -> f32 {
        self.plot.scene().size().0
    }
}

impl ChartState {
    /// Shows all data small below the chart, with a window on the part that the chart shows
    /// (`RNG-001`). `false`, and nothing changes, for a chart from left to right, which is always
    /// shown whole.
    pub fn set_overview(&mut self, on: bool) -> bool {
        if on && self.spec.is_horizontal() {
            return false;
        }
        if on != self.overview.is_some() {
            self.overview = None;
            if on {
                self.make_overview();
            }
        }
        true
    }

    /// Whether the chart has an overview.
    pub fn has_overview(&self) -> bool {
        self.overview.is_some()
    }

    fn make_overview(&mut self) {
        let made = home(&self.spec, &self.hidden).and_then(|view| {
            let plot = plot_of(&self.spec, view, layers(&self.spec, &self.hidden).ok()?).ok()?;
            Some(Overview {
                plot,
                axis: self.spec.x().plot_axis(),
                grip: None,
                before: self.plot.viewport(),
            })
        });
        self.overview = made.map(Box::new);
    }

    /// Draws the overview of the data of now, in the size that it has.
    pub(super) fn renew_overview(&mut self) {
        let Some(old) = &self.overview else { return };
        let (width, height) = old.plot.scene().size();
        self.make_overview();
        self.size_overview(width, height);
    }

    pub(in crate::view::charts) fn size_overview(&mut self, width: f32, height: f32) {
        let scale = self.scale;
        if let Some(overview) = &mut self.overview {
            overview.plot.apply(PlotInput::Resize {
                width,
                height,
                scale,
            });
        }
    }

    /// The overview lets go of the samples, so that appending copies none.
    pub(super) fn overview_let_go(&mut self, ids: &[Id]) {
        if let Some(overview) = &mut self.overview {
            overview.plot.let_go(ids);
        }
    }

    pub(super) fn overview_refill(&mut self, fills: &[(Id, Samples, Option<f64>)]) {
        if let Some(overview) = &mut self.overview {
            overview.plot.refill(fills.to_vec(), None);
            if let Some(view) = overview.plot.extent() {
                overview.plot.fit_viewport(view);
            }
        }
    }

    /// Where the window of the chart starts and ends on the overview, in points.
    pub(in crate::view::charts) fn overview_window(&self) -> Option<[f32; 2]> {
        let overview = self.overview.as_deref()?;
        let (scale, width) = (overview.scale(), overview.width());
        let view = self.plot.viewport().x;
        let at = |v: f64| scale.position(v, width).clamp(0.0, width);
        (width > 0.0).then(|| [at(view.start()), at(view.end())])
    }

    /// All that the overview shows, as x.
    pub(in crate::view::charts) fn overview_extent(&self) -> Option<Window> {
        Some(self.overview.as_deref()?.plot.viewport().x)
    }

    fn show_x(&mut self, start: f64, end: f64) -> bool {
        let Ok(x) = Window::new(start, end) else {
            return false;
        };
        let before = self.plot.viewport();
        if x != before.x && self.plot.set_x_window(x) {
            self.plot.set_follow_latest(false);
        }
        self.plot.viewport() != before
    }

    /// Takes the window at `x`: an edge near it, or else the window. A press beside the window
    /// brings its middle there first. Whether the chart shows other data now.
    pub(in crate::view::charts) fn overview_press(&mut self, x: f32) -> bool {
        let before = self.plot.viewport();
        let Some([start, end]) = self.overview_window() else {
            return false;
        };
        let within = REACH.min((end - start) * EDGE_SHARE);
        let (from_start, from_end) = (x - start, x - end);
        let on = |by: f32, inwards: f32| by * inwards <= within && by * inwards >= -REACH;
        let (at_start, at_end) = (on(from_start, 1.0), on(from_end, -1.0));
        let grip = match (at_start, at_end) {
            (true, true) if from_start.abs() <= from_end.abs() => Grip::Start(from_start),
            (true, false) => Grip::Start(from_start),
            (_, true) => Grip::End(from_end),
            _ if x > start && x < end => Grip::Whole(from_start),
            _ => Grip::Whole((end - start) / 2.0),
        };
        let beside = matches!(grip, Grip::Whole(_)) && !(start..=end).contains(&x);
        if let Some(overview) = &mut self.overview {
            overview.grip = Some(grip);
            overview.before = before;
        }
        beside && self.overview_drag(x)
    }

    /// Moves what is held to `x`. Whether the chart shows other data now.
    pub(in crate::view::charts) fn overview_drag(&mut self, x: f32) -> bool {
        let Some(overview) = self.overview.as_deref() else {
            return false;
        };
        let (Some(grip), Some([start, end])) = (overview.grip, self.overview_window()) else {
            return false;
        };
        let (scale, width) = (overview.scale(), overview.width());
        let view = self.plot.viewport().x;
        let value = |at: f32| scale.value_at(at.clamp(0.0, width), width);
        match grip {
            Grip::Start(by) => self.show_x(value(x - by), view.end()),
            Grip::End(by) => self.show_x(view.start(), value(x - by)),
            Grip::Whole(by) => {
                let wide = end - start;
                let left = (x - by).clamp(0.0, (width - wide).max(0.0));
                self.show_x(value(left), value(left + wide))
            }
        }
    }

    /// Lets go of the window. Whether the chart shows other data than when it was taken.
    pub(in crate::view::charts) fn overview_release(&mut self) -> bool {
        let now = self.plot.viewport();
        let Some(overview) = &mut self.overview else {
            return false;
        };
        overview.grip.take().is_some() && overview.before != now
    }

    /// Moves a part of the window by a share of all data. The window stays within them.
    pub(in crate::view::charts) fn overview_step(&mut self, part: Part, by: f64) -> bool {
        // In shares of the overview, which are the same on a logarithmic axis.
        let Some(overview) = self.overview.as_deref() else {
            return false;
        };
        let scale = overview.scale();
        let view = self.plot.viewport().x;
        let at = |v: f64| f64::from(scale.position(v, 1.0)).clamp(0.0, 1.0);
        let (start, end) = (at(view.start()), at(view.end()));
        let value = |share: f64| scale.value_at(share as f32, 1.0);
        let (first, last) = match part {
            Part::Start => ((start + by).clamp(0.0, end), end),
            Part::End => (start, (end + by).clamp(start, 1.0)),
            Part::Whole => {
                let by = by.clamp(-start, 1.0 - end);
                (start + by, end + by)
            }
        };
        // An edge that does not move keeps its value, not its rounded place.
        let from = if part == Part::End {
            view.start()
        } else {
            value(first)
        };
        let to = if part == Part::Start {
            view.end()
        } else {
            value(last)
        };
        self.show_x(from, to)
    }
}
