//! Module `view.planning`: the Gantt view (`gantt-view`) and the resource, calendar and roadmap
//! views (`planning-views`).
//!
//! [`GanttView`] shows a [`Plan`] as a tree of tasks beside a calendar axis. A host keeps a
//! [`GanttState`] and gets a [`GanttEvent`] for each thing the user did. The view changes no task:
//! with [`GanttView::editable`] it proposes changes (`gantt-editing`), which the host answers.
//!
//! [`CapacityView`] shows utilization and over-allocation over time (`capacity-analysis`).
//! [`ResourceView`], [`CalendarView`], [`RoadmapView`] and [`NetworkView`] show the same plan
//! for reading; the last as a network of its dependencies (`task-network`). All
//! share the selection by the identity of the task: each state has `current` and `go_to`.
//!
//! [`Plan`]: crate::model::plan::Plan

mod arranging;
mod bar;
mod calendar;
mod calendar_state;
mod capacity;
mod capacity_state;
mod capacity_table;
mod common;
mod desk;
mod desk_line;
mod detailing;
mod edit;
mod editing;
#[cfg(feature = "export")]
mod export;
mod gantt;
#[cfg(feature = "stories")]
mod gantt_story;
mod link;
mod network;
mod network_draw;
mod network_edit;
mod network_line;
mod network_list;
mod network_state;
mod network_text;
mod parts;
mod portfolio;
mod portfolio_axis;
mod portfolio_edit;
mod portfolio_rows;
mod portfolio_state;
mod resource;
mod resource_state;
mod roadmap;
mod roadmap_state;
mod slack;
mod staff;
mod state;
#[cfg(feature = "stories")]
mod story;
mod text;
mod words;

/// How many tasks a plan has and from when to when, for a text beside a plan.
#[cfg(feature = "embeds")]
pub(in crate::view) fn plan_summary(state: &GanttState, kit: &rune_kit::Kit) -> String {
    let messages = kit.ext::<crate::view::messages::Messages>();
    text::summary(state, &messages, &text::written(kit))
}

pub use calendar::CalendarView;
pub use calendar_state::{CalendarEvent, CalendarMode, CalendarState};
pub use capacity::CapacityView;
pub use capacity_state::{CapacityEvent, CapacityMode, CapacityState};
pub use edit::PlanProposal;
pub use gantt::GanttView;
#[cfg(feature = "stories")]
pub(in crate::view) use gantt_story::{story_gantt, story_gantt_editing};
pub use network::NetworkView;
pub use network_state::{NetworkEvent, NetworkItem, NetworkState};
pub use portfolio::PortfolioView;
pub use portfolio_edit::PortfolioProposal;
pub use portfolio_state::{PortfolioEvent, PortfolioItem, PortfolioMode, PortfolioState};
pub use resource::ResourceView;
pub use resource_state::{BucketSize, ResourceEvent, ResourceState};
pub use roadmap::RoadmapView;
pub use roadmap_state::{RoadmapEvent, RoadmapLevel, RoadmapState};
pub use slack::slack_text;
pub use staff::WorkProposal;
pub use state::{GanttEvent, GanttState, Zoom};
#[cfg(feature = "stories")]
pub(in crate::view) use story::{
    story_calendar, story_capacity, story_network, story_resources, story_roadmap,
};
