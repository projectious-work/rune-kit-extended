//! The texts of the lanes of a board (`kanban-board`). The `Kit` carries them beside
//! [`Messages`](super::Messages), so a host replaces them the same way.

use rune_kit::{Kit, KitExt};

use super::texts::texts;

texts! {
    /// What a board says about its lanes.
    SwimlaneMessages {
        /// The number of lanes, behind the summary of the board; knows `{lanes}`.
        summary: "lanes: {lanes}",
        /// The button that moves the held card to the lane before.
        lane_up: "Lane up",
        /// The button that moves the held card to the lane after.
        lane_down: "Lane down",
        /// The place of a card in words; knows `{title}`, `{column}`, `{lane}`, `{at}` and
        /// `{count}`.
        place: "{title}: {column} in {lane}, position {at} of {count}",
        /// A column within a lane; knows `{column}` and `{lane}`.
        cell: "{column} in {lane}",
    }
}
