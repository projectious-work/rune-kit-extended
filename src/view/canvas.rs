//! Module `view.canvas`: draw freely on a ground without edges (`canvas`).
//!
//! [`CanvasView`] shows a [`CanvasState`], which the host stores: the drawing, what is chosen and the
//! steps to undo. [`CanvasCommand`] names what buttons of the host can do with it.

mod bar;
mod camera;
mod command;
mod create_panel;
#[cfg(feature = "export")]
mod export;
mod frame;
mod gesture;
mod grip;
mod menu;
mod object;
mod paint;
mod several;
mod state;
#[cfg(test)]
mod tests;
mod tool;
mod view;
mod writing;

pub use command::{CanvasCommand, Reorder};
pub use create_panel::{CreateItem, CreateKind, CreatePanel, CreateState};
pub use state::{CanvasState, CanvasStyle};
pub use tool::CanvasTool;
pub use view::{CanvasEvent, CanvasView};
