//! `CanvasMindMessages`: the texts of a mind map on a canvas.

use rune_kit::{Kit, KitExt};

/// The texts of a mind map on a canvas, in English by default. The `Kit` carries them, so a host replaces
/// them once with `Kit::with_ext`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CanvasMindMessages {
    /// The name of the map for assistive technology.
    pub name: String,
    /// How to use it with keys, for assistive technology.
    pub help: String,
    /// A topic without a text, and the field in which one is written.
    pub topic: String,
    /// The name of the line of buttons.
    pub toolbar: String,
    /// Adds a topic below the chosen one.
    pub add_below: String,
    /// Adds a topic beside the chosen one.
    pub add_beside: String,
    /// Hides what follows from a topic.
    pub fold: String,
    /// Shows it again.
    pub unfold: String,
    /// Removes a topic with what follows from it.
    pub remove: String,
    /// Shows the colors of a branch.
    pub color: String,
    /// The choice of no color of its own.
    pub no_color: String,
    /// All topics on the right.
    pub flow_right: String,
    /// Topics on both sides.
    pub flow_both: String,
    /// All topics below.
    pub flow_down: String,
    /// Said when there is no room for another topic.
    pub full: String,
}

impl Default for CanvasMindMessages {
    fn default() -> CanvasMindMessages {
        CanvasMindMessages {
            name: "Mind map".into(),
            help: "The arrow keys go to other topics, Tab adds one below, Enter one beside, F2 writes, Space folds, Alt with the arrow keys moves a topic, Alt and F10 go to the buttons, Escape leaves the map.".into(),
            topic: "Topic".into(),
            toolbar: "Mind map tools".into(),
            add_below: "Add a subtopic (Tab)".into(),
            add_beside: "Add a topic beside it (Enter)".into(),
            fold: "Collapse (Space)".into(),
            unfold: "Expand (Space)".into(),
            remove: "Delete the topic".into(),
            color: "Color of the branch".into(),
            no_color: "Automatic".into(),
            flow_right: "Arrange to the right".into(),
            flow_both: "Arrange on both sides".into(),
            flow_down: "Arrange downwards".into(),
            full: "This mind map cannot hold more.".into(),
        }
    }
}

impl KitExt for CanvasMindMessages {
    fn derive(_: &Kit) -> Self {
        CanvasMindMessages::default()
    }
}
