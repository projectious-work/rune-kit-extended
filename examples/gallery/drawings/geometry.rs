//! The page `geometry` (`geometry-figures@v1`): figures with angles and measures, the axes of a
//! school book and diagrams of sets.

#[path = "figures.rs"]
mod figures;

use rune_kit_extended::view::graph::DrawingState;

use super::{Sample, Shelf};

struct Geometry([Sample; 11]);

/// The drawings of the page.
pub(super) fn shelf() -> Option<Box<dyn Shelf>> {
    // One drawing to a line reads as the table it is.
    #[rustfmt::skip]
    let samples = [
        Sample::new("Triangle", DrawingState::new("geometry-triangle", figures::triangle().ok()?)),
        Sample::new("Medians", DrawingState::new("geometry-medians", figures::medians().ok()?)),
        Sample::new("Euclid", DrawingState::new("geometry-euclid", figures::euclid().ok()?)),
        Sample::new("Unit circle", DrawingState::new("geometry-unit-circle", figures::unit_circle().ok()?)),
        Sample::new("Curves", DrawingState::new("geometry-curves", figures::curves().ok()?)),
        Sample::new("Vectors", DrawingState::new("geometry-vectors", figures::vectors().ok()?)),
        Sample::new("Two sets", DrawingState::new("geometry-animals", figures::animals().ok()?)),
        Sample::new("Three sets", DrawingState::new("geometry-ideas", figures::ideas().ok()?)),
        Sample::new("Four sets", DrawingState::new("geometry-skills", figures::skills().ok()?)),
        Sample::new("Areas", DrawingState::new("geometry-readers", figures::readers().ok()?)),
        Sample::new("Emphasis", DrawingState::new("geometry-result", figures::result().ok()?)),
    ];
    Some(Box::new(Geometry(samples)))
}

impl Shelf for Geometry {
    fn samples(&self) -> &[Sample] {
        &self.0
    }

    fn samples_mut(&mut self) -> &mut [Sample] {
        &mut self.0
    }
}
