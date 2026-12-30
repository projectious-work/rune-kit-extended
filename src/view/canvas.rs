//! Module `view.canvas`: draw freely on a ground without edges (`canvas`).

// The canvas view, which is being built, draws them.
#[allow(dead_code)]
mod object;
mod overview;
mod slides;

pub use overview::{ContentsList, OverviewMap, OverviewState, say_stop};
pub use slides::{DrawPart, Presentation, SlideList, SlidesEvent, SlidesState};
