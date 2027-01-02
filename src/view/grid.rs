//! Module `view.grid`: the data grid (`data-grid`).
//!
//! The host keeps the rows and a [`DataGridState`]; the grid draws the planned rows and reports each
//! completed action as one [`DataGridEvent`]. [`ColumnManager`] and [`FilterBar`] arrange the same state
//! by pointer and keyboard, and group rows fold. [`PivotView`] and [`PivotFields`] show and arrange a
//! pivot of the same rows (`pivot-tables`).

mod block;
mod bulk;
mod cards;
mod chart;
mod conditions;
mod controls;
mod entry;
mod failures;
mod filter_builder;
mod link;
mod looks;
mod painter;
mod pivot;
#[cfg(feature = "marks")]
mod places;
mod saved;
mod state;
mod surface;
mod ticks;
mod totals;
mod words;

pub use bulk::{BulkAction, BulkBar};
pub use controls::{ColumnManager, FilterBar};
pub use entry::{EntryEditor, EntryState};
pub use failures::LoadFailures;
#[cfg(feature = "stories")]
pub(in crate::view) use failures::story_failures;
pub use filter_builder::FilterBuilder;
pub use link::CellEdit;
pub use looks::{ColumnGroup, PINNED_ROWS};
#[cfg(feature = "stories")]
pub(in crate::view) use pivot::story as story_pivot;
pub use pivot::{PivotEvent, PivotFields, PivotState, PivotTarget, PivotView};
#[cfg(feature = "marks")]
pub(in crate::view) use pivot::{PivotPlace, PivotPlaces};
#[cfg(feature = "marks")]
pub(in crate::view) use places::GridCells;
pub use saved::{SavedViewEvent, SavedViews};
pub use state::{DataGridEvent, DataGridState};
pub use surface::DataGrid;

#[cfg(test)]
mod tests;
