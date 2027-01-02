//! What charts know about their values.

use rune::Tx;
use rune_kit::Kit;

use super::map::{MarkMap, MarkPart, MarkShown};
use crate::model::marks::{MarkAnchor, MarkSpot};

mod sealed {
    use rune_kit::Kit;

    use super::MarkMap;

    /// A chart that knows its values. Only this library can name it.
    pub trait Charted<S> {
        fn values(&self, s: &S, kit: &Kit) -> Box<dyn MarkMap<S>>;
    }
}
pub(in crate::view) use sealed::Charted;

/// A chart whose values marks can be on: `ChartView`, `FinancialChart`, `StatisticalChart` and
/// `SpecialChart`.
pub trait MarkChart<S>: sealed::Charted<S> {}

impl<S, V: sealed::Charted<S>> MarkChart<S> for V {}

/// The values of a chart for a `MarkLayer`: a mark remembers the value, such as a series and its x, a
/// period, a bar or a group, and other places by their distance from the nearest value in units of the
/// axes. So it stays at the data when the user zooms and when new data arrive.
#[must_use = "MarkLayer::map takes it"]
pub struct ChartMarks<S> {
    values: Box<dyn MarkMap<S>>,
}

impl<S: 'static> ChartMarks<S> {
    /// For this chart, which already has everything but its `build`.
    pub fn new(chart: &impl MarkChart<S>, s: &S, kit: &Kit) -> ChartMarks<S> {
        ChartMarks {
            values: chart.values(s, kit),
        }
    }
}

impl<S: 'static> MarkMap<S> for ChartMarks<S> {
    fn parts(&self, s: &S, shown: &MarkShown<'_>) -> Vec<MarkPart> {
        self.values.parts(s, shown)
    }

    fn part(&self, s: &S, anchor: &MarkAnchor) -> Option<MarkPart> {
        self.values.part(s, anchor)
    }

    fn has(&self, s: &S, anchor: &MarkAnchor) -> Option<bool> {
        self.values.has(s, anchor)
    }

    fn reveal(&self, s: &mut S, spot: &MarkSpot, tx: &mut Tx) -> bool {
        self.values.reveal(s, spot, tx)
    }
}
