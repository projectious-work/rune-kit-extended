//! Module `view.print` (`print-view`): pages of tables, plans and reports.
//!
//! The host describes a [`PrintDocument`] and keeps a [`PrintState`]. A [`PrintView`] lays it out
//! on paper, shows the pages and, when the user prints, draws them one by one and reports their
//! pictures. The library sends nothing to a printer: the host puts the pages into a PDF with
//! `model::export::PdfWriter`, or hands them to the system.

mod document;
#[cfg(feature = "formulas")]
mod formulas;
mod layout;
mod page;
#[cfg(feature = "planning-base")]
mod plan;
mod state;
mod view;

pub use document::{PrintDocument, PrintPart};
#[cfg(feature = "planning-base")]
pub use plan::PrintPlan;
pub use state::{PrintEvent, PrintState};
pub use view::PrintView;
