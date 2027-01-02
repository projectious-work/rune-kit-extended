//! Module `model.typeset`: pages that the TeX engine of this project sets, ready to be drawn
//! (`latex-engine`).
//!
//! [`engine::run`] reads a document and gives its pages as plain data; that can take seconds, so a
//! host does it beside the window. [`Sheet::all`] prepares the pages for a view.

pub use rune_kit_extended_tex as engine;

mod cut;
mod exact;
mod mixing;
mod outline;
mod sheet;
#[cfg(test)]
mod tests;

pub(crate) use exact::{Exact, Raster};
pub(crate) use sheet::Mark;
pub use sheet::{Sheet, SheetLine};
