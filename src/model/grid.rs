//! Module `model.grid`: the values of a table and what a grid computes from them (`data-grid`).
//!
//! So far: values, their order and exact sums. Row plans, facets, view configuration, copy and paste
//! follow.

mod decimal;
mod value;

pub use decimal::Decimal;
pub use value::{CellValue, Finite};
