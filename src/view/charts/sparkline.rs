//! `Sparkline`: one series in a small place (`CHT-050`, `CHT-051`).

use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use rune::{El, el};
use rune_kit::Kit;

use super::text::Formats;
use crate::model::base::Id;
use crate::model::chart::{
    AxisKind, AxisSpec, ChartSpec, ChartSummary, Mark, Orders, Series, SeriesSummary,
    sparkline_primitives,
};
use crate::model::plot::{PaintRole, Primitive, Sample};
use crate::view::messages::Messages;
use crate::view::render::{Numbers, sparkline_canvas};

#[cfg(test)]
thread_local! {
    /// How often all samples of a sparkline were read.
    static READS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The samples of a [`Sparkline`] with what was read from them. A host that keeps it beside its
/// data has the samples read once; samples given directly are read on every build. A clone
/// shares both.
#[derive(Clone, Debug)]
pub struct SparklineData {
    samples: Arc<[Sample]>,
    read: Arc<Read>,
}

impl SparklineData {
    /// The samples, in the order of x.
    pub fn new(samples: impl Into<Arc<[Sample]>>) -> SparklineData {
        SparklineData {
            samples: samples.into(),
            read: Arc::default(),
        }
    }
}

impl From<Arc<[Sample]>> for SparklineData {
    fn from(samples: Arc<[Sample]>) -> SparklineData {
        SparklineData::new(samples)
    }
}

impl From<Vec<Sample>> for SparklineData {
    fn from(samples: Vec<Sample>) -> SparklineData {
        SparklineData::new(samples)
    }
}

/// One series without axes, labels and input, which takes the size of its parent.
#[must_use = "build gives the element"]
pub struct Sparkline {
    name: String,
    data: SparklineData,
    mark: Mark,
    mark_last: bool,
    role: PaintRole,
}

impl Sparkline {
    /// A line through `samples`, named `name` to assistive technology. Samples out of order or
    /// not finite give an empty image. A [`SparklineData`] that the host keeps is read only once.
    pub fn new(name: impl Into<String>, samples: impl Into<SparklineData>) -> Sparkline {
        Sparkline {
            name: name.into(),
            data: samples.into(),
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
        let formats = Formats {
            numbers: Numbers::of(kit),
            ..Formats::default()
        };
        let facts = self
            .data
            .read
            .facts
            .get_or_init(|| facts_of(&self.data.samples));
        facts.as_ref().map_or_else(String::new, |f| {
            formats.facts(&messages, &spec_without_series(), f)
        })
    }

    /// The element.
    pub fn build(self, kit: &Kit) -> El {
        let description = self.description(kit);
        let SparklineData { samples, read } = self.data;
        let (mark, mark_last, role) = (self.mark, self.mark_last, self.role);
        let drawn = sparkline_canvas(kit, move |size| {
            read.drawn((mark, mark_last, role, size), || {
                sparkline_primitives(&samples, mark, mark_last, role, size)
            })
        });
        el().w_full()
            .h_full()
            .role("img")
            .label(self.name)
            .description(description)
            .child(drawn)
    }
}

fn spec_without_series() -> ChartSpec {
    let axis = || AxisSpec::new("", AxisKind::Linear);
    ChartSpec::new("", axis(), axis())
}

/// The summary of the samples; `None` for invalid ones.
fn facts_of(samples: &Arc<[Sample]>) -> Option<SeriesSummary> {
    #[cfg(test)]
    READS.set(READS.get() + 1);
    let series = Series::new(Id::new("sparkline"), "", Mark::Points, Arc::clone(samples));
    let spec = spec_without_series().series(series);
    spec.check().ok()?;
    let summary = ChartSummary::of(&spec, &Orders::of(&spec), &Default::default());
    summary.series.into_iter().next()
}

/// How a sparkline was drawn: its mark, whether the last value is marked, its color and size.
type Look = (Mark, bool, PaintRole, [f32; 2]);

/// The most looks of the same samples that are kept.
const LOOKS: usize = 4;

/// What was read from one set of samples.
#[derive(Debug, Default)]
struct Read {
    facts: OnceLock<Option<SeriesSummary>>,
    drawn: Mutex<Vec<(Look, Vec<Primitive>)>>,
}

impl Read {
    fn drawn(&self, look: Look, draw: impl FnOnce() -> Vec<Primitive>) -> Vec<Primitive> {
        let mut drawn = self.drawn.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((_, kept)) = drawn.iter().find(|(l, _)| *l == look) {
            return kept.clone();
        }
        if drawn.len() >= LOOKS {
            drawn.remove(0);
        }
        let made = draw();
        drawn.push((look, made.clone()));
        made
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cht051_the_samples_are_read_once_for_each_data() {
        let kit = Kit::neutral(false);
        let data = |n: u32| {
            let sample = |i| Sample {
                x: f64::from(i),
                y: Some(1.0),
            };
            SparklineData::new((0..n).map(sample).collect::<Vec<_>>())
        };
        let (first, second) = (data(10_000), data(10_000));
        for _ in 0..5 {
            let _ = Sparkline::new("a", first.clone()).build(&kit);
            let _ = Sparkline::new("b", second.clone()).build(&kit);
        }
        assert_eq!(READS.get(), 2);
        let _ = Sparkline::new("a", data(3)).build(&kit);
        assert_eq!(READS.get(), 3);
    }
}
