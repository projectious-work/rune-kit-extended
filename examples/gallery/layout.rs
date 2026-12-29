//! How a page is laid out. Every page uses these parts, so that all pages have the same edges and the
//! same distances. `stage` draws the head of the page and its margin; a page adds neither.

use super::space;
use rune::{El, ScrollSpec, col, row, text};
use rune_kit::Kit;

/// One line of controls that wraps where the window is narrow: the choices first, then the actions.
pub fn controls(k: &Kit, items: impl IntoIterator<Item = El>) -> El {
    row()
        .w_full()
        .flex_wrap()
        .gap(space::of(k).group)
        .items_center()
        .children(items)
}

/// What happened last, as quiet text. It stands at the end of the controls, or below an example.
pub fn status(k: &Kit, key: &str, words: &str) -> El {
    text(words.to_owned())
        .key(key.to_owned())
        .role("status")
        .font(k.ty.small)
        .color(k.c.text_muted)
}

/// The heading of a part of a page, such as a block of the side column.
pub fn heading(k: &Kit, words: &str) -> El {
    text(words.to_owned())
        .role("heading")
        .font(k.ty.body_medium)
        .color(k.c.text_base)
        .single_line()
}

/// A named block of the side column.
pub fn block(k: &Kit, title: &str, body: El) -> El {
    col()
        .self_stretch()
        .gap(space::of(k).related)
        .child(heading(k, title))
        .child(body)
}

/// The side column: settings of the component beside it, which scroll where the window is low.
pub fn side(k: &Kit, key: &str, blocks: impl IntoIterator<Item = El>) -> El {
    // The focus rings need the room at the side of what scrolls.
    col()
        .key(key.to_owned())
        .w(space::SIDE)
        .min_h(0.0)
        .padding(space::ring(k))
        .gap(space::of(k).section)
        .scroll(ScrollSpec::default())
        .children(blocks)
}

/// The body of a page that fills the window: the controls, then the component with all the room
/// that is left, and the side column at its right.
pub fn work(k: &Kit, controls: Option<El>, main: El, side: Option<El>) -> El {
    let main = col()
        .w(0.0)
        .grow(1.0)
        .min_w(0.0)
        .min_h(0.0)
        .self_stretch()
        .child(main);
    col()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .gap(space::of(k).group)
        .children(controls)
        .child(
            row()
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .gap(space::of(k).section)
                .items_stretch()
                .child(main)
                .children(side),
        )
}
