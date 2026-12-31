//! `TourMessages`: the texts of the guided tours and of the quick start.

use rune_kit::{Kit, KitExt};

/// The texts of guided tours and of the quick start, in English by default. The `Kit` carries
/// them, so a host replaces them once with `Kit::with_ext`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TourMessages {
    /// Where the user is in a tour; knows `{step}` and `{count}`.
    pub step: String,
    /// The button to the step before.
    pub back: String,
    /// The button to the next step.
    pub next: String,
    /// The button that ends the last step.
    pub done: String,
    /// The button that leaves a tour early.
    pub skip: String,
    /// How many tasks of a quick start are done; knows `{done}` and `{count}`.
    pub tasks_done: String,
    /// Says that a task is done, for a screen reader; knows `{title}`.
    pub task_done: String,
    /// Shown when all tasks are done.
    pub all_done: String,
    /// The button that hides a quick start; knows `{title}`.
    pub hide: String,
}

impl Default for TourMessages {
    fn default() -> TourMessages {
        TourMessages {
            step: "Step {step} of {count}".into(),
            back: "Back".into(),
            next: "Next".into(),
            done: "Done".into(),
            skip: "Skip tour".into(),
            tasks_done: "{done} of {count} done".into(),
            task_done: "Done: {title}".into(),
            all_done: "Everything is set up.".into(),
            hide: "Hide: {title}".into(),
        }
    }
}

impl KitExt for TourMessages {
    fn derive(_: &Kit) -> TourMessages {
        TourMessages::default()
    }
}
