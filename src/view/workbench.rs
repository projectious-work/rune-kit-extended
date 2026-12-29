//! Module `view.workbench`: dashboards of resizable panels and application layouts
//! (`dashboard-layouts`).
//!
//! The host keeps a [`DashboardState`] and builds the content of each panel by its identity, so
//! this module knows no grid, chart or plan. [`Dashboard`] draws the panels with Rune Kit's `Dock`
//! and reports each completed change once. One panel can fill the dashboard for a while; the layout
//! does not change by that. [`DashboardLayout`] is a plain value that the host can
//! keep, and store with the feature `serde`. [`application_shell`] and [`list_and_detail`] start from Rune Kit's `SplitView` and
//! `MasterDetail`.

mod layout;
mod maximize;
mod panels;
mod recipes;
mod stack;
mod state;
#[cfg(feature = "serde")]
mod stored;
#[cfg(feature = "stories")]
mod story;

pub use layout::{
    ClosedPanel, DashboardLayout, DashboardNode, MAX_PANELS, PanelAxis, PanelSide, SCHEMA_VERSION,
};
pub use panels::{Dashboard, DashboardEvent};
pub use recipes::{application_shell, list_and_detail};
pub use state::DashboardState;
#[cfg(feature = "stories")]
pub(in crate::view) use story::story_dashboard;
