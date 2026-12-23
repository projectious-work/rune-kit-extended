//! Module `view.planning`: the Gantt view (`gantt-view`).
//!
//! [`GanttView`] shows a [`Plan`] as a tree of tasks beside a calendar axis. A host keeps a
//! [`GanttState`] and gets a [`GanttEvent`] for each thing the user did. The view changes no task.
//! RoadmapView, CalendarView and ResourceView come with their features.
//!
//! [`Plan`]: crate::model::plan::Plan

mod gantt;
mod link;
mod parts;
mod state;
mod text;

pub use gantt::GanttView;
pub use state::{GanttEvent, GanttState, Zoom};
