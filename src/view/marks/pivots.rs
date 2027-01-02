//! What a `PivotView` knows about its cells and headers.

use rune::Tx;
use rune_kit::Kit;

use super::map::{MarkMap, MarkPart, MarkShown};
use crate::model::grid::RowSource;
use crate::model::marks::{MarkAnchor, MarkSpot};
use crate::view::grid::{PivotPlace, PivotPlaces, PivotView};

/// The names of the kinds of headers.
const ROW: &str = "row";
const COLUMN: &str = "column";
const MEASURE: &str = "measure";

/// The cells and headers of a `PivotView` for a `MarkLayer`: a mark remembers the members of the row and
/// of the column and the measure. So it stays at its value when members are folded, sorted or added. Where
/// another arrangement of the fields has no such value, the mark is lost.
#[must_use = "MarkLayer::map takes it"]
pub struct PivotMarks<S, R> {
    places: PivotPlaces<S, R>,
}

impl<S: 'static, R: RowSource + 'static> PivotMarks<S, R> {
    /// For this pivot.
    pub fn new(pivot: &PivotView<S, R>, kit: &Kit) -> PivotMarks<S, R> {
        PivotMarks {
            places: PivotPlaces::new(pivot, kit),
        }
    }
}

fn anchor_of(place: PivotPlace) -> MarkAnchor {
    match place {
        PivotPlace::Cell { row, column } => MarkAnchor::Cell { row, column },
        PivotPlace::Row(id) => MarkAnchor::item(ROW, id),
        PivotPlace::Column(id) => MarkAnchor::item(COLUMN, id),
        PivotPlace::Measure(id) => MarkAnchor::item(MEASURE, id),
    }
}

fn place_of(anchor: &MarkAnchor) -> Option<PivotPlace> {
    match anchor {
        MarkAnchor::Cell { row, column } => Some(PivotPlace::Cell {
            row: row.clone(),
            column: column.clone(),
        }),
        MarkAnchor::Item { kind, id } => match kind.as_str() {
            ROW => Some(PivotPlace::Row(id.clone())),
            COLUMN => Some(PivotPlace::Column(id.clone())),
            MEASURE => Some(PivotPlace::Measure(id.clone())),
            _ => None,
        },
        _ => None,
    }
}

impl<S: 'static, R: RowSource + 'static> MarkMap<S> for PivotMarks<S, R> {
    fn parts(&self, s: &S, shown: &MarkShown<'_>) -> Vec<MarkPart> {
        let grid = self.places.key(s);
        let parts = shown.keys_in(&grid).filter_map(|key| {
            let place = self.places.at(s, key)?;
            Some(MarkPart::new(anchor_of(place), key))
        });
        parts.collect()
    }

    fn part(&self, s: &S, anchor: &MarkAnchor) -> Option<MarkPart> {
        let key = self.places.key_of(s, &place_of(anchor)?)?;
        Some(MarkPart::new(anchor.clone(), key))
    }

    fn has(&self, s: &S, anchor: &MarkAnchor) -> Option<bool> {
        Some(self.places.has(s, &place_of(anchor)?))
    }

    fn reveal(&self, s: &mut S, spot: &MarkSpot, tx: &mut Tx) -> bool {
        place_of(&spot.anchor).is_some_and(|place| self.places.show(s, &place, tx))
    }
}
