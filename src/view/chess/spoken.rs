//! What positions and moves are called in words.

use rune_kit::Kit;

use crate::model::base::effort::Room;
use crate::model::chess::{
    ChessEnd, ChessGame, ChessKind, ChessPiece, ChessPosition, ChessSide, Ply, Square,
};
use crate::view::messages::{ChessMessages, fill};

pub(super) fn side(messages: &ChessMessages, side: ChessSide) -> &str {
    match side {
        ChessSide::White => &messages.white,
        ChessSide::Black => &messages.black,
    }
}

pub(super) fn kind(messages: &ChessMessages, kind: ChessKind) -> &str {
    match kind {
        ChessKind::King => &messages.king,
        ChessKind::Queen => &messages.queen,
        ChessKind::Rook => &messages.rook,
        ChessKind::Bishop => &messages.bishop,
        ChessKind::Knight => &messages.knight,
        ChessKind::Pawn => &messages.pawn,
    }
}

/// The letter of a kind in the language of the texts.
pub(super) fn letter(messages: &ChessMessages, kind: ChessKind) -> char {
    let own = messages.letters.chars().nth(kind as usize);
    own.unwrap_or_else(|| kind.letter())
}

pub(super) fn square(
    messages: &ChessMessages,
    at: Square,
    piece: Option<ChessPiece>,
    target: bool,
) -> String {
    let name = at.to_string();
    match piece {
        Some(piece) => {
            let words = [
                ("square", name.as_str()),
                ("side", side(messages, piece.side)),
                ("piece", kind(messages, piece.kind)),
            ];
            let said = fill(&messages.square_piece, &words);
            if target {
                fill(&messages.square_target, &[("square", &said)])
            } else {
                said
            }
        }
        None if target => fill(&messages.square_target, &[("square", &name)]),
        None => fill(&messages.square_empty, &[("square", &name)]),
    }
}

/// All pieces of a position, for those who do not see the board.
pub(super) fn pieces(messages: &ChessMessages, position: &ChessPosition) -> String {
    let of = |owner: ChessSide| {
        let mut own: Vec<(ChessKind, Square)> = position
            .pieces()
            .filter(|(_, piece)| piece.side == owner)
            .map(|(square, piece)| (piece.kind, square))
            .collect();
        own.sort_unstable();
        let own = own
            .iter()
            .map(|(k, at)| format!("{} {at}", kind(messages, *k)));
        let own: Vec<String> = own.collect();
        let list = if own.is_empty() {
            messages.no_pieces.clone()
        } else {
            own.join(", ")
        };
        let words = [("side", side(messages, owner)), ("pieces", &list)];
        fill(&messages.pieces, &words)
    };
    format!("{} {}", of(ChessSide::White), of(ChessSide::Black))
}

/// Whose move it is, or how the game ended.
pub(super) fn state(messages: &ChessMessages, position: &ChessPosition) -> String {
    let (template, who) = match position.end() {
        Some(ChessEnd::Checkmate(winner)) => (&messages.mate, winner),
        Some(ChessEnd::Stalemate) => return messages.stalemate.clone(),
        None if position.check().is_some() => (&messages.to_move_check, position.turn()),
        None => (&messages.to_move, position.turn()),
    };
    fill(template, &[("side", side(messages, who))])
}

/// A move and what it leads to, as it is read out.
pub(super) fn said(messages: &ChessMessages, game: &ChessGame, at: Ply) -> String {
    let position = game.position(at);
    let after = state(messages, position);
    let before = game.before(at).map(|before| game.position(before));
    let (Some(mv), Some(before)) = (game.move_at(at), before) else {
        return format!("{}. {after}", messages.said_start);
    };
    let piece = before.piece(mv.from).map(|p| p.kind);
    let name = piece.map_or("", |k| kind(messages, k));
    let way = mv.to.file() as i8 - mv.from.file() as i8;
    let castles = piece == Some(ChessKind::King) && way.abs() == 2;
    let moved = if castles {
        let long = if way > 0 {
            &messages.said_short
        } else {
            &messages.said_long
        };
        format!("{} {long}", side(messages, before.turn()))
    } else {
        let template = if before.captures(&mv) {
            &messages.said_takes
        } else {
            &messages.said_move
        };
        let (from, to) = (mv.from.to_string(), mv.to.to_string());
        fill(template, &[("piece", name), ("from", &from), ("to", &to)])
    };
    let moved = match mv.promotion {
        Some(k) => fill(
            &messages.said_becomes,
            &[("move", &moved), ("piece", kind(messages, k))],
        ),
        None => moved,
    };
    format!("{moved}. {after}")
}

/// The names of the players, or that of any game.
pub(super) fn title(kit: &Kit, game: &ChessGame) -> String {
    let messages = kit.ext::<ChessMessages>();
    match (game.tag("White"), game.tag("Black")) {
        (None, None) => messages.game.clone(),
        (white, black) => fill(
            &messages.players,
            &[
                ("white", white.unwrap_or(&messages.white)),
                ("black", black.unwrap_or(&messages.black)),
            ],
        ),
    }
}

/// Where and when the game was played, as far as that is known.
pub(super) fn event(room: &Room, game: &ChessGame) -> Option<String> {
    let known = |name| game.tag(name).map(str::to_owned);
    let year = game.tag("Date").and_then(|date| date.get(..4));
    let year = year.filter(|y| y.bytes().all(|b| b.is_ascii_digit()));
    let parts = [known("Event"), known("Site"), year.map(str::to_owned)];
    let parts: Vec<String> = parts.into_iter().flatten().collect();
    (!parts.is_empty()).then(|| room.text(parts.join(", ")))
}
