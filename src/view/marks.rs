//! Module `view.marks`: points, circles, lines and colors on everything that a view shows, each with
//! comments (`marks`).
//!
//! A [`MarkLayer`] goes around any element, such as a view of this library, a page that a host drew
//! or a whole screen. It finds the parts of what it shows by itself. A view that knows more about
//! its parts, such as the rows of a table, tells it with [`MarkMap`]. The host stores the marks.

mod bar;
#[cfg(feature = "charts-core")]
mod charts;
#[cfg(feature = "document-view")]
mod documents;
mod draw;
#[cfg(feature = "data-grid")]
mod grid;
#[cfg(feature = "viewers")]
mod images;
mod keys;
mod layer;
mod map;
mod measure;
#[cfg(feature = "viewers")]
mod pages;
#[cfg(feature = "data-grid")]
mod pivots;
mod place;
#[cfg(any(
    feature = "canvas",
    feature = "charts-financial",
    feature = "charts-statistical",
    feature = "diagrams",
    feature = "maps"
))]
mod planes;
mod scene;
mod state;
mod talk;
mod tools;

#[cfg(feature = "stories")]
pub(in crate::view) use bar::story_bar;
#[cfg(feature = "charts-core")]
pub(in crate::view) use charts::Charted;
#[cfg(feature = "charts-core")]
pub use charts::{ChartMarks, MarkChart};
#[cfg(feature = "document-view")]
pub use documents::DocumentMarks;
#[cfg(feature = "data-grid")]
pub use grid::GridMarks;
#[cfg(feature = "viewers")]
pub use images::ImageMarks;
pub use layer::{MarkEvent, MarkLayer};
pub use map::{MarkMap, MarkPart, MarkShown, MarkWordPlaces};
#[cfg(feature = "viewers")]
pub use pages::PageMarks;
#[cfg(feature = "data-grid")]
pub use pivots::PivotMarks;
#[cfg(any(
    feature = "canvas",
    feature = "charts-financial",
    feature = "charts-statistical",
    feature = "diagrams",
    feature = "maps"
))]
pub(in crate::view) use planes::{Glance, Plane, Thing, Way, Zooms, box_at};
#[cfg(any(
    feature = "canvas",
    feature = "charts-financial",
    feature = "charts-statistical",
    feature = "diagrams",
    feature = "maps"
))]
pub use planes::{MarkPlane, PlaneMarks};
pub use state::{MarkStanding, MarksState};

// Every color that a mark can have needs one of the theme.
const _: () = assert!(crate::model::marks::MARK_TINTS == 6);
