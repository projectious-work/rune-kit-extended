//! What charts need of Rune's drawing and text measurement interfaces: the sign of a series in a
//! legend, the drawing of a sparkline and the size of a text.

use crate::view::tokens::caption;
use rune::{El, canvas, canvas_with};
use rune_kit::Kit;

use super::paint::{Paints, shape};
use crate::model::plot::Primitive;

/// The width and height of one line of `text` in the small style of the Kit.
pub(crate) fn measure(kit: &Kit, text: &str) -> (f32, f32) {
    rune::text::measure(text, &[], caption(kit), None)
}

/// The same in a style.
#[cfg(feature = "charts-statistical-base")]
pub(crate) fn measure_in(text: &str, style: rune::TextStyle) -> (f32, f32) {
    rune::text::measure(text, &[], style, None)
}

/// The same for a name, which stands out from the values beside it.
#[cfg(any(feature = "charts-network-base", feature = "map-view"))]
pub(crate) fn measure_name(kit: &Kit, text: &str) -> (f32, f32) {
    rune::text::measure(text, &[], crate::view::tokens::overline(kit), None)
}

/// `text` in the small style, shortened with an ellipsis to at most `room` points.
pub(crate) fn shortened(kit: &Kit, text: &str, room: f32) -> String {
    // Longer ones have no room anywhere, and measuring them takes long.
    let text = &*crate::model::base::effort::name(text);
    if room <= 0.0 || measure(kit, text).0 <= room {
        return text.to_owned();
    }
    let ends: Vec<usize> = text.char_indices().map(|(at, _)| at).collect();
    let cut = |chars: usize| format!("{}…", text[..ends[chars]].trim_end());
    // The most characters that still fit.
    let (mut fits, mut over) = (0, ends.len());
    while over - fits > 1 {
        let middle = fits + (over - fits) / 2;
        if measure(kit, &cut(middle)).0 <= room {
            fits = middle;
        } else {
            over = middle;
        }
    }
    cut(fits)
}

/// A drawing of `primitives` of a fixed size, as the sign of a series.
pub(crate) fn swatch(kit: &Kit, size: [f32; 2], primitives: &[Primitive]) -> El {
    canvas(shape(primitives, None, &Paints::of(kit)))
        .size(size[0], size[1])
        .a11y_hidden()
}

/// A drawing that fills its parent with what `draw` gives for its size. Areas and markers take
/// the colors of their role.
pub(crate) fn sparkline_canvas(
    kit: &Kit,
    draw: impl Fn([f32; 2]) -> Vec<Primitive> + 'static,
) -> El {
    let paints = Paints::of(kit);
    canvas_with(move |size, _| shape(&draw(size), None, &paints))
        .w_full()
        .h_full()
        .a11y_hidden()
}

#[cfg(test)]
mod tests {
    use super::measure;
    use rune_kit::Kit;

    #[test]
    fn a_longer_text_is_wider() {
        let kit = Kit::neutral(false);
        assert!(measure(&kit, "mmmm").0 > measure(&kit, "m").0);
    }
}
