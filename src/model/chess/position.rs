//! `ChessPosition`: what stands where, who moves, and which moves the rules allow.

use std::fmt::Write as _;

use super::board::{ChessKind, ChessMove, ChessPiece, ChessSide, Square};
use super::pgn::{ChessError, ChessFault};

/// The start of every game.
const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
/// The most letters of a FEN; the longest that means something has fewer than 100.
const FEN: usize = 256;
/// The highest number of a move or of moves without a capture that is kept.
const NUMBER: u32 = 100_000;

const STRAIGHT: [[i8; 2]; 4] = [[1, 0], [-1, 0], [0, 1], [0, -1]];
const DIAGONAL: [[i8; 2]; 4] = [[1, 1], [1, -1], [-1, 1], [-1, -1]];
const JUMPS: [[i8; 2]; 8] = [
    [1, 2],
    [2, 1],
    [2, -1],
    [1, -2],
    [-1, -2],
    [-2, -1],
    [-2, 1],
    [-1, 2],
];

/// How a game ends on the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ChessEnd {
    /// The king of the side to move is attacked and nothing helps. Holds the winner.
    Checkmate(ChessSide),
    /// The side to move has no move and is not attacked.
    Stalemate,
}

/// A position. It need not come from a game: a diagram may show any pieces, also without kings.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ChessPosition {
    board: [Option<ChessPiece>; 64],
    turn: ChessSide,
    /// Whether White, then Black, may still castle on the side of the king and of the queen.
    castling: [[bool; 2]; 2],
    /// The square that a pawn has just passed.
    passed: Option<Square>,
    /// Half moves since the last capture or move of a pawn.
    quiet: u32,
    /// The number of the move, which counts up after Black.
    number: u32,
}

impl Default for ChessPosition {
    fn default() -> ChessPosition {
        ChessPosition::start()
    }
}

impl ChessPosition {
    /// The start of a game.
    #[must_use]
    pub fn start() -> ChessPosition {
        ChessPosition::parse(START).unwrap_or_else(|_| ChessPosition::empty())
    }

    /// A board without pieces, White to move.
    #[must_use]
    pub fn empty() -> ChessPosition {
        ChessPosition {
            board: [None; 64],
            turn: ChessSide::White,
            castling: [[false; 2]; 2],
            passed: None,
            quiet: 0,
            number: 1,
        }
    }

    /// Reads a FEN. The board alone is enough; what is missing is White to move, no castling and move 1.
    /// A right to castle without king and rook in their places, and a passed square without its pawn, are
    /// left out.
    ///
    /// ```
    /// use rune_kit_extended::model::chess::ChessPosition;
    /// let ending = ChessPosition::parse("4k3/8/8/8/8/8/4P3/4K3")?;
    /// assert_eq!(ending.fen(), "4k3/8/8/8/8/8/4P3/4K3 w - - 0 1");
    /// # Ok::<(), rune_kit_extended::model::chess::ChessError>(())
    /// ```
    pub fn parse(fen: &str) -> Result<ChessPosition, ChessError> {
        if fen.len() > FEN {
            return Err(ChessError::new(ChessFault::Limit("fen"), 1, 1));
        }
        let mut fields = fen.split_ascii_whitespace();
        // The column of a field, whose text is a part of `fen`.
        let column = |field: &str| {
            let at = (field.as_ptr() as usize).saturating_sub(fen.as_ptr() as usize);
            fen.get(..at).map_or(1, |before| before.chars().count() + 1)
        };
        let fault = |field: &str| ChessError::new(ChessFault::Position, 1, column(field));
        let board = fields.next().unwrap_or_default();
        let mut out = ChessPosition::empty();
        out.board = squares(board)
            .map_err(|at| ChessError::new(ChessFault::Position, 1, column(board) + at))?;
        if let Some(turn) = fields.next() {
            out.turn = match turn {
                "w" => ChessSide::White,
                "b" => ChessSide::Black,
                _ => return Err(fault(turn)),
            };
        }
        if let Some(rights) = fields.next().filter(|f| *f != "-") {
            for letter in rights.chars() {
                match letter {
                    'K' => out.castling[0][0] = true,
                    'Q' => out.castling[0][1] = true,
                    'k' => out.castling[1][0] = true,
                    'q' => out.castling[1][1] = true,
                    _ => return Err(fault(rights)),
                }
            }
            out.keep_rights();
        }
        if let Some(name) = fields.next().filter(|f| *f != "-") {
            let square = Square::named(name).ok_or_else(|| fault(name))?;
            out.passed = Some(square).filter(|s| out.was_passed(*s));
        }
        for number in [&mut out.quiet, &mut out.number] {
            if let Some(field) = fields.next() {
                let read = field.parse::<u32>().map_err(|_| fault(field))?;
                *number = read.min(NUMBER);
            }
        }
        out.number = out.number.max(1);
        match fields.next() {
            Some(more) => Err(fault(more)),
            None => Ok(out),
        }
    }

    /// The position as FEN.
    #[must_use]
    pub fn fen(&self) -> String {
        let mut out = String::new();
        for rank in (0..8).rev() {
            let mut gap = 0;
            for file in 0..8 {
                match self.board[rank * 8 + file] {
                    Some(piece) => {
                        if gap > 0 {
                            let _ = write!(out, "{gap}");
                            gap = 0;
                        }
                        let letter = piece.kind.letter();
                        out.push(match piece.side {
                            ChessSide::White => letter,
                            ChessSide::Black => letter.to_ascii_lowercase(),
                        });
                    }
                    None => gap += 1,
                }
            }
            if gap > 0 {
                let _ = write!(out, "{gap}");
            }
            if rank > 0 {
                out.push('/');
            }
        }
        out.push_str(match self.turn {
            ChessSide::White => " w ",
            ChessSide::Black => " b ",
        });
        let rights = self.castling.as_flattened().iter().zip("KQkq".chars());
        let rights: String = rights.filter(|(on, _)| **on).map(|(_, c)| c).collect();
        out.push_str(if rights.is_empty() { "-" } else { &rights });
        match self.passed {
            Some(square) => {
                let _ = write!(out, " {square}");
            }
            None => out.push_str(" -"),
        }
        let _ = write!(out, " {} {}", self.quiet, self.number);
        out
    }

    /// What stands on a square.
    #[must_use]
    pub fn piece(&self, square: Square) -> Option<ChessPiece> {
        self.board[square.at()]
    }

    /// All pieces with their squares.
    pub fn pieces(&self) -> impl Iterator<Item = (Square, ChessPiece)> + '_ {
        Square::all().filter_map(|s| Some((s, self.piece(s)?)))
    }

    /// Whose move it is.
    #[must_use]
    pub fn turn(&self) -> ChessSide {
        self.turn
    }

    /// The number of the move that comes.
    #[must_use]
    pub fn number(&self) -> u32 {
        self.number
    }

    /// How many pieces a side has, as problems state it.
    #[must_use]
    pub fn count(&self, side: ChessSide) -> usize {
        self.board
            .iter()
            .flatten()
            .filter(|p| p.side == side)
            .count()
    }

    /// The attacked king of the side to move.
    #[must_use]
    pub fn check(&self) -> Option<Square> {
        self.attacked_king(self.turn)
    }

    /// How the game ends here, if it does.
    #[must_use]
    pub fn end(&self) -> Option<ChessEnd> {
        let can_move = self.pieces().any(|(from, _)| {
            let mut found = false;
            self.reach(from, &mut |mv| found = found || self.is_safe(&mv));
            found
        });
        // A side without pieces has not lost; its diagram only shows none.
        if can_move || self.count(self.turn) == 0 {
            None
        } else if self.check().is_some() {
            Some(ChessEnd::Checkmate(self.turn.other()))
        } else {
            Some(ChessEnd::Stalemate)
        }
    }

    /// The moves that the rules allow for the piece on a square.
    #[must_use]
    pub fn moves_from(&self, from: Square) -> Vec<ChessMove> {
        let mut out = Vec::new();
        self.reach(from, &mut |mv| {
            if self.is_safe(&mv) {
                out.push(mv);
            }
        });
        out
    }

    /// All moves that the rules allow.
    #[must_use]
    pub fn moves(&self) -> Vec<ChessMove> {
        Square::all().flat_map(|s| self.moves_from(s)).collect()
    }

    /// The position after a move, or `None` if the rules do not allow it.
    #[must_use]
    pub fn play(&self, mv: &ChessMove) -> Option<ChessPosition> {
        self.moves_from(mv.from)
            .contains(mv)
            .then(|| self.after(mv))
    }

    /// Whether a move takes a piece.
    #[must_use]
    pub fn captures(&self, mv: &ChessMove) -> bool {
        self.piece(mv.to).is_some() || self.takes_in_passing(mv)
    }

    fn takes_in_passing(&self, mv: &ChessMove) -> bool {
        let pawn = self
            .piece(mv.from)
            .is_some_and(|p| p.kind == ChessKind::Pawn);
        pawn && self.passed == Some(mv.to) && mv.from.file() != mv.to.file()
    }

    /// Leaves only the rights whose king and rook stand in their places.
    fn keep_rights(&mut self) {
        for (rights, side) in self
            .castling
            .iter_mut()
            .zip([ChessSide::White, ChessSide::Black])
        {
            let row = usize::from(side.home()) * 8;
            let holds =
                |file: usize, kind| self.board[row + file] == Some(ChessPiece { side, kind });
            for (right, rook) in rights.iter_mut().zip([7, 0]) {
                *right = *right && holds(4, ChessKind::King) && holds(rook, ChessKind::Rook);
            }
        }
    }

    /// Whether a pawn of the opponent can just have passed this square.
    fn was_passed(&self, square: Square) -> bool {
        let side = self.turn.other();
        let pawn = ChessPiece {
            side,
            kind: ChessKind::Pawn,
        };
        let stands = |by| square.away(0, by).map(|s| self.piece(s));
        square.rank() == side.home().abs_diff(2)
            && self.piece(square).is_none()
            && stands(side.ahead()) == Some(Some(pawn))
            && stands(-side.ahead()) == Some(None)
    }

    /// Whether a side attacks a square.
    #[must_use]
    pub fn attacks(&self, by: ChessSide, square: Square) -> bool {
        let is = |at: Option<Square>, kinds: &[ChessKind]| {
            at.and_then(|s| self.piece(s))
                .is_some_and(|p| p.side == by && kinds.contains(&p.kind))
        };
        let runs = |ways: [[i8; 2]; 4], kind| {
            ways.into_iter().any(|[x, y]| {
                let mut at = square.away(x, y);
                if is(at, &[ChessKind::King]) {
                    return true;
                }
                while let Some(empty) = at.filter(|s| self.piece(*s).is_none()) {
                    at = empty.away(x, y);
                }
                is(at, &[kind, ChessKind::Queen])
            })
        };
        let pawn = |file| is(square.away(file, -by.ahead()), &[ChessKind::Pawn]);
        pawn(1)
            || pawn(-1)
            || JUMPS
                .into_iter()
                .any(|[x, y]| is(square.away(x, y), &[ChessKind::Knight]))
            || runs(STRAIGHT, ChessKind::Rook)
            || runs(DIAGONAL, ChessKind::Bishop)
    }

    fn attacked_king(&self, side: ChessSide) -> Option<Square> {
        let king = ChessPiece {
            side,
            kind: ChessKind::King,
        };
        self.pieces()
            .find(|&(square, piece)| piece == king && self.attacks(side.other(), square))
            .map(|(square, _)| square)
    }

    /// Whether a move leaves the own king safe.
    pub(super) fn is_safe(&self, mv: &ChessMove) -> bool {
        self.after(mv).attacked_king(self.turn).is_none()
    }

    /// The moves of a piece by its own way of moving, also those that leave the king attacked.
    pub(super) fn reach(&self, from: Square, found: &mut dyn FnMut(ChessMove)) {
        let Some(piece) = self.piece(from).filter(|p| p.side == self.turn) else {
            return;
        };
        let free = |to: Square| self.piece(to).is_none_or(|p| p.side != self.turn);
        let mut run = |ways: &[[i8; 2]], far: bool| {
            for [x, y] in ways {
                let mut at = from.away(*x, *y);
                while let Some(to) = at.filter(|to| free(*to)) {
                    found(ChessMove::new(from, to));
                    at = to.away(*x, *y).filter(|_| far && self.piece(to).is_none());
                }
            }
        };
        match piece.kind {
            ChessKind::Rook => run(&STRAIGHT, true),
            ChessKind::Bishop => run(&DIAGONAL, true),
            ChessKind::Queen => {
                run(&STRAIGHT, true);
                run(&DIAGONAL, true);
            }
            ChessKind::Knight => run(&JUMPS, false),
            ChessKind::King => {
                run(&STRAIGHT, false);
                run(&DIAGONAL, false);
                self.castle(from, found);
            }
            ChessKind::Pawn => self.pawn(from, found),
        }
    }

    fn pawn(&self, from: Square, found: &mut dyn FnMut(ChessMove)) {
        let side = self.turn;
        let mut go = |to: Square| {
            if to.rank() == side.other().home() {
                for kind in ChessKind::PROMOTIONS {
                    found(ChessMove {
                        promotion: Some(kind),
                        ..ChessMove::new(from, to)
                    });
                }
            } else {
                found(ChessMove::new(from, to));
            }
        };
        let empty = |s: &Square| self.piece(*s).is_none();
        if let Some(one) = from.away(0, side.ahead()).filter(empty) {
            go(one);
            let first = from.rank() == side.home().abs_diff(1);
            if let Some(two) = one.away(0, side.ahead()).filter(|s| first && empty(s)) {
                go(two);
            }
        }
        for file in [-1, 1] {
            if let Some(to) = from.away(file, side.ahead())
                && (self.piece(to).is_some_and(|p| p.side != side) || self.passed == Some(to))
            {
                go(to);
            }
        }
    }

    fn castle(&self, from: Square, found: &mut dyn FnMut(ChessMove)) {
        let side = self.turn;
        let rights = self.castling[usize::from(side == ChessSide::Black)];
        if !rights[0] && !rights[1] || self.attacks(side.other(), from) {
            return;
        }
        let empty = |files: &[u8]| {
            let mut squares = files.iter().map(|f| Square::new(*f, side.home()));
            squares.all(|s| s.is_some_and(|s| self.piece(s).is_none()))
        };
        for (right, between, way) in [(rights[0], &[5u8, 6][..], 1i8), (rights[1], &[1, 2, 3], -1)]
        {
            let passes = from.away(way, 0);
            if right
                && empty(between)
                && passes.is_some_and(|s| !self.attacks(side.other(), s))
                && let Some(to) = from.away(2 * way, 0)
            {
                found(ChessMove::new(from, to));
            }
        }
    }

    /// The position after a move that [`Self::reach`] gave.
    pub(super) fn after(&self, mv: &ChessMove) -> ChessPosition {
        let mut out = self.clone();
        let Some(piece) = self.piece(mv.from) else {
            return out;
        };
        let pawn = piece.kind == ChessKind::Pawn;
        if self.takes_in_passing(mv)
            && let Some(taken) = Square::new(mv.to.file(), mv.from.rank())
        {
            out.board[taken.at()] = None;
        }
        out.board[mv.from.at()] = None;
        out.board[mv.to.at()] = Some(ChessPiece {
            kind: mv.promotion.unwrap_or(piece.kind),
            ..piece
        });
        // The king goes by two only when it castles; the rook jumps over it.
        if piece.kind == ChessKind::King && mv.from.file().abs_diff(mv.to.file()) == 2 {
            let row = usize::from(mv.from.rank()) * 8;
            let short = mv.to.file() > mv.from.file();
            let (corner, beside) = if short { (7, 5) } else { (0, 3) };
            out.board[row + beside] = out.board[row + corner].take();
        }
        out.keep_rights();
        let far = pawn && mv.from.rank().abs_diff(mv.to.rank()) == 2;
        out.passed = mv.from.away(0, piece.side.ahead()).filter(|_| far);
        let resets = pawn || self.captures(mv);
        out.quiet = if resets {
            0
        } else {
            self.quiet.saturating_add(1)
        };
        if self.turn == ChessSide::Black {
            out.number = self.number.saturating_add(1);
        }
        out.turn = self.turn.other();
        out
    }
}

/// The squares of the first field of a FEN, or the place of what is wrong.
fn squares(field: &str) -> Result<[Option<ChessPiece>; 64], usize> {
    let mut board = [None; 64];
    let (mut file, mut rank) = (0u8, 7u8);
    for (at, letter) in field.chars().enumerate() {
        match letter {
            '/' if file == 8 && rank > 0 => (file, rank) = (0, rank - 1),
            '1'..='8' if file + (letter as u8 - b'0') <= 8 => file += letter as u8 - b'0',
            _ => {
                let kind = ChessKind::of(letter.to_ascii_uppercase()).ok_or(at)?;
                let side = if letter.is_ascii_uppercase() {
                    ChessSide::White
                } else {
                    ChessSide::Black
                };
                let square = Square::new(file, rank).ok_or(at)?;
                board[square.at()] = Some(ChessPiece { side, kind });
                file += 1;
            }
        }
    }
    if (file, rank) == (8, 0) {
        Ok(board)
    } else {
        Err(field.chars().count())
    }
}
