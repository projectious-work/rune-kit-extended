//! What both charts stand in: the one tab stop with the drawing or the table, and
//! the note below.

use crate::view::tokens::Readable;
use rune::{El, col, text};
use rune_kit::Kit;

use crate::view::render::clipped;
use crate::view::tokens::{caption, measures};

/// The column that holds a chart, which takes the size its parent gives it.
pub(super) fn root(key: &str, kit: &Kit) -> El {
    let root = col()
        .key(key.to_owned())
        .grow(1.0)
        .self_stretch()
        .min_w(0.0)
        .min_h(0.0)
        .gap(measures(kit).space.related);
    clipped(root, 0.0)
}

/// The box that takes the focus: with the drawing it is an application with keys of its own.
pub(super) fn plot_box(key: &str, kit: &Kit, table: bool, name: &str, summary: String) -> El {
    let layout = measures(kit);
    col()
        .key(format!("{key}/plot"))
        .grow(1.0)
        .self_stretch()
        .min_w(0.0)
        .min_h(0.0)
        .padding(layout.ring())
        .focusable(true)
        .focus_ring(layout.focus_width, -layout.focus_width, kit.c.border_focus)
        .role(if table { "group" } else { "application" })
        .label(name.to_owned())
        .description(summary)
}

/// What the chart does not show as given, in words that may take two lines.
pub(super) fn note(key: &str, said: String, kit: &Kit) -> El {
    text(said)
        .readable(kit)
        .key(format!("{key}/note"))
        .font(caption(kit))
        .color(kit.c.text_muted)
        .wrap()
        .self_stretch()
}
