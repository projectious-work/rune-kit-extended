//! What helps to write games and positions: what can stand at the caret, how the parts are written, and
//! where a mistake is (`notation-source`).

use super::board::{ChessKind, ChessMove, ChessSide};
use super::game::{ChessGame, ChessMark, Ply};
use super::pgn::{ChessError, ChessFault, ChessLimits};
use super::position::ChessPosition;
use super::reader;
use crate::model::base::aid::{Aid, Entry, Say, at_place, hints};
use crate::model::base::{SourceHint, SourceMistake, SourceOption};

const TAGS: [Entry; 7] = [
    ("[White \"…\"]", "who plays White", "[White \"‸\"]\n"),
    ("[Black \"…\"]", "who plays Black", "[Black \"‸\"]\n"),
    ("[Event \"…\"]", "the tournament", "[Event \"‸\"]\n"),
    ("[Site \"…\"]", "the place", "[Site \"‸\"]\n"),
    (
        "[Date \"…\"]",
        "the day, such as 2026.12.31",
        "[Date \"‸\"]\n",
    ),
    ("[Result \"…\"]", "how it ended", "[Result \"‸\"]\n"),
    ("[FEN \"…\"]", "a position to begin with", "[FEN \"‸\"]\n"),
];
const BEHIND: [Entry; 9] = [
    ("{ … }", "a comment", "{‸}"),
    ("( … )", "a side line instead of this move", "(‸)"),
    ("!", "a good move", "$1"),
    ("?", "a mistake", "$2"),
    ("!!", "a brilliant move", "$3"),
    ("??", "a blunder", "$4"),
    ("1-0", "White has won", "1-0"),
    ("0-1", "Black has won", "0-1"),
    ("1/2-1/2", "a draw", "1/2-1/2"),
];
const MARKS: [Entry; 2] = [
    ("[%csl Gd4]", "colors a square: G, R, Y or B", "[%csl G‸]"),
    ("[%cal Gd2d4]", "an arrow: G, R, Y or B", "[%cal G‸]"),
];
const TINTS: [Entry; 4] = [
    ("G", "green", "G"),
    ("R", "red", "R"),
    ("Y", "yellow", "Y"),
    ("B", "blue", "B"),
];
const PIECES: [Entry; 12] = [
    ("K", "white king", "K"),
    ("Q", "white queen", "Q"),
    ("R", "white rook", "R"),
    ("B", "white bishop", "B"),
    ("N", "white knight", "N"),
    ("P", "white pawn", "P"),
    ("k", "black king", "k"),
    ("q", "black queen", "q"),
    ("r", "black rook", "r"),
    ("b", "black bishop", "b"),
    ("n", "black knight", "n"),
    ("p", "black pawn", "p"),
];

/// A move in words that stay the same in each language: the piece is said by the details of the list.
fn means(position: &ChessPosition, mv: &ChessMove) -> &'static str {
    let takes = position.captures(mv);
    match (position.piece(mv.from).map(|p| p.kind), takes) {
        (Some(ChessKind::King), false) => "the king moves",
        (Some(ChessKind::King), true) => "the king takes",
        (Some(ChessKind::Queen), false) => "the queen moves",
        (Some(ChessKind::Queen), true) => "the queen takes",
        (Some(ChessKind::Rook), false) => "a rook moves",
        (Some(ChessKind::Rook), true) => "a rook takes",
        (Some(ChessKind::Bishop), false) => "a bishop moves",
        (Some(ChessKind::Bishop), true) => "a bishop takes",
        (Some(ChessKind::Knight), false) => "a knight moves",
        (Some(ChessKind::Knight), true) => "a knight takes",
        (_, false) => "a pawn moves",
        (_, true) => "a pawn takes",
    }
}

/// The options within the marks of a comment; `true` if the caret is in one.
fn marks(aid: &mut Aid<'_>) -> bool {
    let Some((_, open)) = aid.before.rsplit_once("[%") else {
        return false;
    };
    if open.contains([']', '}']) {
        return false;
    }
    let Some((_, own)) = open.split_once(' ') else {
        return true;
    };
    let own = own.rsplit(',').next().unwrap_or_default().trim_start();
    let here = aid.here();
    if own.is_empty() {
        aid.all(&here, &TINTS);
    }
    true
}

/// Whether the king and both rooks of a side stand where they begin; `rank` counts from the top.
fn can_castle(board: &str, rank: usize, king: char) -> bool {
    let rank = board.split('/').nth(rank).unwrap_or_default();
    let squares: Vec<char> = rank
        .chars()
        .flat_map(|c| {
            let empty = c.to_digit(10).map_or(0, |n| n as usize);
            std::iter::repeat_n(if empty > 0 { ' ' } else { c }, empty.max(1))
        })
        .collect();
    let rook = if king == 'K' { 'R' } else { 'r' };
    squares.get(4) == Some(&king) && [0, 7].map(|at| squares.get(at)) == [Some(&rook); 2]
}

impl ChessGame {
    /// The place of the first game of a text whose move stands before the byte `caret`: what a user who
    /// writes there wants to see. `None` if the text before it cannot be read.
    pub fn place_at(text: &str, caret: usize, limits: &ChessLimits) -> Option<Ply> {
        let before = text.get(..caret)?;
        let open = reader::before(before, limits)?;
        (open.number == 0).then_some(open.at)
    }

    /// What can stand at the byte `caret` of a text in PGN, which may have mistakes behind it: the moves
    /// that the rules allow there, comments, side lines and facts. `say` gives the details in the language
    /// of the user, such as [`NotationMessages::say`](crate::view::messages::NotationMessages::say).
    pub fn suggest(text: &str, caret: usize, say: Say<'_>) -> Vec<SourceOption> {
        let Some(mut aid) = Aid::at(text, caret, say) else {
            return Vec::new();
        };
        let here = aid.here();
        let typed = aid.word(|c| c.is_alphanumeric() || matches!(c, '-' | '+' | '#' | '='));
        let opens = aid.before.rfind('{');
        if opens > aid.before.rfind('}') {
            if !marks(&mut aid) {
                aid.all(&here, &MARKS);
            }
            return aid.done();
        }
        let line = aid.line();
        // Behind a semicolon the rest of the line is a comment, unless the sign is part of one in braces.
        let own = line.rfind('}').map_or(line, |at| &line[at..]);
        if own.contains(';') || line.starts_with('[') && !line.contains(']') {
            return Vec::new();
        }
        let limits = ChessLimits::default();
        let Some(open) = reader::before(&aid.before[..typed.start], &limits) else {
            return aid.done();
        };
        let position = open.game.position(open.at);
        let white = position.turn() == ChessSide::White;
        let number = position.number();
        // A number is not needed again if it stands there.
        let last = aid.before[..typed.start].trim_end();
        let numbered = last.ends_with('.');
        for mv in position.moves() {
            let san = position.san(&mv);
            let gap =
                if numbered || last.len() < typed.start || last.is_empty() || last.ends_with('(') {
                    ""
                } else {
                    " "
                };
            let lead = if white && !numbered {
                format!("{number}. ")
            } else {
                String::new()
            };
            aid.add(
                &typed,
                &san,
                means(position, &mv),
                &format!("{gap}{lead}{san} "),
            );
        }
        if open.game.after(Ply::START).is_empty() && line.trim().is_empty() {
            let free = TAGS.iter().filter(|(label, ..)| {
                let name = label.trim_start_matches('[').split(' ').next();
                name.is_none_or(|name| !text.contains(&format!("[{name} ")))
            });
            let free: Vec<Entry> = free.copied().collect();
            aid.all(&here, &free);
            aid.add(&here, "{ … }", "a comment", "{‸}");
        } else if open.at != Ply::START && typed.is_empty() {
            aid.all_apart(&here, &BEHIND);
        }
        aid.done()
    }

    /// How a text in PGN is written, for the help beside it.
    pub fn hints(say: Say<'_>) -> Vec<SourceHint> {
        const LINES: [(&str, &str); 8] = [
            (
                "1. e4 e5 2. Nf3",
                "moves: K, Q, R, B, N for the pieces, none for a pawn",
            ),
            ("exd5", "a move that takes"),
            ("O-O", "castles; O-O-O on the other side"),
            (
                "{Both bishops look at f7.}",
                "a comment to the move before it",
            ),
            ("(2. d4 exd4)", "a side line instead of the move before it"),
            ("{[%cal Gc4f7][%csl Rf7]}", "an arrow and a colored square"),
            ("[White \"Paul Morphy\"]", "a fact, above the moves"),
            ("1-0", "the end: also 0-1, 1/2-1/2, or * for open"),
        ];
        hints(&LINES, say)
    }
}

impl ChessPosition {
    /// Reads a position with its marks from a text: a FEN, and behind it marks as games have them, such as
    /// `[%csl Rf7][%cal Gc4f7]`, also in lines of their own.
    ///
    /// # Errors
    ///
    /// Those of [`ChessPosition::parse`], with the line and column in this text; a mark that cannot be read
    /// is a [`ChessFault::Comment`].
    pub fn read(text: &str) -> Result<(ChessPosition, Vec<ChessMark>), ChessError> {
        let split = text.find("[%").unwrap_or(text.len());
        let (fen, commands) = text.split_at(split);
        let place = |fault: ChessFault, at: usize| {
            let before = &text[..text.floor_char_boundary(at)];
            let line = before.rfind('\n').map_or(0, |n| n + 1);
            let lines = before.matches('\n').count() + 1;
            ChessError::new(fault, lines, before[line..].chars().count() + 1)
        };
        let position = ChessPosition::parse(fen).map_err(|error| {
            // The reader counts all of it as one line.
            let at = fen.char_indices().nth(error.column - 1);
            place(error.fault, at.map_or(fen.trim_end().len(), |(at, _)| at))
        })?;
        let mut marks = Vec::new();
        let mut at = split;
        let mut rest = commands;
        while !rest.trim_start().is_empty() {
            at += rest.len() - rest.trim_start().len();
            rest = rest.trim_start();
            let wrong = || place(ChessFault::Comment, at);
            let (command, after) = rest
                .strip_prefix("[%")
                .and_then(|r| r.split_once(']'))
                .ok_or_else(wrong)?;
            let (name, list) = command.split_once(' ').ok_or_else(wrong)?;
            if !matches!(name, "csl" | "cal") || marks.len() > 200 {
                return Err(wrong());
            }
            for one in list.split(',') {
                marks.push(reader::mark(one).ok_or_else(wrong)?);
            }
            at += rest.len() - after.len();
            rest = after;
        }
        Ok((position, marks))
    }

    /// What can stand at the byte `caret` of a text for [`ChessPosition::read`], as
    /// [`ChessGame::suggest`] says it for games.
    pub fn suggest(text: &str, caret: usize, say: Say<'_>) -> Vec<SourceOption> {
        const SIDES: [Entry; 2] = [("w", "White moves", "w "), ("b", "Black moves", "b ")];
        const RIGHTS: [Entry; 4] = [
            ("-", "nobody can castle", "- "),
            ("KQkq", "both can castle on both sides", "KQkq "),
            ("KQ", "only White can castle", "KQ "),
            ("kq", "only Black can castle", "kq "),
        ];
        let Some(mut aid) = Aid::at(text, caret, say) else {
            return Vec::new();
        };
        if aid.before.contains("[%") {
            if !marks(&mut aid) {
                let here = aid.here();
                aid.all(&here, &MARKS);
            }
            return aid.done();
        }
        let here = aid.here();
        let fields = aid.before.split_whitespace().count();
        let begins = aid.before.is_empty() || aid.before.ends_with(char::is_whitespace);
        match (fields, begins) {
            (0 | 1, false) | (0, true) => {
                let board = aid.before.trim();
                let rank = board.rsplit('/').next().unwrap_or_default();
                let filled: u32 = rank.chars().map(|c| c.to_digit(10).unwrap_or(1)).sum();
                let ranks = board.matches('/').count();
                if board.is_empty() {
                    let start = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR";
                    aid.add(
                        &here,
                        "rnbqkbnr/…",
                        "the start of a game",
                        &format!("{start} "),
                    );
                }
                if filled >= 8 && ranks < 7 {
                    aid.add(&here, "/", "the next rank", "/");
                } else if filled < 8 {
                    aid.all(&here, &PIECES);
                    let free = (8 - filled).to_string();
                    aid.add(
                        &here,
                        &free,
                        "empty squares up to the end of the rank",
                        &free,
                    );
                } else {
                    aid.all_apart(&here, &SIDES);
                }
            }
            (1, true) => aid.all(&here, &SIDES),
            (2, true) => {
                let board = aid.before.split_whitespace().next().unwrap_or_default();
                let [white, black] = [can_castle(board, 7, 'K'), can_castle(board, 0, 'k')];
                let free = RIGHTS.iter().filter(|(label, ..)| {
                    (white || !label.contains('K')) && (black || !label.contains('k'))
                });
                let free: Vec<Entry> = free.copied().collect();
                aid.all(&here, &free);
            }
            (3, true) => aid.add(&here, "-", "no pawn can be taken in passing", "- "),
            (4 | 5, true) => {
                let number = if fields == 4 { "0" } else { "1" };
                let words = if fields == 4 {
                    "half moves since a pawn moved or a piece was taken"
                } else {
                    "the number of the move"
                };
                aid.add(&here, number, words, &format!("{number} "));
            }
            _ => {}
        }
        if fields > 0 && begins {
            aid.all(&here, &MARKS);
        }
        aid.done()
    }

    /// How a text for [`ChessPosition::read`] is written, for the help beside it.
    pub fn hints(say: Say<'_>) -> Vec<SourceHint> {
        const LINES: [(&str, &str); 7] = [
            (
                "4k3/8/8/8/8/8/4P3/4K3 w - - 0 1",
                "a position in FEN, from rank 8 down to rank 1",
            ),
            (
                "KQRBNP kqrbnp",
                "White's pieces in capitals, Black's in small letters",
            ),
            ("4P3", "4 empty squares, a pawn, 3 empty squares"),
            (
                "w KQkq -",
                "who moves, who can castle, and a pawn that can be taken in passing",
            ),
            (
                "0 1",
                "half moves without a capture, and the number of the move",
            ),
            (
                "[%cal Gc4f7,Bc5f2]",
                "arrows in green and blue; R is red, Y yellow",
            ),
            ("[%csl Rf7]", "a colored square"),
        ];
        hints(&LINES, say)
    }
}

impl ChessError {
    /// The error in words, with the bytes of `text` that it is about. `say` gives the words in the
    /// language of the user.
    pub fn mistake(&self, text: &str, say: Say<'_>) -> SourceMistake {
        let words = match self.fault {
            ChessFault::Position => {
                "This is no position in FEN: 8 ranks with 8 squares each, then who moves."
            }
            ChessFault::Move => "The rules do not allow this move here.",
            ChessFault::Tag => "Write a fact as: [Name \"value\"]",
            ChessFault::Comment => "Nothing closes this comment or mark, or it cannot be read.",
            ChessFault::Line => "A side line begins behind a move and ends with a bracket.",
            ChessFault::Limit(_) => "This is too long.",
        };
        SourceMistake::new(at_place(text, self.line, self.column), say(words))
    }
}
