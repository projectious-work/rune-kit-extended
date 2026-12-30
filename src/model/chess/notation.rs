//! Moves as standard algebraic notation (SAN), such as `Nbd7`, `exd8=Q+` and `O-O`.

use super::board::{ChessKind, ChessMove, Square};
use super::position::{ChessEnd, ChessPosition};

/// The figures of the notation, in the order of [`ChessKind::ALL`]: those of White, then of Black.
const FIGURES: [[char; 6]; 2] = [
    ['♔', '♕', '♖', '♗', '♘', '♙'],
    ['♚', '♛', '♜', '♝', '♞', '♟'],
];
/// The most letters of a move that is read.
const LETTERS: usize = 16;

impl ChessPosition {
    /// A move that the rules allow here, in standard notation with English letters.
    ///
    /// ```
    /// use rune_kit_extended::model::chess::ChessPosition;
    /// let start = ChessPosition::start();
    /// let mv = start.read_san("Nf3").ok_or("no move")?;
    /// assert_eq!(start.san(&mv), "Nf3");
    /// # Ok::<(), &str>(())
    /// ```
    #[must_use]
    pub fn san(&self, mv: &ChessMove) -> String {
        let Some(piece) = self.piece(mv.from) else {
            return String::new();
        };
        let mut out = String::new();
        let captures = self.captures(mv);
        let way = mv.to.file() as i8 - mv.from.file() as i8;
        if piece.kind == ChessKind::King && way.abs() == 2 {
            out.push_str(if way > 0 { "O-O" } else { "O-O-O" });
        } else {
            let from = mv.from.to_string();
            if piece.kind != ChessKind::Pawn {
                out.push(piece.kind.letter());
                out.push_str(self.origin(mv, &from));
            } else if captures {
                out.push_str(&from[..1]);
            }
            if captures {
                out.push('x');
            }
            out.push_str(&mv.to.to_string());
            if let Some(kind) = mv.promotion {
                out.push('=');
                out.push(kind.letter());
            }
        }
        let next = self.after(mv);
        if next.check().is_some() {
            let mate = matches!(next.end(), Some(ChessEnd::Checkmate(_)));
            out.push(if mate { '#' } else { '+' });
        }
        out
    }

    /// The part of the square's name that tells the piece from others of its kind that can go there.
    fn origin<'a>(&self, mv: &ChessMove, from: &'a str) -> &'a str {
        let kind = self.piece(mv.from).map(|p| p.kind);
        let (mut others, mut file, mut rank) = (false, false, false);
        for (square, piece) in self.pieces() {
            if square == mv.from || Some(piece.kind) != kind {
                continue;
            }
            self.reach(square, &mut |other| {
                if other.to == mv.to && self.is_safe(&other) {
                    others = true;
                    file = file || square.file() == mv.from.file();
                    rank = rank || square.rank() == mv.from.rank();
                }
            });
        }
        match (others, file, rank) {
            (false, _, _) => "",
            (true, false, _) => &from[..1],
            (true, true, false) => &from[1..],
            (true, true, true) => from,
        }
    }

    /// Reads a move in standard notation. It may name more of its origin than it has to, leave out
    /// `x`, `=`, `+` and `#`, and have figures for letters. `None` stands for a text that is no move here
    /// or that fits several.
    #[must_use]
    pub fn read_san(&self, text: &str) -> Option<ChessMove> {
        let text = text.trim_end_matches(['+', '#', '!', '?']);
        if text.len() > LETTERS * 4 {
            return None;
        }
        let mut signs: Vec<char> = text.chars().map(plain).collect();
        if signs.len() > LETTERS {
            return None;
        }
        let castles: String = signs.iter().collect();
        let castles = match castles.replace('0', "O").as_str() {
            "O-O" => Some(6),
            "O-O-O" => Some(2),
            _ => None,
        };
        signs.retain(|c| !matches!(c, 'x' | ':' | '=' | '-' | '(' | ')'));
        let kind = match signs.first().copied().and_then(ChessKind::of) {
            Some(kind) => {
                signs.remove(0);
                kind
            }
            None => ChessKind::Pawn,
        };
        let promotion = signs.last().copied().and_then(ChessKind::of);
        if promotion.is_some() {
            signs.pop();
        }
        let (from, to) = match castles {
            Some(_) => (&[][..], None),
            None => {
                let (from, to) = signs.split_at(signs.len().checked_sub(2)?);
                let to: String = to.iter().collect();
                (from, Some(Square::named(&to)?))
            }
        };
        let fits = |square: Square| match from {
            [] => true,
            [one] => square.to_string().contains(*one),
            [file, rank] => square.to_string().chars().eq([*file, *rank]),
            _ => false,
        };
        let mut found = Vec::new();
        for (square, piece) in self.pieces() {
            let castling = castles.is_some();
            let wanted = if castling { ChessKind::King } else { kind };
            if piece.kind != wanted || !fits(square) {
                continue;
            }
            self.reach(square, &mut |mv| {
                let jumps =
                    piece.kind == ChessKind::King && square.file().abs_diff(mv.to.file()) == 2;
                let arrives = match castles {
                    Some(file) => jumps && mv.to.file() == file,
                    None => Some(mv.to) == to && mv.promotion == promotion,
                };
                if arrives && self.is_safe(&mv) {
                    found.push(mv);
                }
            });
        }
        match found.as_slice() {
            [mv] => Some(*mv),
            _ => None,
        }
    }
}

/// A figure as its letter.
fn plain(sign: char) -> char {
    let kinds = FIGURES
        .iter()
        .flat_map(|figures| figures.iter().zip(ChessKind::ALL));
    let mut found = kinds.filter(|(figure, _)| **figure == sign);
    found.next().map_or(sign, |(_, kind)| kind.letter())
}
