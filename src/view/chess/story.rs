//! What the stories of chess show.

use rune::{El, col, row};
use rune_kit::Kit;

use super::board::ChessBoard;
use super::moves::Writer;
use super::{ChessDiagram, ChessState};
use crate::model::base::effort::Room;
use crate::model::chess::{ChessGame, ChessLimits, ChessPosition, Ply};
use crate::view::messages::ChessMessages;
use crate::view::tokens::measures;

const GAME: &str =
    "1. e4 e5 2. Nf3 {[%cal Gf3e5] The usual way.} (2. f4 exf4 3. Nf3) 2... Nc6 3. Bb5! a6 *";
const POSITION: &str = "4k3/P7/8/8/8/8/4n3/4K2R w K - 0 1";
const WIDTH: f32 = 280.0;

/// Two diagrams: in color and as a book prints them.
pub(in crate::view) fn story_diagram(kit: &Kit) -> El {
    let position = ChessPosition::parse(POSITION).unwrap_or_default();
    let diagram = |label: &str| ChessDiagram::new(label, &position).width(WIDTH);
    row()
        .gap(measures(kit).space.section)
        .child(col().w(WIDTH).child(diagram("In color").build(kit)))
        .child(
            col().w(WIDTH).child(
                diagram("As printed")
                    .print(true)
                    .caption("White to move")
                    .counts(true)
                    .build(kit),
            ),
        )
}

/// A board after three moves, and those moves with a side line.
pub(in crate::view) fn story_game(kit: &Kit) -> El {
    let games = ChessGame::parse(GAME, &ChessLimits::default()).unwrap_or_default();
    let mut state = ChessState::new("chess", games.into_iter().next().unwrap_or_default());
    let line = state.game().main_line();
    state.go_to(line.get(2).copied().unwrap_or(Ply::START));
    let messages = kit.ext::<ChessMessages>();
    let room = Room::new();
    let lines = state.lines();
    let lines = lines.iter().map(|line| {
        let writer = Writer::new(state.game(), state.at(), kit, false, &messages);
        writer.line::<ChessState>(line, &room, None)
    });
    let lines: Vec<El> = lines.collect();
    let board = ChessBoard::<ChessState>::new(|s| s, |s| s).width(WIDTH);
    row()
        .gap(measures(kit).space.section)
        .child(col().w(WIDTH).child(board.element(&state, kit, false)))
        .child(col().w(WIDTH).children(lines))
        .inert()
}
