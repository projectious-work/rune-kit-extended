//! `KanbanBoard`: cards in columns, which the user moves by pointer, keys or buttons
//! (`kanban-board`). The host owns the columns and cards and answers each proposed move.

mod input;
mod model;
mod parts;
mod state;
mod view;

pub use model::{Board, BoardCard, BoardColumn, CardMove, Place};
#[cfg(feature = "stories")]
pub(in crate::view) use parts::story_board;
pub use state::{BoardEvent, BoardProposal, BoardState};
pub use view::KanbanBoard;
