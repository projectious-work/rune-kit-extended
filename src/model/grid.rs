//! Module `model.grid`: the values of a table and what a grid computes from them (`data-grid`).
//!
//! Everything here is a plain function over data without Rune, so that a host can run it on its own
//! thread. Copy and paste follow with the view.

mod aggregate;
mod config;
mod decimal;
mod plan;
mod value;

pub use aggregate::Aggregate;
pub use config::{ColumnView, Filter, FilterSpec, SCHEMA_VERSION, SortSpec, ViewConfig};
pub use decimal::Decimal;
pub use plan::{ColumnSpec, Editor, Facet, PlanRow, RowPlan, RowSource, facets, plan};
pub use value::{CellValue, Finite};
