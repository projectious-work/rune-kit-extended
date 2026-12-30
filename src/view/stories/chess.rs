//! The stories of chess (`chess-diagrams`). They are pictures and take no input.

use super::{Story, page};
use crate::view::chess::{story_diagram, story_game};

pub(super) fn stories() -> Vec<Story> {
    vec![
        Story {
            id: "chess.diagram.looks",
            component: "ChessDiagram",
            variant: "looks",
            states: &["in color", "as printed", "caption", "number of pieces"],
            feature: "chess",
            fixture: "fixed values",
            seed: 0,
            controls: &[],
            expected: &[("figure", "In color"), ("figure", "As printed")],
            build: |kit| page(kit, story_diagram(kit)),
        },
        Story {
            id: "chess.game.moves",
            component: "ChessView",
            variant: "moves",
            states: &["last move", "arrow", "current move", "side line", "comment"],
            feature: "chess",
            fixture: "fixed values",
            seed: 0,
            controls: &[],
            expected: &[("grid", "Chess board")],
            build: |kit| page(kit, story_game(kit)),
        },
    ]
}
