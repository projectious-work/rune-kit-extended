//! Scrolling at the edges of a viewport while something in it is dragged.

use rune::{DragAutoScroll, El};

/// Lets a viewport scroll while a drag stands within `edge` points of its sides, at most `speed`
/// points a second.
pub(crate) fn scroll_at_edges(viewport: El, edge: f32, speed: f32) -> El {
    viewport.scroll_drag_auto_scroll(DragAutoScroll::new(edge, speed).on_pointer_drag(true))
}
