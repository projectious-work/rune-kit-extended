//! Maps of tiles (feature `tiles`): layers of cells that show parts of one picture, what each tile
//! means for bodies, light and paths, and borders that find their picture themselves. The feature
//! `tiled` reads maps of the editor *Tiled*.
//!
//! x grows to the right and y down, from the cell `[0, 0]` at the top left.
//!
//! ```
//! use rune_kit_extended_sim::tiles::{Tile, TileKind, TileLayer, TileSet};
//!
//! let mut set = TileSet::default();
//! set.set(7, TileKind { solid: true, opaque: true, cost: 0 })?;
//! let mut walls = TileLayer::new("walls", 4, 3)?;
//! for x in 0..4 {
//!     walls.set([x, 2], Some(Tile::new(7)));
//! }
//! // One body for the whole floor, as left, top, width and height in cells.
//! assert_eq!(walls.boxes(|tile| set.kind(tile).solid), [[0, 2, 4, 1]]);
//! # Ok::<(), rune_kit_extended_sim::SimError>(())
//! ```

mod layer;
mod shape;
#[cfg(feature = "tiled")]
pub mod tiled;

pub use layer::{MAX_TILES, Tile, TileKind, TileLayer, TileSet};
pub use shape::{BLOBS, blob, edges};
