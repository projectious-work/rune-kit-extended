//! The texts about the people who work on something together (`co-editing`).

use rune_kit::{Kit, KitExt};

use super::texts::texts;

texts! {
    /// What the components say about others who work on the same thing. The `Kit` carries them, so a
    /// host replaces them once with `Kit::with_ext`.
    PeopleMessages {
        /// The button with the people, and the title of their list; knows `{count}`.
        here: "People here: {count}",
        /// Nobody else is there.
        alone: "Nobody else is here",
        /// Behind the name of the user.
        me: "You",
        /// Someone who is at this place; knows `{name}`.
        at: "{name} is here",
        /// Someone who changes this place now; knows `{name}`.
        writing: "{name} is editing",
        /// Someone in the list who changes something now.
        busy: "Editing",
        /// Someone in the list who looks at something.
        looks: "Viewing",
        /// Shows or hides where the others are.
        show: "Show where others are",
        /// The button that goes to where someone is; knows `{name}`.
        go: "Go to {name}",
        /// More people than the list shows; knows `{count}`.
        more: "And {count} more",
    }
}
