//! Module `model.chess` (`chess-diagrams`): positions with the rules of chess, moves in standard notation,
//! games with their side lines, and the readers and writers of FEN and PGN.
//!
//! Everything is made here; nothing is fetched or guessed, and no engine rates a position.

mod aid;
mod board;
mod game;
mod line;
mod notation;
mod pgn;
mod position;
mod reader;
#[cfg(test)]
mod tests;

pub use board::{ChessKind, ChessMove, ChessPiece, ChessSide, Square};
pub use game::{ChessGame, ChessMark, ChessResult, ChessTint, Ply};
pub use line::{ChessLine, ChessWord};
pub use pgn::{ChessError, ChessFault, ChessLimits};
pub use position::{ChessEnd, ChessPosition};
