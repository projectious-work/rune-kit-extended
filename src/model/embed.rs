//! Module `model.embed` (`document-blocks`): reads the data blocks of a document.
//!
//! The text of a block comes from anyone. It is read completely before anything is drawn
//! (`RKA-044`): JSON with a schema name and version, no unknown field, within [`EmbedLimits`]
//! (`RKA-056`). A refusal names a reason and a place, never the text of the block (`RKA-060`).
//!
//! The crate has no JSON parser among its dependencies, so [`json`] is a small one.

mod chart;
mod json;
mod object;
mod plan;
#[cfg(test)]
mod tests;

pub use crate::model::base::{BlockError, BlockFault};
pub use chart::ChartBlock;
pub use plan::PlanBlock;

/// The largest block that is read (`limit` of the architecture).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct EmbedLimits {
    /// Bytes of the text of one block.
    pub embed_bytes: usize,
    /// Depth of nested objects and arrays.
    pub embed_depth: usize,
    /// Values in all arrays and objects of one block.
    pub embed_items: usize,
    /// Blocks of one document.
    pub embeds_per_document: usize,
    /// Days from the first to the last of a plan.
    pub plan_days: usize,
}

impl Default for EmbedLimits {
    fn default() -> EmbedLimits {
        EmbedLimits {
            embed_bytes: 262_144,
            embed_depth: 16,
            embed_items: 50_000,
            embeds_per_document: 100,
            plan_days: 3_660,
        }
    }
}
