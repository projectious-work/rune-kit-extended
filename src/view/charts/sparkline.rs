//! `Sparkline`: one series in a small place (`CHT-050`, `CHT-051`).

use std::sync::Arc;

use rune::{El, el};
use rune_kit::Kit;

use super::text::Formats;
use crate::model::base::Id;
use crate::model::chart::{
    AxisKind, AxisSpec, ChartSpec, ChartSummary, Mark, Orders, Series, sparkline_primitives,
};
use crate::model::plot::{PaintRole, Sample};
use crate::view::messages::Messages;
use crate::view::render::sparkline_canvas;

/// One series without axes, labels and input, which takes the size of its parent.
#[must_use = "build gives the element"]
pub struct Sparkline {
    name: String,
    samples: Arc<[Sample]>,
    mark: Mark,
    mark_last: bool,
    role: PaintRole,
}

impl Sparkline {
    /// A line through `samples`, named `name` to assistive technology. Samples out of order or
    /// not finite give an empty image.
    pub fn new(name: impl Into<String>, samples: impl Into<Arc<[Sample]>>) -> Sparkline {
        Sparkline {
            name: name.into(),
            samples: samples.into(),
            mark: Mark::Line,
            mark_last: false,
            role: PaintRole::Series(0),
        }
    }

    /// Draws a line, an area, bars, steps or points.
    pub fn mark(mut self, mark: Mark) -> Sparkline {
        self.mark = mark;
        self
    }

    /// Whether a marker shows the last value.
    pub fn mark_last(mut self, on: bool) -> Sparkline {
        self.mark_last = on;
        self
    }

    /// The color, such as that of a gain or a loss; the first series color unless said.
    pub fn role(mut self, role: PaintRole) -> Sparkline {
        self.role = role;
        self
    }

    /// The facts of the samples in words.
    fn description(&self, kit: &Kit) -> String {
        let messages = kit.ext::<Messages>();
        let axis = || AxisSpec::new("", AxisKind::Linear);
        let series = Series::new(
            Id::new("sparkline"),
            "",
            Mark::Points,
            Arc::clone(&self.samples),
        );
        let spec = ChartSpec::new("", axis(), axis()).series(series);
        if spec.check().is_err() {
            return String::new();
        }
        let summary = ChartSummary::of(&spec, &Orders::of(&spec), &Default::default());
        let formats = Formats::default();
        let facts = summary.series.first();
        facts.map_or_else(String::new, |f| formats.facts(&messages, &spec, f))
    }

    /// The element.
    pub fn build(self, kit: &Kit) -> El {
        let description = self.description(kit);
        let (samples, mark, mark_last, role) = (self.samples, self.mark, self.mark_last, self.role);
        let drawn = sparkline_canvas(kit, move |size| {
            sparkline_primitives(&samples, mark, mark_last, role, size)
        });
        el().w_full()
            .h_full()
            .role("img")
            .label(self.name)
            .description(description)
            .child(drawn)
    }
}
