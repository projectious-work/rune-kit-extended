//! The reader of PGN. It goes through the text once and keeps its open side lines in a list, so that no
//! text makes it call itself.

use super::board::Square;
use super::game::{ChessGame, ChessMark, ChessResult, ChessTint, Ply};
use super::pgn::{ChessError, ChessFault, ChessLimits};
use super::position::ChessPosition;

/// Signs that some programs write behind a move, with their numbers.
const SIGNS: [(&str, u8); 6] = [
    ("!", 1),
    ("?", 2),
    ("!!", 3),
    ("??", 4),
    ("!?", 5),
    ("?!", 6),
];

/// The game that is being read.
struct Open {
    game: ChessGame,
    /// Where the next move is played.
    at: Ply,
    /// The places to which the open side lines go back.
    back: Vec<Ply>,
    /// What was said before the first move of a side line.
    lead: String,
    /// Whether a side line has just begun.
    begins: bool,
    /// Whether anything but facts was read.
    moves: bool,
}

impl Open {
    fn new() -> Open {
        Open {
            game: ChessGame::default(),
            at: Ply::START,
            back: Vec::new(),
            lead: String::new(),
            begins: false,
            moves: false,
        }
    }
}

struct Reader<'a> {
    text: &'a str,
    at: usize,
    limits: &'a ChessLimits,
    /// Moves of all games so far.
    moves: usize,
    games: Vec<ChessGame>,
}

impl ChessGame {
    /// Reads all games of a PGN text. Moves are checked by the rules; signs, comments, side lines and the
    /// marks `%csl` and `%cal` are kept.
    pub fn parse(text: &str, limits: &ChessLimits) -> Result<Vec<ChessGame>, ChessError> {
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        if text.len() > limits.bytes {
            return Err(ChessError::new(ChessFault::Limit("bytes"), 1, 1));
        }
        let mut reader = Reader {
            text,
            at: 0,
            limits,
            moves: 0,
            games: Vec::new(),
        };
        match reader.read() {
            Ok(()) => Ok(reader.games),
            Err((fault, at)) => {
                let before = text.get(..at).unwrap_or(text);
                let line = before.matches('\n').count() + 1;
                let start = before.rfind('\n').map_or(0, |n| n + 1);
                let column = before[start..].chars().count() + 1;
                Err(ChessError::new(fault, line, column))
            }
        }
    }
}

type Read<T> = Result<T, (ChessFault, usize)>;

impl<'a> Reader<'a> {
    fn rest(&self) -> &'a str {
        &self.text[self.at..]
    }

    /// The text while `keep` holds, which is passed over.
    fn take(&mut self, keep: impl Fn(char) -> bool) -> &'a str {
        let rest = self.rest();
        let end = rest.find(|c| !keep(c)).unwrap_or(rest.len());
        self.at += end;
        &rest[..end]
    }

    fn read(&mut self) -> Read<()> {
        let mut open = Open::new();
        let mut any = false;
        loop {
            self.take(char::is_whitespace);
            let Some(sign) = self.rest().chars().next() else {
                break;
            };
            let from = self.at;
            let starts_line = from == 0 || self.text[..from].ends_with('\n');
            match sign {
                '%' if starts_line => {
                    self.take(|c| c != '\n');
                    continue;
                }
                '[' => {
                    if open.moves {
                        self.close(&mut open, from)?;
                    }
                    self.tag(&mut open)?;
                }
                '{' | ';' => {
                    let said = self.comment(sign)?;
                    comment(&mut open, said);
                    open.moves = true;
                }
                '(' => {
                    self.at += 1;
                    let parent = open.game.before(open.at).filter(|_| !open.begins);
                    let parent = parent.ok_or((ChessFault::Line, from))?;
                    if open.back.len() >= self.limits.depth {
                        return Err((ChessFault::Limit("depth"), from));
                    }
                    open.back.push(open.at);
                    open.at = parent;
                    open.begins = true;
                }
                ')' => {
                    self.at += 1;
                    let back = open.back.pop().filter(|_| !open.begins);
                    open.at = back.ok_or((ChessFault::Line, from))?;
                }
                _ => {
                    if self.word(&mut open, sign)? {
                        any = false;
                        continue;
                    }
                    open.moves = true;
                }
            }
            any = true;
        }
        if any {
            let end = self.text.len();
            self.close(&mut open, end)?;
        }
        Ok(())
    }

    /// Ends the game that is being read.
    fn close(&mut self, open: &mut Open, at: usize) -> Read<()> {
        if !open.back.is_empty() {
            return Err((ChessFault::Line, at));
        }
        if self.games.len() >= self.limits.games {
            return Err((ChessFault::Limit("games"), at));
        }
        let done = std::mem::replace(open, Open::new());
        self.games.push(done.game);
        Ok(())
    }

    /// `[Name "value"]`.
    fn tag(&mut self, open: &mut Open) -> Read<()> {
        let from = self.at;
        let fault = (ChessFault::Tag, from);
        self.at += 1;
        self.take(char::is_whitespace);
        let name = self.take(|c| c.is_ascii_alphanumeric() || c == '_');
        self.take(char::is_whitespace);
        let quoted = self.rest().strip_prefix('"').ok_or(fault)?;
        self.at += 1;
        let start = self.at;
        let (mut value, mut escaped, mut end) = (String::new(), false, None);
        for (at, c) in quoted.char_indices() {
            match c {
                '\n' => break,
                '\\' if !escaped => {
                    escaped = true;
                    continue;
                }
                '"' if !escaped => {
                    end = Some(at + 1);
                    break;
                }
                _ => value.push(c),
            }
            escaped = false;
        }
        self.at += end.ok_or(fault)?;
        self.take(char::is_whitespace);
        if name.is_empty() || !self.rest().starts_with(']') {
            return Err(fault);
        }
        self.at += 1;
        match name {
            "FEN" => {
                let position = ChessPosition::parse(&value);
                open.game.nodes[0].position =
                    position.map_err(|_| (ChessFault::Position, start))?;
            }
            "Result" => open.game.result = ChessResult::of(&value).unwrap_or_default(),
            "SetUp" => {}
            _ => open.game.set_tag(name, value),
        }
        Ok(())
    }

    fn comment(&mut self, sign: char) -> Read<&'a str> {
        let from = self.at;
        self.at += 1;
        if sign == ';' {
            return Ok(self.take(|c| c != '\n'));
        }
        let said = self.take(|c| c != '}');
        if self.rest().is_empty() {
            return Err((ChessFault::Comment, from));
        }
        self.at += 1;
        Ok(said)
    }

    /// A number, a sign, a move or the result. Says whether it ended the game.
    fn word(&mut self, open: &mut Open, first: char) -> Read<bool> {
        let from = self.at;
        if first == '$' {
            self.at += 1;
            let number = self.take(|c| c.is_ascii_digit()).parse::<u8>();
            let number = number.map_err(|_| (ChessFault::Move, from))?;
            sign(open, number);
            return Ok(false);
        }
        if first == '.' || first == '…' {
            self.take(|c| c == '.' || c == '…');
            return Ok(false);
        }
        if matches!(first, '!' | '?') {
            let signs = self.take(|c| matches!(c, '!' | '?'));
            let found = SIGNS.iter().find(|(text, _)| *text == signs);
            sign(open, found.ok_or((ChessFault::Move, from))?.1);
            return Ok(false);
        }
        let word = self.take(|c| {
            !c.is_whitespace()
                && !matches!(c, '.' | '…' | '!' | '?' | '$' | '{' | '}' | ';' | '[')
                && !matches!(c, ']' | '(' | ')')
        });
        if !word.is_empty() && word.bytes().all(|b| b.is_ascii_digit()) {
            return Ok(false);
        }
        if let Some(result) = ChessResult::of(word) {
            open.game.result = result;
            open.moves = true;
            self.close(open, from)?;
            return Ok(true);
        }
        // A pawn taken in passing may be told so.
        if word == "e" && self.rest().starts_with(".p.") {
            self.at += 3;
            return Ok(false);
        }
        let mv = open.game.position(open.at).read_san(word);
        let mv = mv.ok_or((ChessFault::Move, from))?;
        self.moves += 1;
        if self.moves > self.limits.moves {
            return Err((ChessFault::Limit("moves"), from));
        }
        let known = open.game.after(open.at).iter().copied();
        let known = known
            .into_iter()
            .find(|n| open.game.move_at(*n) == Some(mv));
        open.at = known.unwrap_or_else(|| open.game.append(open.at, mv));
        open.game.node_mut(open.at).lead = std::mem::take(&mut open.lead);
        open.begins = false;
        Ok(false)
    }
}

fn sign(open: &mut Open, number: u8) {
    if number > 0 && !open.begins {
        open.game.node_mut(open.at).signs.push(number);
    }
}

fn join(to: &mut String, said: &str) {
    for word in said.split_whitespace() {
        if !to.is_empty() {
            to.push(' ');
        }
        to.push_str(word);
    }
}

/// Keeps what a comment says and draws.
fn comment(open: &mut Open, said: &str) {
    let mut rest = said;
    let mut plain = String::new();
    let node = open.game.node_mut(open.at);
    while let Some((before, command)) = rest.split_once("[%") {
        plain.push_str(before);
        let Some((command, after)) = command.split_once(']') else {
            rest = command;
            break;
        };
        rest = after;
        let (name, list) = command.split_once(' ').unwrap_or((command, ""));
        if matches!(name, "csl" | "cal") {
            node.marks.extend(list.split(',').filter_map(mark));
        } else {
            join(&mut node.commands, &format!("[%{command}]"));
        }
    }
    plain.push_str(rest);
    let to = if open.begins {
        &mut open.lead
    } else {
        &mut node.comment
    };
    join(to, &plain);
}

/// `Gd4` or `Gd2d4`.
fn mark(text: &str) -> Option<ChessMark> {
    let text = text.trim();
    let tint = match text.chars().next()? {
        'G' => ChessTint::Green,
        'R' => ChessTint::Red,
        'Y' => ChessTint::Yellow,
        'B' => ChessTint::Blue,
        _ => return None,
    };
    let from = Square::named(text.get(1..3)?)?;
    match text.get(3..)? {
        "" => Some(ChessMark::Square(from, tint)),
        to => Some(ChessMark::Arrow(from, Square::named(to)?, tint)),
    }
}
