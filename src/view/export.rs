//! Module `view.export` (`chart-export`): buttons that ask for a file, and pictures of components.
//!
//! The library writes no file. [`ExportBar`] reports which format the user wants, and
//! `model::export` turns rows into the bytes of it. A picture needs Rune to draw: the host keeps a
//! [`PictureState`], asks it for a picture and draws a [`PictureStage`], which draws the component
//! once beside the window and reports its pixels, or its areas, lines and letters.
//!
//! [`Exporter`] does all of this for a view that is [`Exportable`]: it adds a button to its toolbar
//! and reports the finished file.

mod bar;
#[cfg(feature = "kanban-board")]
mod board;
mod exporter;
mod stage;

pub use bar::{ExportBar, ExportFormat};
pub use exporter::{ExportFailure, ExportFile, ExportState, Exportable, Exporter};
pub use stage::{PictureEvent, PictureStage, PictureState};
