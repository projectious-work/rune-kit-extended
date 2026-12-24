//! Module `view.planning`: the Gantt view (`gantt-view`) and the resource, calendar and roadmap
//! views (`planning-views`).
//!
//! [`GanttView`] shows a [`Plan`] as a tree of tasks beside a calendar axis. A host keeps a
//! [`GanttState`] and gets a [`GanttEvent`] for each thing the user did. The view changes no task:
//! with [`GanttView::editable`] it proposes changes (`gantt-editing`), which the host answers.
//!
//! [`ResourceView`], [`CalendarView`] and [`RoadmapView`] show the same plan for reading. All
//! share the selection by the identity of the task: each state has `current` and `go_to`.
//!
//! [`Plan`]: crate::model::plan::Plan

mod bar;
mod calendar;
mod calendar_state;
mod common;
mod edit;
mod editing;
mod gantt;
#[cfg(feature = "stories")]
mod gantt_story;
mod link;
mod parts;
mod resource;
mod resource_state;
mod roadmap;
mod roadmap_state;
mod state;
#[cfg(feature = "stories")]
mod story;
mod text;
mod words;

pub use calendar::CalendarView;
pub use calendar_state::{CalendarEvent, CalendarMode, CalendarState};
pub use edit::PlanProposal;
pub use gantt::GanttView;
#[cfg(feature = "stories")]
pub(in crate::view) use gantt_story::{story_gantt, story_gantt_editing};
pub use resource::ResourceView;
pub use resource_state::{BucketSize, ResourceEvent, ResourceState};
pub use roadmap::RoadmapView;
pub use roadmap_state::{RoadmapEvent, RoadmapLevel, RoadmapState};
pub use state::{GanttEvent, GanttState, Zoom};
#[cfg(feature = "stories")]
pub(in crate::view) use story::{story_calendar, story_resources, story_roadmap};
