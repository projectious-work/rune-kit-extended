//! Module `view.map` (`maps`): a map whose regions are colored by value and whose places are
//! circles, explored by pointer and keyboard or read as a table. It needs no connection.
//!
//! The host keeps a [`MapState`] and draws it with [`MapView`], which reports each completed action
//! as one [`MapEvent`].

mod chart;
mod draw;
#[cfg(feature = "export")]
mod export;
mod labels;
mod legend;
mod link;
#[cfg(feature = "marks")]
mod marked;
mod moving;
mod state;
#[cfg(feature = "stories")]
mod story;
mod table;
mod text;

pub use chart::MapView;
pub use moving::PlaceMove;
pub use state::{MapEvent, MapState};
#[cfg(feature = "stories")]
pub(in crate::view) use story::story_map;
