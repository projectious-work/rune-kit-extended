//! Docking (`docking`): panels in tabs that the user splits, floats and moves to windows of their
//! own.
//!
//! The host keeps a [`DockingState`] and builds the content of each panel by its identity.
//! [`Docking`] draws the groups of tabs and reports each completed change once. The library opens
//! no window: the layout says which groups stand in a window of their own, the host opens it and
//! draws it with [`Docking::build_window`].

mod group;
mod layout;
mod link;
mod menu;
mod moves;
mod place;
mod state;
#[cfg(feature = "serde")]
mod stored;
#[cfg(feature = "stories")]
mod story;
#[cfg(test)]
mod tests;
mod view;

pub use layout::{
    ClosedPlace, ClosedTab, DOCKING_VERSION, DockingLayout, DockingNode, FloatPlace, FloatingGroup,
    GroupId, MAX_DOCKED, PanelGroup,
};
pub use link::DockingEvent;
pub use moves::PanelTarget;
pub use state::DockingState;
#[cfg(feature = "stories")]
pub(in crate::view) use story::story_docking;
pub use view::Docking;
