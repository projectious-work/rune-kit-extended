//! `KanbanBoard`: cards in columns, which the user moves by pointer, keys or buttons
//! (`kanban-board`). The host owns the columns and cards and answers each proposed move.

#[cfg(feature = "export")]
mod export;
mod input;
mod lane_input;
mod lane_view;
mod lines;
mod model;
mod parts;
mod state;
mod view;

pub use model::{Board, BoardCard, BoardColumn, BoardLane, CardMove, Place};
#[cfg(feature = "stories")]
pub(in crate::view) use parts::story_board;
pub use state::{BoardEvent, BoardProposal, BoardState};
pub use view::KanbanBoard;
