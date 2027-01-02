//! Module `view.canvas`: draw freely on a ground without edges (`canvas`).
//!
//! [`CanvasView`] shows a [`CanvasState`], which the host stores: the drawing, what is chosen and the
//! steps to undo. [`CanvasCommand`] names what buttons of the host can do with it.

mod bar;
mod camera;
mod command;
#[cfg(feature = "canvas-create")]
mod create_panel;
mod detail;
#[cfg(feature = "file-export")]
mod export;
mod frame;
mod gesture;
mod grip;
mod landing;
#[cfg(feature = "canvas-library")]
mod library_panel;
mod look_panel;
mod menu;
mod object;
mod overview;
mod paint;
mod panel;
#[cfg(feature = "canvas-poker")]
mod poker;
mod presence;
mod remarks;
mod session;
#[cfg(feature = "canvas-slides")]
mod slides;
mod state;
#[cfg(feature = "stories")]
mod story;
#[cfg(test)]
#[cfg(feature = "canvas")]
mod tests;
mod timer;
mod tool;
mod view;
mod votes;
mod writing;

pub use command::{CanvasCommand, Reorder};
#[cfg(feature = "canvas-create")]
pub use create_panel::{CreateItem, CreateKind, CreatePanel, CreateState};
#[cfg(feature = "canvas-library")]
pub use library_panel::{LibraryEvent, LibraryPanel, LibraryState};
pub use look_panel::{LOOK_PANEL_WIDTH, LookPanel, LookPanelState};
pub use overview::{ContentsList, OverviewMap, OverviewState, say_stop};
pub use panel::CanvasPanel;
#[cfg(feature = "canvas-slides")]
pub use slides::{DrawPart, Presentation, SlideList, SlidesEvent, SlidesState};
pub use state::{CanvasState, CanvasStyle};
#[cfg(feature = "stories")]
pub(in crate::view) use story::story_canvas;
pub use tool::CanvasTool;
pub use view::{CanvasEvent, CanvasView};
