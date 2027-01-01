//! What a `ChartView` knows about its values.

use rune::Tx;
use rune_kit::Kit;

use super::map::{MarkMap, MarkPart, MarkShown};
use crate::model::marks::{MarkAnchor, MarkSpot};
use crate::view::charts::{ChartPlace, ChartPlaces, ChartView};

/// The values of a `ChartView` for a `MarkLayer`: a mark remembers the series and the x of a value, and
/// other places by their distance from the nearest value in units of the axes. So it stays at the data
/// when the user zooms and when new data arrive.
#[must_use = "MarkLayer::map takes it"]
pub struct ChartMarks<S> {
    places: ChartPlaces<S>,
}

impl<S: 'static> ChartMarks<S> {
    /// For this chart, which already has everything but its `build`.
    pub fn new(chart: &ChartView<S>, s: &S, kit: &Kit) -> ChartMarks<S> {
        ChartMarks {
            places: chart.places(s, kit),
        }
    }

    fn told(&self, s: &S, place: ChartPlace) -> MarkPart {
        let anchor = MarkAnchor::Value {
            series: place.series,
            at: place.x,
        };
        MarkPart::new(anchor, self.places.key(s))
            .area(place.area)
            .unit(place.unit)
            .text(place.says)
    }
}

impl<S: 'static> MarkMap<S> for ChartMarks<S> {
    fn parts(&self, s: &S, _shown: &MarkShown<'_>) -> Vec<MarkPart> {
        let places = self.places.shown(s).into_iter();
        places.map(|place| self.told(s, place)).collect()
    }

    fn part(&self, s: &S, anchor: &MarkAnchor) -> Option<MarkPart> {
        let MarkAnchor::Value { series, at } = anchor else {
            return None;
        };
        Some(self.told(s, self.places.of(s, series, *at)?))
    }

    fn has(&self, s: &S, anchor: &MarkAnchor) -> Option<bool> {
        match anchor {
            MarkAnchor::Value { series, at } => Some(self.places.has(s, series, *at)),
            _ => None,
        }
    }

    fn reveal(&self, s: &mut S, spot: &MarkSpot, _tx: &mut Tx) -> bool {
        match &spot.anchor {
            MarkAnchor::Value { series, at } => {
                let [x, _, w, _] = match spot.areas.first() {
                    Some(_) => spot.bounds(),
                    None => [0.0; 4],
                };
                self.places.show(s, series, *at, x + w / 2.0)
            }
            _ => false,
        }
    }
}
