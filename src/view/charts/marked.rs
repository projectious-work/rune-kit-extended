//! What a `ChartView` tells a `MarkLayer` about its values.

use rune::Tx;
use rune_kit::Kit;

use super::ChartView;
use super::places::{ChartPlace, ChartPlaces};
use crate::model::marks::{MarkAnchor, MarkSpot};
use crate::view::marks::{Charted, MarkMap, MarkPart, MarkShown};

impl<S: 'static> Charted<S> for ChartView<S> {
    fn values(&self, s: &S, kit: &Kit) -> Box<dyn MarkMap<S>> {
        Box::new(Samples {
            places: self.places(s, kit),
        })
    }
}

/// The values of a `ChartView` by their series and their x.
struct Samples<S> {
    places: ChartPlaces<S>,
}

impl<S: 'static> Samples<S> {
    fn told(&self, s: &S, place: ChartPlace) -> MarkPart {
        let anchor = MarkAnchor::Value {
            series: place.series,
            at: place.x,
            nth: place.nth,
        };
        MarkPart::new(anchor, self.places.key(s))
            .area(place.area)
            .unit(place.unit)
            .text(place.says)
    }
}

impl<S: 'static> MarkMap<S> for Samples<S> {
    fn parts(&self, s: &S, _shown: &MarkShown<'_>) -> Vec<MarkPart> {
        let places = self.places.shown(s).into_iter();
        places.map(|place| self.told(s, place)).collect()
    }

    fn part(&self, s: &S, anchor: &MarkAnchor) -> Option<MarkPart> {
        let MarkAnchor::Value { series, at, nth } = anchor else {
            return None;
        };
        Some(self.told(s, self.places.of(s, series, *at, *nth)?))
    }

    fn has(&self, s: &S, anchor: &MarkAnchor) -> Option<bool> {
        match anchor {
            MarkAnchor::Value { series, at, nth } => Some(self.places.has(s, series, *at, *nth)),
            _ => None,
        }
    }

    fn reveal(&self, s: &mut S, spot: &MarkSpot, _tx: &mut Tx) -> bool {
        match &spot.anchor {
            MarkAnchor::Value { series, at, nth } => {
                let [x, _, w, _] = match spot.areas.first() {
                    Some(_) => spot.bounds(),
                    None => [0.0; 4],
                };
                let beside = x + w / 2.0;
                self.places.show(s, series, (*at, *nth), beside)
            }
            _ => false,
        }
    }
}
