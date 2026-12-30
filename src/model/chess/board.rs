//! Squares, pieces and moves.

use std::fmt;

/// One of the two players.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ChessSide {
    /// The side that begins.
    White,
    /// The other side.
    Black,
}

impl ChessSide {
    /// The opponent.
    #[must_use]
    pub fn other(self) -> ChessSide {
        match self {
            ChessSide::White => ChessSide::Black,
            ChessSide::Black => ChessSide::White,
        }
    }

    /// The way its pawns go, in ranks.
    pub(super) fn ahead(self) -> i8 {
        match self {
            ChessSide::White => 1,
            ChessSide::Black => -1,
        }
    }

    /// The rank of its pieces at the start.
    pub(super) fn home(self) -> u8 {
        match self {
            ChessSide::White => 0,
            ChessSide::Black => 7,
        }
    }
}

/// What a piece is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ChessKind {
    /// The king.
    King,
    /// The queen.
    Queen,
    /// A rook.
    Rook,
    /// A bishop.
    Bishop,
    /// A knight.
    Knight,
    /// A pawn.
    Pawn,
}

impl ChessKind {
    /// All kinds, the king first.
    pub const ALL: [ChessKind; 6] = [
        ChessKind::King,
        ChessKind::Queen,
        ChessKind::Rook,
        ChessKind::Bishop,
        ChessKind::Knight,
        ChessKind::Pawn,
    ];
    /// What a pawn can become, in the order in which it is offered.
    pub const PROMOTIONS: [ChessKind; 4] = [
        ChessKind::Queen,
        ChessKind::Rook,
        ChessKind::Bishop,
        ChessKind::Knight,
    ];

    /// The English letter of the notation, which FEN and PGN use in every language.
    #[must_use]
    pub fn letter(self) -> char {
        match self {
            ChessKind::King => 'K',
            ChessKind::Queen => 'Q',
            ChessKind::Rook => 'R',
            ChessKind::Bishop => 'B',
            ChessKind::Knight => 'N',
            ChessKind::Pawn => 'P',
        }
    }

    /// The kind with this capital letter.
    pub(super) fn of(letter: char) -> Option<ChessKind> {
        ChessKind::ALL.into_iter().find(|k| k.letter() == letter)
    }
}

/// A piece of one side.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ChessPiece {
    /// Whose it is.
    pub side: ChessSide,
    /// What it is.
    pub kind: ChessKind,
}

/// One of the 64 squares, such as `e4`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Square(u8);

impl Square {
    /// The square of a file and a rank, each from 0 to 7.
    #[must_use]
    pub fn new(file: u8, rank: u8) -> Option<Square> {
        (file < 8 && rank < 8).then(|| Square(rank * 8 + file))
    }

    /// The square with this name in small letters.
    ///
    /// ```
    /// use rune_kit_extended::model::chess::Square;
    /// assert_eq!(Square::named("e4").map(|s| (s.file(), s.rank())), Some((4, 3)));
    /// assert_eq!(Square::named("i9"), None);
    /// ```
    #[must_use]
    pub fn named(name: &str) -> Option<Square> {
        let &[file, rank] = name.as_bytes() else {
            return None;
        };
        Square::new(file.checked_sub(b'a')?, rank.checked_sub(b'1')?)
    }

    /// The file, 0 for the one called a.
    #[must_use]
    pub fn file(self) -> u8 {
        self.0 % 8
    }

    /// The rank, 0 for the one called 1.
    #[must_use]
    pub fn rank(self) -> u8 {
        self.0 / 8
    }

    /// Whether the square is light. The one called a1 is dark.
    #[must_use]
    pub fn is_light(self) -> bool {
        (self.file() + self.rank()) % 2 == 1
    }

    /// All squares, from a1 along the ranks to h8.
    pub fn all() -> impl Iterator<Item = Square> {
        (0..64).map(Square)
    }

    pub(super) fn at(self) -> usize {
        usize::from(self.0)
    }

    /// The square some files and ranks away, unless that is off the board.
    #[must_use]
    pub fn away(self, files: i8, ranks: i8) -> Option<Square> {
        let file = self.file().checked_add_signed(files)?;
        Square::new(file, self.rank().checked_add_signed(ranks)?)
    }
}

impl fmt::Display for Square {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let file = char::from(b'a' + self.file());
        write!(f, "{file}{}", self.rank() + 1)
    }
}

impl fmt::Debug for Square {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

/// A move: from where to where, and what a pawn becomes on the last rank. Castling is the move of the
/// king by two squares.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ChessMove {
    /// Where the piece stands.
    pub from: Square,
    /// Where it goes.
    pub to: Square,
    /// What a pawn becomes.
    pub promotion: Option<ChessKind>,
}

impl ChessMove {
    /// A move without promotion.
    #[must_use]
    pub fn new(from: Square, to: Square) -> ChessMove {
        ChessMove {
            from,
            to,
            promotion: None,
        }
    }
}
