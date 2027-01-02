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
#[cfg(feature = "gantt")]
mod bar;
#[cfg(feature = "plan-calendar")]
mod calendar;
#[cfg(feature = "plan-calendar")]
mod calendar_state;
#[cfg(feature = "capacity-plan")]
mod capacity;
#[cfg(feature = "capacity-plan")]
mod capacity_state;
#[cfg(feature = "capacity-plan")]
mod capacity_table;
mod common;
mod desk;
mod desk_line;
mod detailing;
mod edit;
mod editing;
#[cfg(feature = "file-export")]
mod export;
#[cfg(feature = "gantt")]
mod gantt;
#[cfg(all(feature = "planning", feature = "stories"))]
mod gantt_story;
mod link;
#[cfg(feature = "task-network")]
mod network;
#[cfg(feature = "task-network")]
mod network_draw;
#[cfg(feature = "task-network")]
mod network_edit;
#[cfg(feature = "task-network")]
mod network_line;
#[cfg(feature = "task-network")]
mod network_list;
#[cfg(feature = "task-network")]
mod network_state;
#[cfg(feature = "task-network")]
mod network_text;
mod parts;
#[cfg(feature = "portfolio")]
mod portfolio;
#[cfg(feature = "portfolio")]
mod portfolio_axis;
#[cfg(feature = "portfolio")]
mod portfolio_edit;
#[cfg(feature = "portfolio")]
mod portfolio_rows;
#[cfg(feature = "portfolio")]
mod portfolio_state;
#[cfg(feature = "resource-plan")]
mod resource;
#[cfg(feature = "resource-plan")]
mod resource_state;
#[cfg(feature = "roadmap")]
mod roadmap;
#[cfg(feature = "roadmap")]
mod roadmap_state;
mod slack;
mod staff;
mod state;
#[cfg(all(feature = "planning", feature = "stories"))]
mod story;
mod text;
mod words;

/// How many tasks a plan has and from when to when, for a text beside a plan.
#[cfg(feature = "document-embeds")]
pub(in crate::view) fn plan_summary(state: &GanttState, kit: &rune_kit::Kit) -> String {
    let messages = kit.ext::<crate::view::messages::Messages>();
    text::summary(state, &messages, &text::written(kit))
}

#[cfg(feature = "plan-calendar")]
pub use calendar::CalendarView;
#[cfg(feature = "plan-calendar")]
pub use calendar_state::{CalendarEvent, CalendarMode, CalendarState};
#[cfg(feature = "capacity-plan")]
pub use capacity::CapacityView;
#[cfg(feature = "capacity-plan")]
pub use capacity_state::{CapacityEvent, CapacityMode, CapacityState};
pub use edit::PlanProposal;
#[cfg(feature = "gantt")]
pub use gantt::GanttView;
#[cfg(all(feature = "planning", feature = "stories"))]
pub(in crate::view) use gantt_story::{story_gantt, story_gantt_editing};
#[cfg(feature = "task-network")]
pub use network::NetworkView;
#[cfg(feature = "task-network")]
pub use network_state::{NetworkEvent, NetworkItem, NetworkState};
#[cfg(feature = "portfolio")]
pub use portfolio::PortfolioView;
#[cfg(feature = "portfolio")]
pub use portfolio_edit::PortfolioProposal;
#[cfg(feature = "portfolio")]
pub use portfolio_state::{PortfolioEvent, PortfolioItem, PortfolioMode, PortfolioState};
#[cfg(feature = "resource-plan")]
pub use resource::ResourceView;
#[cfg(feature = "resource-plan")]
pub use resource_state::{BucketSize, ResourceEvent, ResourceState};
#[cfg(feature = "roadmap")]
pub use roadmap::RoadmapView;
#[cfg(feature = "roadmap")]
pub use roadmap_state::{RoadmapEvent, RoadmapLevel, RoadmapState};
pub use slack::slack_text;
pub use staff::WorkProposal;
pub use state::{GanttEvent, GanttState, Zoom};
#[cfg(all(feature = "planning", feature = "stories"))]
pub(in crate::view) use story::{
    story_calendar, story_capacity, story_network, story_resources, story_roadmap,
};
