//! Module `view.operations`: what the people see who keep systems running: the lines of a log as they
//! arrive (`log-view`) and the resources with their state and use (`resource-catalog`).
//!
//! The library asks no system: the host collects the lines and the figures and passes them on.

#[cfg(feature = "resource-catalog")]
mod catalog;
#[cfg(feature = "log-view")]
mod details;
#[cfg(feature = "log-view")]
mod lines;
#[cfg(feature = "log-view")]
mod log_state;
#[cfg(feature = "log-view")]
mod log_view;
mod parts;
mod resource;
#[cfg(feature = "resource-catalog")]
mod resource_card;
#[cfg(feature = "status-card")]
mod status_card;
#[cfg(all(feature = "operations", feature = "stories"))]
mod story;

#[cfg(feature = "resource-catalog")]
pub use catalog::{ResourceCatalog, ResourceEvent, ResourceState};
#[cfg(feature = "log-view")]
pub use log_state::{LogEvent, LogState};
#[cfg(feature = "log-view")]
pub use log_view::LogView;
pub use resource::{Resource, ResourceStatus, Usage, UsageLevel};
#[cfg(feature = "status-card")]
pub use status_card::StatusCard;
#[cfg(all(feature = "operations", feature = "stories"))]
pub(in crate::view) use story::{story_catalog, story_log};
