//! The texts about the others who draw on the same canvas.

use rune_kit::{Kit, KitExt};

use super::texts::texts;

texts! {
    /// What a canvas says about the others who draw on it. The names of the people and the button with
    /// them have their texts in [`PeopleMessages`](super::PeopleMessages). The `Kit` carries both, so a
    /// host replaces them once with `Kit::with_ext`.
    CanvasPresenceMessages {
        /// Shows or hides the pointers of the others and what they have chosen.
        show: "Show pointers of others",
        /// Calls everyone to the part of the drawing that the user sees.
        gather: "Bring everyone to me",
        /// Said after it.
        gathered: "Everyone comes to your view",
        /// The view goes where someone goes; knows `{name}`.
        following: "Following {name}",
        /// Someone has called the user to where they are; knows `{name}`.
        called: "{name} brings you to their view",
        /// The button that ends it.
        stop: "Stop following",
        /// A change of the user no longer fitted what others did meanwhile.
        missed: "Someone else changed the same thing. Your last change was not kept.",
        /// The button that closes this notice.
        close: "Close",
    }
}
