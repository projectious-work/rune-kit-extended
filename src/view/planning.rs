//! Module `view.planning`: the Gantt view (`gantt-view`).
//!
//! [`GanttView`] shows a [`Plan`] as a tree of tasks beside a calendar axis. A host keeps a
//! [`GanttState`] and gets a [`GanttEvent`] for each thing the user did. The view changes no task:
//! with [`GanttView::editable`] it proposes changes (`gantt-editing`), which the host answers.
//! RoadmapView, CalendarView and ResourceView come with their features.
//!
//! [`Plan`]: crate::model::plan::Plan

mod bar;
mod edit;
mod editing;
mod gantt;
mod link;
mod parts;
mod state;
#[cfg(feature = "stories")]
mod story;
mod text;
mod words;

pub use edit::PlanProposal;
pub use gantt::GanttView;
pub use state::{GanttEvent, GanttState, Zoom};
#[cfg(feature = "stories")]
pub(in crate::view) use story::{story_gantt, story_gantt_editing};
