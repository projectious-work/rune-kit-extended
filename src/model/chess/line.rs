//! The moves of a game as text, cut into lines as a book sets them (`ChessLine`).

use super::board::ChessSide;
use super::game::{ChessGame, ChessResult, Ply};

/// The most moves of both sides in one line, so that a view need not build a long game at once.
const MOVES: usize = 60;

/// A part of a line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChessWord {
    /// The number of a move, and whether Black moves after it, which is written `12…`.
    Number(u32, bool),
    /// The move that leads to a place.
    Move(Ply),
    /// What is said after the move, or about the start.
    Comment(Ply),
    /// What is said before the move of a side line.
    Lead(Ply),
    /// How the game went.
    Result(ChessResult),
}

/// A stretch of moves without a side line in between.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChessLine {
    /// How deep the side line lies; 0 is the game itself.
    pub depth: usize,
    /// What the line holds, in order.
    pub words: Vec<ChessWord>,
}

impl ChessGame {
    /// The moves as lines. A side line stands after the move that it replaces, one step deeper, and the
    /// line goes on below it.
    #[must_use]
    pub fn lines(&self) -> Vec<ChessLine> {
        let mut out = Vec::new();
        let mut open: Vec<(Ply, usize)> = Vec::new();
        let first = self.after(Ply::START).first();
        if !self.comment(Ply::START).is_empty() {
            out.push(ChessLine {
                depth: 0,
                words: vec![ChessWord::Comment(Ply::START)],
            });
        }
        open.extend(first.map(|at| (*at, 0)));
        while let Some((from, depth)) = open.pop() {
            let words = self.stretch(from, depth, &mut open);
            out.push(ChessLine { depth, words });
        }
        let result = ChessWord::Result(self.result());
        match out.last_mut().filter(|line| line.depth == 0) {
            Some(line) => line.words.push(result),
            None => out.push(ChessLine {
                depth: 0,
                words: vec![result],
            }),
        }
        out
    }

    /// The words from a move to the next side line. What comes after goes to `open`, the next last.
    fn stretch(&self, from: Ply, depth: usize, open: &mut Vec<(Ply, usize)>) -> Vec<ChessWord> {
        let mut words = Vec::new();
        let (mut at, mut fresh, mut moves) = (from, true, 0);
        if !self.lead(at).is_empty() {
            words.push(ChessWord::Lead(at));
        }
        while let Some(parent) = self.before(at) {
            let before = self.position(parent);
            let black = before.turn() == ChessSide::Black;
            if fresh || !black {
                words.push(ChessWord::Number(before.number(), black));
            }
            words.push(ChessWord::Move(at));
            fresh = !self.comment(at).is_empty();
            if fresh {
                words.push(ChessWord::Comment(at));
            }
            moves += 1;
            let next = self.after(at).first().copied();
            let line = self.after(parent);
            // Only the line itself is followed by its side lines.
            let sides = if line.first() == Some(&at) {
                &line[1..]
            } else {
                &[]
            };
            let full = moves >= MOVES && black;
            if !sides.is_empty() || full {
                open.extend(next.map(|next| (next, depth)));
                open.extend(sides.iter().rev().map(|side| (*side, depth + 1)));
                break;
            }
            match next {
                Some(next) => at = next,
                None => break,
            }
        }
        words
    }
}
