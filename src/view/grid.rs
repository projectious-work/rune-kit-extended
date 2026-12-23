//! Module `view.grid`: the data grid (`data-grid`).
//!
//! The host keeps the rows and a [`DataGridState`]; the grid draws the planned rows and reports each
//! completed action as one [`DataGridEvent`]. [`ColumnManager`] and [`FilterBar`] arrange the same state
//! by pointer and keyboard.

mod controls;
mod link;
mod state;
mod surface;

pub use controls::{ColumnManager, FilterBar};
pub use link::CellEdit;
pub use state::{DataGridEvent, DataGridState};
pub use surface::DataGrid;
