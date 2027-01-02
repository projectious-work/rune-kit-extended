//! `MarkMessages`: the texts of the marks on a view, beside those of the comments.

use rune_kit::{Kit, KitExt};

use super::texts::texts;

texts! {
    /// The texts of the marks on a view, in English by default; those of the conversations are
    /// `CommentMessages`. The `Kit` carries them, so a host replaces them once with `Kit::with_ext`.
    MarkMessages {
        /// The name of the tools.
        tools: "Marks",
        /// Sets a numbered point.
        pin: "Point",
        /// Draws a line around something.
        circle: "Circle",
        /// Draws a line under words.
        underline: "Underline",
        /// Puts a colored ground under words.
        highlight: "Highlight",
        /// Draws a box with a label.
        frame: "Frame",
        /// The choice of the color.
        color: "Color",
        /// A color; `{number}` counts them.
        color_of: "Color {number}",
        /// Shows the marks, or hides them.
        show: "Show marks",
        /// Shows the comments beside the view, or hides them.
        list: "Comments",
        /// Takes the chosen mark away.
        remove: "Delete mark",
        /// Puts the chosen mark somewhere else.
        place: "Move mark",
        /// The field for the label of a frame.
        label: "Label of the frame",
        /// A mark by its number, kind and place: `{number}`, `{kind}`, `{about}`.
        mark: "{kind} {number}: {about}",
        /// What a mark is about in the list: `{number}` and `{about}`.
        about: "{number} · {about}",
        /// What a mark is about that is on a place without words.
        place_only: "Place without text",
        /// The thing of a mark is gone.
        lost: "What was marked here is no longer there.",
        /// How to mark with the mouse or a finger.
        help_press: "Press a place to mark it.",
        /// How to draw with the mouse or a finger.
        help_draw: "Draw around what you want to mark.",
        /// How to choose words with the mouse or a finger.
        help_words: "Select the words to mark.",
        /// How to mark with the keyboard.
        help_keys: "The up and down keys choose a part, left and right its words, Shift adds more. Enter marks it, Escape ends.",
        /// A mark was made; `{number}` is its number.
        made: "Mark {number} made",
        /// There is nothing to mark there.
        nothing: "There is nothing to mark here.",
        /// The host could not do it; `{reason}` comes from the host.
        failed: "Not done: {reason}",
        /// Takes away the reason why something was not done.
        dismiss: "Dismiss",
        /// There is no mark.
        none: "No marks yet",
        /// There is no mark that goes on.
        none_open: "No open marks",
    }
}
