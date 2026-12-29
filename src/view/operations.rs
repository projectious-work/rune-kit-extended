//! Module `view.operations`: what the people see who keep systems running: the lines of a log as they
//! arrive (`log-view`) and the resources with their state and use (`resource-catalog`).
//!
//! The library asks no system: the host collects the lines and the figures and passes them on.

mod catalog;
mod details;
mod lines;
mod log_state;
mod log_view;
mod parts;
mod resource;
mod resource_card;
mod status_card;
#[cfg(feature = "stories")]
mod story;

pub use catalog::{ResourceCatalog, ResourceEvent, ResourceState};
pub use log_state::{LogEvent, LogState};
pub use log_view::LogView;
pub use resource::{Resource, ResourceStatus, Usage, UsageLevel};
pub use status_card::StatusCard;
#[cfg(feature = "stories")]
pub(in crate::view) use story::{story_catalog, story_log};
