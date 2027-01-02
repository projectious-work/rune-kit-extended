//! Module `view.chess` (`chess-diagrams`): diagrams of positions, a board to play on, the moves of a game as
//! a book sets them, and all of it together as a view of a game.
//!
//! The pieces are drawings of this library, so no font has to have them. The host keeps a
//! [`ChessState`]; [`ChessDiagram`] needs none.

mod board;
mod diagram;
#[cfg(feature = "file-export")]
mod export;
mod link;
mod moves;
mod pieces;
mod spoken;
mod state;
#[cfg(feature = "stories")]
mod story;
mod view;

pub use board::ChessBoard;
pub use diagram::ChessDiagram;
pub use moves::ChessMoves;
pub use state::{ChessEvent, ChessState};
pub use view::ChessView;

#[cfg(feature = "stories")]
pub(in crate::view) use story::{story_diagram, story_game};
