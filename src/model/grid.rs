//! Module `model.grid`: the values of a table and what a grid computes from them (`data-grid`).
//!
//! Everything here is a plain function over data without Rune, so that a host can run it on its own
//! thread.

mod aggregate;
mod config;
mod decimal;
mod edit;
mod groups;
mod history;
mod pivot;
mod plan;
mod remote;
#[cfg(feature = "export")]
mod sheet;
#[cfg(feature = "serde")]
mod stored;
mod value;

pub use aggregate::Aggregate;
pub use config::{
    COLUMN_WIDTHS, ColumnView, Filter, FilterSpec, SCHEMA_VERSION, SortSpec, ViewConfig,
};
pub use decimal::Decimal;
pub use edit::{CellChange, copy, paste, table};
pub use groups::{GroupPath, shown};
pub use history::{Blocked, Conflict, Direction, EditHistory, Proposal};
pub use pivot::{
    Measure, Pivot, PivotAggregate, PivotAxis, PivotField, PivotLayout, PivotLimits, PivotNode,
    PivotOrder, PivotPlace, PivotWords,
};
pub use plan::{ColumnSpec, Editor, Facet, PlanRow, RowPlan, RowSource, facets, given, plan};
pub use remote::{
    Answered, Block, BlockError, BlockRequest, Capabilities, FailureReason, LoadFailure, Query,
    RemoteLimits, RemoteRequests, RemoteRow, RemoteRows,
};
#[cfg(feature = "export")]
pub use sheet::{sheet, sheet_cell};
pub use value::{CellValue, Finite};

// The options of `copy` and `paste`, so that a user of this module needs no other.
pub use crate::model::export::{Delimiter, ReadLimits, WriteOptions};
