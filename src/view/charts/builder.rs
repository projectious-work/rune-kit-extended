//! `ChartBuilder`: charts that the user puts together from the columns of a table (`chart-builder`).
//!
//! The host keeps a [`BuilderState`] with the table and gets one [`BuilderEvent`] for each choice. The
//! [`Recipe`] can be stored, and [`BuilderState::chart`] gives the chart for a place of its own.
//!
//! [`Recipe`]: crate::model::chart::Recipe

mod choices;
mod state;
mod view;

pub use state::{BuilderEvent, BuilderState};
pub use view::ChartBuilder;
