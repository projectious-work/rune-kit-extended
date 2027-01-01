//! The page `geometry` (`geometry-figures@v1`): figures with angles and measures, the axes of a
//! school book and diagrams of sets.

#[path = "figures.rs"]
mod figures;

use rune_kit_extended::model::drawing::{Figure, Sets};

use super::Shelf;
use super::written::Texts;

/// The drawings of the page.
pub(super) fn shelf() -> Option<Box<dyn Shelf>> {
    let page = Texts::default()
        .with::<Figure>("Triangle", "geometry-triangle", figures::TRIANGLE)?
        .with::<Figure>("Medians", "geometry-medians", figures::MEDIANS)?
        .with::<Figure>("Euclid", "geometry-euclid", figures::EUCLID)?
        .with::<Figure>("Unit circle", "geometry-unit-circle", figures::UNIT_CIRCLE)?
        .with::<Figure>("Curves", "geometry-curves", figures::CURVES)?
        .with::<Figure>("Vectors", "geometry-vectors", figures::VECTORS)?
        .with::<Sets>("Two sets", "geometry-animals", figures::ANIMALS)?
        .with::<Sets>("Three sets", "geometry-ideas", figures::IDEAS)?
        .with::<Sets>("Four sets", "geometry-skills", figures::SKILLS)?
        .with::<Sets>("Areas", "geometry-readers", figures::READERS)?
        .with::<Sets>("Emphasis", "geometry-result", figures::RESULT)?;
    Some(Box::new(page))
}
