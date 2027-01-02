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

#[cfg(feature = "docking")]
mod docking;
#[cfg(feature = "dashboard")]
mod layout;
#[cfg(feature = "dashboard")]
mod maximize;
#[cfg(feature = "dashboard")]
mod panels;
mod recipes;
#[cfg(feature = "ribbon")]
mod ribbon;
#[cfg(feature = "dashboard")]
mod stack;
#[cfg(feature = "dashboard")]
mod state;
#[cfg(all(feature = "dashboard", feature = "serde"))]
mod stored;
#[cfg(all(feature = "workbench", feature = "stories"))]
mod story;
mod tabs;

#[cfg(all(feature = "docking", feature = "stories"))]
pub(in crate::view) use docking::story_docking;
#[cfg(feature = "docking")]
pub use docking::{
    ClosedPlace, ClosedTab, DOCKING_VERSION, Docking, DockingEvent, DockingLayout, DockingNode,
    DockingState, FloatPlace, FloatingGroup, GroupId, MAX_DOCKED, PanelGroup, PanelTarget,
};
#[cfg(feature = "dashboard")]
pub use layout::{
    ClosedPanel, DashboardLayout, DashboardNode, MAX_PANELS, PanelAxis, PanelSide, SCHEMA_VERSION,
};
#[cfg(feature = "dashboard")]
pub use panels::{Dashboard, DashboardEvent};
pub use recipes::{application_shell, list_and_detail};
#[cfg(all(feature = "ribbon", feature = "stories"))]
pub(in crate::view) use ribbon::story_ribbon;
#[cfg(feature = "ribbon")]
pub use ribbon::{Ribbon, RibbonEvent, RibbonGroup, RibbonItem, RibbonState, RibbonTab};
#[cfg(feature = "dashboard")]
pub use state::DashboardState;
#[cfg(all(feature = "workbench", feature = "stories"))]
pub(in crate::view) use story::story_dashboard;
