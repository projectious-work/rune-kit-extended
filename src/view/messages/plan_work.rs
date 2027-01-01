//! The texts of changing who works on a task, in the views of resources and of capacity
//! (`planning-views`, `capacity-analysis`). The `Kit` carries them beside
//! [`Messages`](super::Messages), so a host replaces them the same way.

use rune_kit::{Kit, KitExt};

use super::texts::texts;

texts! {
    /// What the views of resources and of capacity say while work is moved, given to others and changed.
    PlanWorkMessages {
        /// The button that changes how much of a person a task takes.
        amount: "Amount",
        /// The button that adds a person to a task.
        join: "Add person",
        /// The button that ends the work of a person on a task.
        leave: "Remove person",
        /// The button that takes less.
        less: "Less",
        /// The button that takes more.
        more: "More",
        /// The button that takes the person above.
        above: "Person above",
        /// The button that takes the person below.
        below: "Person below",
        /// Work that goes to someone else; knows `{title}`, `{from}` and `{to}`.
        given: "{title} goes from {from} to {to}",
        /// A new person on a task; knows `{name}` and `{title}`.
        joined: "{name} works on {title}",
        /// An amount of work; knows `{name}`, `{title}` and `{amount}`.
        takes: "{name} on {title}: {amount}",
        /// A person who leaves a task; knows `{name}` and `{title}`.
        left: "{name} no longer works on {title}",
        /// Why a person cannot get a task; knows `{name}` and `{title}`.
        already: "{name} works on {title} already",
        /// Why there is no work to change; knows `{title}`.
        no_work: "Nobody works on {title}",
        /// Why no person can be added; knows `{title}`.
        all_work: "Everyone works on {title} already",
        /// The keys that change work in the view of resources.
        resource_keys: "M move, S start, E end, A amount, G adds a person, Delete removes one; then the arrows change the days, the amount or the person, Enter proposes, Escape cancels",
        /// The keys that change work in the view of capacity.
        capacity_keys: "V move, S start, E end, A amount, G adds a person, Delete removes one; then the arrows change the days, the amount or the person, Enter proposes, Escape cancels",
    }
}
