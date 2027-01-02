//! Module `model.grid`: the values of a table and what a grid computes from them (`data-grid`).
//!
//! Everything here is a plain function over data without Rune, so that a host can run it on its own
//! thread.

mod aggregate;
mod bulk;
mod cell_chart;
mod condition;
mod config;
mod decimal;
mod edit;
mod entry;
mod fill;
mod formats;
mod groups;
mod history;
#[cfg(feature = "pivot-tables")]
mod pivot;
mod plan;
mod remote;
#[cfg(feature = "file-export")]
mod sheet;
#[cfg(feature = "serde")]
mod stored;
mod together;
mod tree;
mod value;
mod views;

pub use aggregate::Aggregate;
pub use bulk::{BulkPlan, LeftOut};
pub use cell_chart::{CHART_ROWS, CHART_SERIES, CellChart, CellSeries, ChartRefusal, cell_chart};
pub use condition::{CONDITION_DEPTH, CONDITION_TESTS, Condition, ConditionGroup, Join};
pub(crate) use config::Prepared;
pub use config::{
    COLUMN_WIDTHS, ColumnView, Filter, FilterSpec, SCHEMA_VERSION, SortSpec, ViewConfig,
};
pub use decimal::Decimal;
pub use edit::{CellChange, copy, paste, table};
pub use entry::{EntryTable, MOST_ENTRY_ROWS};
pub use fill::{BlockFacts, CellBlock, Toward, block_facts, clear, fill, paste_over};
pub use formats::{FormatRule, FormatStyle, Formats, Look, Mark, ValueBar};
pub use groups::{GroupPath, shown};
pub use history::{Blocked, Conflict, Direction, EditHistory, Proposal};
#[cfg(feature = "pivot-tables")]
pub use pivot::{
    Measure, Pivot, PivotAggregate, PivotAxis, PivotChange, PivotField, PivotLayout, PivotLimits,
    PivotNode, PivotOrder, PivotPlace, PivotWords,
};
pub use plan::{ColumnSpec, Editor, Facet, PlanRow, RowPlan, RowSource, facets, given, plan};
pub use remote::{
    Answered, Block, BlockError, BlockRequest, Capabilities, FailureReason, LoadFailure, Query,
    RemoteLimits, RemoteRequests, RemoteRow, RemoteRows,
};
#[cfg(feature = "file-export")]
pub use sheet::{sheet, sheet_cell};
pub use tree::{TREE_DEPTH, TreePlan, TreeRow, plan_tree, shown_rows};
pub use value::{CellValue, Finite};
pub use views::{NameRefusal, SavedView, VIEW_NAME, ViewList};

// The options of `copy` and `paste`, so that a user of this module needs no other.
pub use crate::model::export::{Delimiter, ReadLimits, WriteOptions};
