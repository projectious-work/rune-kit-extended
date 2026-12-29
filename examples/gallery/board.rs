//! The page `board`: a Kanban board that the user edits (`kanban-board@v1`). The gallery is the
//! host: it takes each proposed move over, refuses one that would skip the column "Doing" and can
//! undo what it took over.

use rune::{El, Tx, col, row};
use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::patterns::{
    Board, BoardCard, BoardColumn, BoardEvent, BoardProposal, BoardState, CardMove, KanbanBoard,
};

use super::patterns::{button, note};
use super::{Gallery, space};

/// The state of the page.
pub struct Sprint {
    state: BoardState,
    /// The moves that were taken over, for undo.
    done: Vec<CardMove>,
    said: String,
}

fn columns() -> Vec<BoardColumn> {
    vec![
        BoardColumn::new("todo", "To do"),
        BoardColumn::new("doing", "Doing").limit(2),
        BoardColumn::new("done", "Done"),
    ]
}

/// Made-up work of a made-up team.
fn cards() -> Vec<BoardCard> {
    let card = |id: &str, column: &str, title: &str| BoardCard::new(id, column, title);
    vec![
        card("guide", "todo", "Write the user guide")
            .assignee("Noor Hale")
            .due("Friday")
            .labels(["docs"]),
        card("export", "todo", "Export the list as CSV").labels(["feature"]),
        card("login", "todo", "Explain why a sign-in failed").assignee("Theo Brandt"),
        card("search", "doing", "Search by customer number")
            .assignee("Mira Vale")
            .labels(["feature"]),
        card("contrast", "doing", "Raise the contrast of quiet text")
            .assignee("Noor Hale")
            .due("Tuesday"),
        card("backup", "done", "Test the restore of a backup").assignee("Theo Brandt"),
        card("icons", "done", "Replace the old icons").labels(["design"]),
    ]
}

impl Sprint {
    pub fn new() -> Sprint {
        let mut state = BoardState::new("board");
        // The columns and cards are fixed; an error would be one of this file, which the tests
        // of the page would show.
        if let Ok(board) = Board::new(columns(), cards()) {
            state.set_board(board);
        }
        Sprint {
            state,
            done: Vec::new(),
            said: "Move a card by dragging it, with its buttons, or with Enter and the arrows."
                .into(),
        }
    }

    /// The names of a card and of a column of the board.
    fn names(&self, change: &CardMove) -> (String, String) {
        let board = self.state.board();
        let card = board.card(&change.card).map(|c| c.title.clone());
        let column = board.columns().iter().find(|c| c.id == change.to.column);
        (
            card.unwrap_or_default(),
            column.map(|c| c.title.clone()).unwrap_or_default(),
        )
    }

    fn apply(&mut self, change: &CardMove) -> Result<(), ModelError> {
        let board = self.state.board().applied(change)?;
        self.state.set_board(board);
        Ok(())
    }

    /// Answers a proposal: work reaches "Done" only from "Doing".
    fn decide(&mut self, proposal: &BoardProposal) {
        let change = &proposal.change;
        let (card, column) = self.names(change);
        let skips = change.from.column == Id::new("todo") && change.to.column == Id::new("done");
        if skips {
            let reason = "Start it first: a card reaches Done from Doing";
            let _ = self.state.reject(proposal.number, reason);
            self.said = format!("Refused: {card} to {column}");
        } else if self.apply(change).is_ok() {
            let _ = self.state.accept(proposal.number);
            self.done.push(change.clone());
            self.said = format!("Accepted: {card} to {column}");
        } else {
            let _ = self.state.reject(proposal.number, "The board has changed");
            self.said = format!("Refused: {card} to {column}");
        }
    }

    fn undo(&mut self) {
        let Some(change) = self.done.pop() else {
            return;
        };
        let back = change.inverse();
        self.said = if self.apply(&back).is_ok() {
            let (card, column) = self.names(&back);
            format!("Undone: {card} back to {column}")
        } else {
            "The last move cannot be undone any more".into()
        };
    }

    fn event(&mut self, event: &BoardEvent) {
        match event {
            BoardEvent::CurrentChanged(card) => {
                let card = self.state.board().card(card);
                let title = card.map(|c| c.title.clone()).unwrap_or_default();
                self.said = format!("Selected: {title}");
            }
            BoardEvent::Proposed(proposal) => self.decide(proposal),
        }
    }
}

fn reported(s: &mut Gallery, event: BoardEvent, _: &mut Tx) {
    s.board.event(&event);
}

/// The page.
pub fn page(state: &Gallery, k: &Kit) -> El {
    let sprint = &state.board;
    let board = KanbanBoard::new(|g: &Gallery| &g.board.state, |g| &mut g.board.state)
        .editable(true)
        .on_event(reported)
        .build(state, k);
    let mut line = row()
        .self_stretch()
        .gap(space::of(k).related)
        .items_center()
        .flex_wrap()
        .child(
            note(k, "board/said", &sprint.said)
                .w(0.0)
                .grow(1.0)
                .min_w(0.0),
        );
    if !sprint.done.is_empty() {
        line = line.child(button(k, "board-undo", "Undo last move", |g| {
            g.board.undo()
        }));
    }
    col()
        .gap(space::of(k).related)
        .self_stretch()
        .grow(1.0)
        .min_h(0.0)
        .child(line)
        .child(board)
}
