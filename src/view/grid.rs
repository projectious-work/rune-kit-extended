//! Module `view.grid`: the data grid (`data-grid`).
//!
//! The host keeps the rows and a [`DataGridState`]; the grid draws the planned rows and reports each
//! completed action as one [`DataGridEvent`]. [`ColumnManager`] and [`FilterBar`] arrange the same state
//! by pointer and keyboard, and group rows fold. [`PivotView`] and [`PivotFields`] show and arrange a
//! pivot of the same rows (`pivot-tables`).

#[cfg(feature = "grid-table")]
mod block;
#[cfg(feature = "bulk-actions")]
mod bulk;
#[cfg(feature = "grid-table")]
mod cards;
#[cfg(feature = "grid-table")]
mod chart;
#[cfg(feature = "grid-table")]
mod conditions;
#[cfg(feature = "grid-controls")]
mod controls;
#[cfg(feature = "entry-table")]
mod entry;
#[cfg(feature = "grid-table")]
mod failures;
#[cfg(feature = "filter-builder")]
mod filter_builder;
#[cfg(feature = "grid-table")]
mod link;
#[cfg(feature = "grid-table")]
mod looks;
#[cfg(feature = "grid-table")]
mod order;
#[cfg(feature = "grid-table")]
mod painter;
#[cfg(feature = "pivot-tables")]
mod pivot;
#[cfg(feature = "saved-views")]
mod saved;
#[cfg(feature = "grid-table")]
mod state;
#[cfg(feature = "grid-table")]
mod surface;
#[cfg(feature = "grid-table")]
mod ticks;
#[cfg(feature = "grid-table")]
mod totals;
mod words;

#[cfg(feature = "bulk-actions")]
pub use bulk::{BulkAction, BulkBar};
#[cfg(feature = "grid-controls")]
pub use controls::{ColumnManager, FilterBar};
#[cfg(feature = "entry-table")]
pub use entry::{EntryEditor, EntryState};
#[cfg(feature = "grid-table")]
pub use failures::LoadFailures;
#[cfg(all(feature = "grid-table", feature = "stories"))]
pub(in crate::view) use failures::story_failures;
#[cfg(feature = "filter-builder")]
pub use filter_builder::FilterBuilder;
#[cfg(feature = "grid-table")]
pub use link::CellEdit;
#[cfg(feature = "grid-table")]
pub use looks::{ColumnGroup, PINNED_ROWS};
#[cfg(all(feature = "pivot-tables", feature = "stories"))]
pub(in crate::view) use pivot::story as story_pivot;
#[cfg(feature = "pivot-tables")]
pub use pivot::{PivotEvent, PivotFields, PivotState, PivotTarget, PivotView};
#[cfg(feature = "saved-views")]
pub use saved::{SavedViewEvent, SavedViews};
#[cfg(feature = "grid-table")]
pub use state::{DataGridEvent, DataGridState};
#[cfg(feature = "grid-table")]
pub use surface::DataGrid;

#[cfg(test)]
#[cfg(feature = "grid-table")]
mod tests;
