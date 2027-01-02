//! What charts that are always shown whole need of Rune's drawing and input interfaces: the input
//! of the element that holds them, and rectangles in colors of a scale.

use rune::{El, Tx};

use super::input::{Fingers, wire};
use crate::model::plot::PlotInput;

/// Makes `element` pass its size, pointer and drags to `handler`. The wheel stays with the page
/// around it.
pub(crate) fn listening<S: 'static>(
    element: El,
    handler: impl Fn(&mut S, PlotInput, &mut Tx) + 'static,
) -> El {
    // No element has this key, so the wheel scrolls the page.
    let none = "whole-chart/no-wheel".to_owned();
    wire(element, handler, Some(none), Fingers::STILL)
}

/// Whether one line of text in this style is no wider than `width`.
pub(crate) fn fits(words: &str, style: rune::TextStyle, width: f32) -> bool {
    rune::text::measure(words, &[], style, None).0 <= width
}

/// Rectangles in the given colors, over the whole of the parent.
#[cfg(feature = "charts-statistical-base")]
pub(crate) fn fills(rects: &[([f32; 4], rune::Color)]) -> El {
    rune::canvas(super::paint::filled(rects))
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .a11y_hidden()
}
