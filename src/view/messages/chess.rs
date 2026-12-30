//! The texts of the feature `chess`.

use rune_kit::{Kit, KitExt};

/// Makes [`ChessMessages`] from a table: the description of each text, its field and its English default.
macro_rules! texts {
    ($($(#[$doc:meta])+ $field:ident: $text:literal,)+) => {
        /// The texts of chess boards and games, in English by default. The `Kit` carries them.
        #[derive(Clone, Debug, PartialEq)]
        pub struct ChessMessages {
            $($(#[$doc])+ pub $field: String,)+
        }

        impl Default for ChessMessages {
            fn default() -> ChessMessages {
                ChessMessages {
                    $($field: $text.into(),)+
                }
            }
        }
    };
}

impl KitExt for ChessMessages {
    fn derive(_: &Kit) -> ChessMessages {
        ChessMessages::default()
    }
}

texts! {
    /// The letters of the notation: king, queen, rook, bishop, knight and pawn.
    letters: "KQRBNP",
    /// The king.
    king: "king",
    /// The queen.
    queen: "queen",
    /// A rook.
    rook: "rook",
    /// A bishop.
    bishop: "bishop",
    /// A knight.
    knight: "knight",
    /// A pawn.
    pawn: "pawn",
    /// The side that begins.
    white: "White",
    /// The other side.
    black: "Black",
    /// A piece on its square; knows `{square}`, `{side}` and `{piece}`.
    square_piece: "{square}, {side} {piece}",
    /// A square without a piece; knows `{square}`.
    square_empty: "{square}, empty",
    /// Added to a square that the chosen piece can go to; knows `{square}`.
    square_target: "{square}, possible move",
    /// The pieces of a side; knows `{side}` and `{pieces}`.
    pieces: "{side}: {pieces}.",
    /// A side without pieces.
    no_pieces: "none",
    /// How many pieces White and Black have, as problems state it; knows `{white}` and `{black}`.
    counts: "{white} + {black}",
    /// The name of a board that is played on.
    board: "Chess board",
    /// The name of the list of moves.
    moves: "Moves",
    /// Whose move it is; knows `{side}`.
    to_move: "{side} to move",
    /// The same while the king is attacked.
    to_move_check: "{side} to move, check",
    /// The end by a mate; knows `{side}`, the winner.
    mate: "Checkmate, {side} wins",
    /// The end without a move.
    stalemate: "Stalemate, draw",
    /// A move as it is read out; knows `{piece}`, `{from}` and `{to}`.
    said_move: "{piece} {from} to {to}",
    /// A move that takes a piece; knows the same.
    said_takes: "{piece} {from} takes on {to}",
    /// Castling on the side of the king.
    said_short: "castles kingside",
    /// Castling on the side of the queen.
    said_long: "castles queenside",
    /// Added when a pawn becomes a piece; knows `{move}` and `{piece}`.
    said_becomes: "{move}, becomes {piece}",
    /// The start of the game.
    said_start: "Start of the game",
    /// Said when a piece is chosen; knows `{square}` and `{count}`.
    said_chosen: "{square} chosen, possible moves: {count}",
    /// Said when the rules do not allow a move.
    said_refused: "This move is not possible",
    /// The choice of what a pawn becomes.
    promotion: "The pawn becomes",
    /// The button to the start.
    first: "First position",
    /// The button to the move before.
    previous: "Previous move",
    /// The button to the next move.
    next: "Next move",
    /// The button to the end of the line.
    last: "Last position",
    /// The switch that turns the board.
    flip: "Black at the bottom",
    /// The button that makes the shown side line the main line.
    promote: "Make this the main line",
    /// The button that takes the shown move and all after it away.
    remove: "Delete from here",
    /// The button that takes the last change of this kind back.
    undo: "Undo",
    /// The button that copies the shown position.
    copy_position: "Copy position (FEN)",
    /// The button that copies the game.
    copy_game: "Copy game (PGN)",
    /// What is said when something was copied.
    copied: "Copied",
    /// The name of a game without players.
    game: "Chess game",
    /// The players; knows `{white}` and `{black}`.
    players: "{white} – {black}",
    /// A game without moves.
    no_moves: "No moves yet",
    /// The column of the number of a move in a file.
    column_number: "Move",
    /// The column of the comments in a file.
    column_comment: "Comment",
    /// The column of the position in a file.
    column_position: "Position",
}
