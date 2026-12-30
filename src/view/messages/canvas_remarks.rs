//! `CanvasRemarkMessages`: the texts of the conversations on a canvas, beside those of the comments.

use rune_kit::{Kit, KitExt};

use super::texts::texts;

texts! {
    /// The texts of the conversations on a canvas, in English by default; those in the list are
    /// `CommentMessages`. The `Kit` carries them, so a host replaces them once with `Kit::with_ext`.
    CanvasRemarkMessages {
        /// Shows the marks of the conversations on the drawing, or hides them.
        show: "Show comments on the canvas",
        /// What a comment is about that stands beside all elements.
        ground: "On the canvas",
        /// What a comment is about whose element was removed.
        gone: "The element was removed",
        /// Someone whose name nobody knows.
        someone: "Someone",
        /// The mark of a conversation: `{name}` began it, `{about}` is its place, and `{count}` the number
        /// of its comments.
        mark: "Comment by {name}: {about}. Comments: {count}",
        /// How to use a mark with keys.
        mark_help: "Enter opens the conversation. The arrow keys move it.",
        /// Several marks at one place; `{count}` is their number.
        marks: "{count} conversations here",
        /// The place that a new comment is being written for.
        draft: "Place of the new comment",
        /// There is no room for more.
        full: "There is no room for more comments.",
    }
}
