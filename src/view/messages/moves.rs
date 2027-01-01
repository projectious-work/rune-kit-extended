//! `MoveMessages`: the texts of values and places that the user moves in a drawing.

use super::set::message_set;

message_set! {
    /// The texts of charts and maps whose values the user moves (`value-dragging`), in English by
    /// default. The `Kit` carries them, as it does [`Messages`](super::Messages).
    MoveMessages {
        /// How the values of a chart are changed, at the end of its description.
        values: "Drag a value to change it, or press Alt with an arrow key.",
        /// The same of a chart whose items have a second value.
        second: "Alt and Shift with an arrow key change the second value of an item.",
        /// How the places of a map are moved, at the end of its description.
        places: "Drag a place to move it, or press Alt with an arrow key.",
        /// Where a place of a map is, in degrees.
        degrees: "{north}° north, {east}° east",
        /// What is said of a place that was moved.
        place: "{name}: {at}",
        /// What is said of a value of an item, such as its target.
        value: "{name}, {part}: {value}",
    }
}
