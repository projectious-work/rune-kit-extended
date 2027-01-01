//! The texts of changing a plan in its network (`task-network`). The `Kit` carries them beside
//! [`Messages`](super::Messages), so a host replaces them the same way.

use rune_kit::{Kit, KitExt};

use super::texts::texts;

texts! {
    /// What the network says of changing its plan, beside the texts that it shares with the chart.
    NetworkEditMessages {
        /// How to begin.
        choose: "Select a task or a dependency to change it",
        /// The keys where only dependencies change.
        keys: "C links the selected task: the arrows choose the other one, T its type, Enter proposes, Escape cancels. Delete deletes the selected dependency",
        /// The keys where tasks change too.
        task_keys: "C links the selected task: the arrows choose the other one, T its type, Enter proposes, Escape cancels. A creates a task after it, R renames it, Delete deletes the selected task or dependency",
    }
}
