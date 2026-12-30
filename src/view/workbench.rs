//! Module `view.workbench`: dashboards of resizable panels and application layouts
//! (`dashboard-layouts`), and panels in tabs that the user docks, floats and moves to windows of
//! their own (`docking`), and a ribbon of commands (`ribbon`).
//!
//! The host keeps a [`DashboardState`] and builds the content of each panel by its identity, so
//! this module knows no grid, chart or plan. [`Dashboard`] draws the panels with Rune Kit's `Dock`
//! and reports each completed change once. One panel can fill the dashboard for a while; the layout
//! does not change by that. [`DashboardLayout`] is a plain value that the host can
//! keep, and store with the feature `serde`. [`application_shell`] and [`list_and_detail`] start from Rune Kit's `SplitView` and
//! `MasterDetail`.

mod docking;
mod layout;
mod maximize;
mod panels;
mod recipes;
mod ribbon;
mod stack;
mod state;
#[cfg(feature = "serde")]
mod stored;
#[cfg(feature = "stories")]
mod story;
mod tabs;

#[cfg(feature = "stories")]
pub(in crate::view) use docking::story_docking;
pub use docking::{
    ClosedPlace, ClosedTab, DOCKING_VERSION, Docking, DockingEvent, DockingLayout, DockingNode,
    DockingState, FloatPlace, FloatingGroup, GroupId, MAX_DOCKED, PanelGroup, PanelTarget,
};
pub use layout::{
    ClosedPanel, DashboardLayout, DashboardNode, MAX_PANELS, PanelAxis, PanelSide, SCHEMA_VERSION,
};
pub use panels::{Dashboard, DashboardEvent};
pub use recipes::{application_shell, list_and_detail};
#[cfg(feature = "stories")]
pub(in crate::view) use ribbon::story_ribbon;
pub use ribbon::{Ribbon, RibbonEvent, RibbonGroup, RibbonItem, RibbonState, RibbonTab};
pub use state::DashboardState;
#[cfg(feature = "stories")]
pub(in crate::view) use story::story_dashboard;
