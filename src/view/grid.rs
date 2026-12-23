//! Module `view.grid`: the data grid (`data-grid`).
//!
//! The host keeps the rows and a [`DataGridState`]; the grid draws the planned rows and reports each
//! completed action as one [`DataGridEvent`]. The column manager and the filter bar follow.

mod state;
mod surface;

pub use state::{DataGridEvent, DataGridState};
pub use surface::DataGrid;
