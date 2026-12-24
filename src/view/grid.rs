//! Module `view.grid`: the data grid (`data-grid`).
//!
//! The host keeps the rows and a [`DataGridState`]; the grid draws the planned rows and reports each
//! completed action as one [`DataGridEvent`]. [`ColumnManager`] and [`FilterBar`] arrange the same state
//! by pointer and keyboard, and group rows fold.

mod controls;
mod failures;
mod link;
mod state;
mod surface;
mod totals;

pub use controls::{ColumnManager, FilterBar};
pub use failures::LoadFailures;
#[cfg(feature = "stories")]
pub(in crate::view) use failures::story_failures;
pub use link::CellEdit;
pub use state::{DataGridEvent, DataGridState};
pub use surface::DataGrid;

#[cfg(test)]
mod tests;
