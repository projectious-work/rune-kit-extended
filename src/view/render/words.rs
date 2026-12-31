//! The size of text for pages that break their own lines.

/// The width of a piece of text in one line.
pub(crate) fn text_width(text: &str, style: rune::TextStyle) -> f32 {
    rune::text::measure(text, &[], style, None).0
}
