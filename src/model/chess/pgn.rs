//! What reading can go wrong with, its limits, and the writer of PGN.

use super::board::ChessSide;
use super::game::{ChessGame, ChessMark, ChessTint, Ply};
use super::position::ChessPosition;

/// The width of a line of a written game.
const WIDTH: usize = 80;
/// The facts that every written game has, with what stands for an unknown one.
const ROSTER: [(&str, &str); 6] = [
    ("Event", "?"),
    ("Site", "?"),
    ("Date", "????.??.??"),
    ("Round", "?"),
    ("White", "?"),
    ("Black", "?"),
];

/// Why a text cannot be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ChessFault {
    /// A position that is no FEN.
    Position,
    /// A move that the rules do not allow there, or that is no move.
    Move,
    /// A fact that is not written as `[Name "value"]`.
    Tag,
    /// A comment without an end.
    Comment,
    /// A side line without a begin or an end.
    Line,
    /// The text exceeds the limit with this name.
    Limit(&'static str),
}

/// A fault with its place. It holds nothing of the text.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, thiserror::Error)]
#[error("line {line}, column {column}: {fault:?}")]
pub struct ChessError {
    /// What is wrong.
    pub fault: ChessFault,
    /// The line, from 1.
    pub line: usize,
    /// The column, from 1.
    pub column: usize,
}

impl ChessError {
    pub(super) fn new(fault: ChessFault, line: usize, column: usize) -> ChessError {
        ChessError {
            fault,
            line,
            column,
        }
    }
}

/// The most that is read of a text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChessLimits {
    /// Bytes of the text.
    pub bytes: usize,
    /// Games in it.
    pub games: usize,
    /// Moves of all games with their side lines.
    pub moves: usize,
    /// Side lines within each other.
    pub depth: usize,
}

impl Default for ChessLimits {
    fn default() -> ChessLimits {
        ChessLimits {
            bytes: 4_194_304,
            games: 1_000,
            moves: 50_000,
            depth: 32,
        }
    }
}

/// The words of a game, which become lines of a width at the end.
#[derive(Default)]
struct Page {
    words: Vec<String>,
    /// Whether the next word follows without a space.
    tight: bool,
}

impl Page {
    fn word(&mut self, word: &str) {
        match self.words.last_mut().filter(|_| self.tight) {
            Some(last) => last.push_str(word),
            None => self.words.push(word.to_owned()),
        }
        self.tight = false;
    }

    fn comment(&mut self, parts: &[&str]) {
        let words: Vec<String> = parts.iter().flat_map(|part| whole(part)).collect();
        if words.is_empty() {
            return;
        }
        self.word("{");
        self.tight = true;
        for word in &words {
            self.word(word);
        }
        self.tight = true;
        self.word("}");
    }

    fn text(&self) -> String {
        let (mut out, mut line) = (String::new(), 0);
        for word in &self.words {
            let long = word.chars().count();
            if line > 0 && line + 1 + long <= WIDTH {
                out.push(' ');
                line += 1;
            } else if line > 0 {
                out.push('\n');
                line = 0;
            }
            out.push_str(word);
            line += long;
        }
        out
    }
}

/// The words of a comment. A command such as `[%clk 0:05:00]` is one of them, because other programs look
/// for it in one line.
fn whole(part: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for word in part.split_whitespace() {
        match out.last_mut() {
            Some(last)
                if last.rfind("[%") > last.rfind(']') && last.len() + word.len() < WIDTH / 2 =>
            {
                last.push(' ');
                last.push_str(word);
            }
            _ => out.push(word.to_owned()),
        }
    }
    out
}

fn tint(tint: ChessTint) -> char {
    match tint {
        ChessTint::Green => 'G',
        ChessTint::Red => 'R',
        ChessTint::Yellow => 'Y',
        ChessTint::Blue => 'B',
    }
}

/// The marks as the commands that programs for chess share.
fn commands(marks: &[ChessMark]) -> String {
    let (mut squares, mut arrows) = (Vec::new(), Vec::new());
    for mark in marks {
        match mark {
            ChessMark::Square(at, color) => squares.push(format!("{}{at}", tint(*color))),
            ChessMark::Arrow(from, to, color) => {
                arrows.push(format!("{}{from}{to}", tint(*color)));
            }
        }
    }
    let command = |name: &str, list: &[String]| match list {
        [] => String::new(),
        _ => format!("[%{name} {}]", list.join(",")),
    };
    format!("{}{}", command("csl", &squares), command("cal", &arrows))
}

/// What is still to be written.
enum Task {
    /// The line from this move on; a side line leaves out what stands beside it.
    From(Ply),
    /// The end of a side line.
    Close,
}

impl ChessGame {
    /// The game as PGN, with all side lines, comments, signs and marks.
    ///
    /// ```
    /// use rune_kit_extended::model::chess::{ChessGame, ChessLimits};
    /// let games = ChessGame::parse("1.d4 d5 2.c4 {The Queen's Gambit} *", &ChessLimits::default())?;
    /// assert!(games[0].pgn().ends_with("1. d4 d5 2. c4 {The Queen's Gambit} *\n"));
    /// # Ok::<(), rune_kit_extended::model::chess::ChessError>(())
    /// ```
    #[must_use]
    pub fn pgn(&self) -> String {
        let mut out = String::new();
        let mut tag = |name: &str, value: &str| {
            let value = value.replace('\\', "\\\\").replace('"', "\\\"");
            out.push_str(&format!("[{name} \"{value}\"]\n"));
        };
        let own = |name: &str| self.tags.iter().find(|(n, _)| n == name);
        for (name, unknown) in ROSTER {
            tag(name, own(name).map_or(unknown, |(_, value)| value));
        }
        tag("Result", self.result().text());
        let start = self.position(Ply::START);
        if *start != ChessPosition::start() {
            tag("SetUp", "1");
            tag("FEN", &start.fen());
        }
        let known = |name: &str| {
            ["Result", "SetUp", "FEN"].contains(&name) || ROSTER.iter().any(|(n, _)| *n == name)
        };
        for (name, value) in self.tags.iter().filter(|(name, _)| !known(name)) {
            tag(name, value);
        }
        out.push('\n');
        let mut page = Page::default();
        self.said(Ply::START, &mut page);
        self.write_moves(&mut page);
        page.word(self.result().text());
        out.push_str(&page.text());
        out.push('\n');
        out
    }

    fn said(&self, at: Ply, page: &mut Page) {
        let node = self.node(at);
        page.comment(&[&commands(&node.marks), &node.commands, &node.comment]);
    }

    fn write_moves(&self, page: &mut Page) {
        let first = self.after(Ply::START).first();
        let mut open: Vec<Task> = first.map(|at| Task::From(*at)).into_iter().collect();
        while let Some(task) = open.pop() {
            let mut at = match task {
                Task::From(at) => at,
                Task::Close => {
                    page.tight = true;
                    page.word(")");
                    continue;
                }
            };
            let mut fresh = true;
            while let Some(parent) = self.before(at) {
                let line = self.after(parent);
                let is_line = line.first() == Some(&at);
                if !is_line && fresh {
                    page.word("(");
                    page.tight = true;
                    page.comment(&[self.lead(at)]);
                }
                let before = self.position(parent);
                match before.turn() {
                    ChessSide::White => page.word(&format!("{}.", before.number())),
                    ChessSide::Black if fresh => page.word(&format!("{}...", before.number())),
                    ChessSide::Black => {}
                }
                page.word(self.san(at));
                for sign in self.signs(at) {
                    page.word(&format!("${sign}"));
                }
                self.said(at, page);
                let node = self.node(at);
                fresh =
                    !(node.marks.is_empty() && node.commands.is_empty() && node.comment.is_empty());
                let next = self.after(at).first().copied();
                if is_line && line.len() > 1 {
                    open.extend(next.map(Task::From));
                    for side in line[1..].iter().rev() {
                        open.push(Task::Close);
                        open.push(Task::From(*side));
                    }
                    break;
                }
                match next {
                    Some(next) => at = next,
                    None => break,
                }
            }
        }
    }
}
