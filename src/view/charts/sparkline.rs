//! `Sparkline`: one series in a small place (`CHT-050`, `CHT-051`).

use std::cell::{OnceCell, RefCell};
use std::rc::Rc;
use std::sync::{Arc, Weak};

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
use crate::view::render::sparkline_canvas;

#[cfg(test)]
thread_local! {
    /// How often all samples of a sparkline were read.
    static READS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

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
    /// not finite give an empty image. Give the same `Arc` on every build and the samples are
    /// read only once.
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
    fn description(&self, kit: &Kit, read: &Read) -> String {
        let messages = kit.ext::<Messages>();
        let formats = Formats::default();
        let facts = read.facts.get_or_init(|| facts_of(&self.samples));
        facts.as_ref().map_or_else(String::new, |f| {
            formats.facts(&messages, &spec_without_series(), f)
        })
    }

    /// The element.
    pub fn build(self, kit: &Kit) -> El {
        let read = read_of(&self.samples);
        let description = self.description(kit, &read);
        let (samples, mark, mark_last, role) = (self.samples, self.mark, self.mark_last, self.role);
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
#[derive(Default)]
struct Read {
    facts: OnceCell<Option<SeriesSummary>>,
    drawn: RefCell<Vec<(Look, Vec<Primitive>)>>,
}

impl Read {
    fn drawn(&self, look: Look, draw: impl FnOnce() -> Vec<Primitive>) -> Vec<Primitive> {
        let mut drawn = self.drawn.borrow_mut();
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

/// What was read from samples that the host still holds, by their place in memory.
type Kept = Vec<(Weak<[Sample]>, Rc<Read>)>;

thread_local! {
    /// A sparkline is made anew on every build and has no state of the host's, so what it read
    /// is kept here for as long as the samples live. Shared samples cannot change.
    static KEPT: RefCell<Kept> = const { RefCell::new(Vec::new()) };
}

fn read_of(samples: &Arc<[Sample]>) -> Rc<Read> {
    let this = Arc::downgrade(samples);
    KEPT.with_borrow_mut(|kept| {
        if let Some((_, read)) = kept.iter().find(|(data, _)| data.ptr_eq(&this)) {
            return Rc::clone(read);
        }
        kept.retain(|(data, _)| data.strong_count() > 0);
        let read = Rc::default();
        kept.push((this, Rc::clone(&read)));
        read
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cht051_the_samples_are_read_once_for_each_data() {
        let kit = Kit::neutral(false);
        let data = |n: u32| -> Arc<[Sample]> {
            (0..n)
                .map(|i| Sample {
                    x: f64::from(i),
                    y: Some(1.0),
                })
                .collect()
        };
        let (first, second) = (data(10_000), data(10_000));
        for _ in 0..5 {
            let _ = Sparkline::new("a", Arc::clone(&first)).build(&kit);
            let _ = Sparkline::new("b", Arc::clone(&second)).build(&kit);
        }
        assert_eq!(READS.get(), 2);
        let _ = Sparkline::new("a", data(3)).build(&kit);
        assert_eq!(READS.get(), 3);
    }
}
