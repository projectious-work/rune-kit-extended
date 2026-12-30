//! `ChessGame`: the moves of a game with side lines, comments and marks.

use super::board::{ChessMove, ChessSide, Square};
use super::pgn::ChessLimits;
use super::position::{ChessEnd, ChessPosition};

/// The color of a mark. Its meaning is the author's; the four are those that PGN knows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ChessTint {
    /// Green, the usual one.
    #[default]
    Green,
    /// Red.
    Red,
    /// Yellow.
    Yellow,
    /// Blue.
    Blue,
}

/// Something drawn on the board to explain a position.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ChessMark {
    /// A square in a color.
    Square(Square, ChessTint),
    /// An arrow from one square to another.
    Arrow(Square, Square, ChessTint),
}

/// How a game went.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ChessResult {
    /// One side won.
    Won(ChessSide),
    /// A draw.
    Drawn,
    /// Not finished, or not known.
    #[default]
    Open,
}

impl ChessResult {
    /// The result as PGN writes it.
    #[must_use]
    pub fn text(self) -> &'static str {
        match self {
            ChessResult::Won(ChessSide::White) => "1-0",
            ChessResult::Won(ChessSide::Black) => "0-1",
            ChessResult::Drawn => "1/2-1/2",
            ChessResult::Open => "*",
        }
    }

    pub(super) fn of(text: &str) -> Option<ChessResult> {
        [
            ChessResult::Won(ChessSide::White),
            ChessResult::Won(ChessSide::Black),
            ChessResult::Drawn,
            ChessResult::Open,
        ]
        .into_iter()
        .find(|r| r.text() == text)
    }
}

/// A place in a game: the start, or the move that leads there.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Ply(pub(super) usize);

impl Ply {
    /// The start of the game, before the first move.
    pub const START: Ply = Ply(0);
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Node {
    pub(super) parent: Option<Ply>,
    /// What follows: the line itself first, then its side lines.
    pub(super) next: Vec<Ply>,
    pub(super) mv: Option<ChessMove>,
    pub(super) san: String,
    pub(super) position: ChessPosition,
    /// What is said before the move, where a side line begins.
    pub(super) lead: String,
    pub(super) comment: String,
    /// The numbers of the signs behind the move, such as 1 for `!`.
    pub(super) signs: Vec<u8>,
    pub(super) marks: Vec<ChessMark>,
    /// Commands of a comment that are kept as they were, such as those for the clock.
    pub(super) commands: String,
}

impl Node {
    fn new(parent: Option<Ply>, position: ChessPosition) -> Node {
        Node {
            parent,
            next: Vec::new(),
            mv: None,
            san: String::new(),
            position,
            lead: String::new(),
            comment: String::new(),
            signs: Vec::new(),
            marks: Vec::new(),
            commands: String::new(),
        }
    }
}

/// Adds words to a text, with single spaces.
pub(super) fn join(to: &mut String, said: &str) {
    for word in said.split_whitespace() {
        if !to.is_empty() {
            to.push(' ');
        }
        to.push_str(word);
    }
}

/// A game: facts about it, its moves with side lines, and its result. Only moves that the rules allow
/// come into it.
///
/// ```
/// use rune_kit_extended::model::chess::{ChessGame, ChessLimits};
/// let games = ChessGame::parse("1. e4 e5 (1... c5 2. Nf3) 2. Nf3 *", &ChessLimits::default())?;
/// assert_eq!(games[0].main_line().len(), 3);
/// # Ok::<(), rune_kit_extended::model::chess::ChessError>(())
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct ChessGame {
    pub(super) tags: Vec<(String, String)>,
    /// The start and the moves. What [`Self::remove`] took away stays here, but nothing leads to it.
    pub(super) nodes: Vec<Node>,
    pub(super) result: ChessResult,
    /// Counts the changes.
    version: u64,
}

impl Default for ChessGame {
    fn default() -> ChessGame {
        ChessGame::new(ChessPosition::start())
    }
}

impl ChessGame {
    /// A game without moves that begins with a position.
    #[must_use]
    pub fn new(start: ChessPosition) -> ChessGame {
        ChessGame {
            tags: Vec::new(),
            nodes: vec![Node::new(None, start)],
            result: ChessResult::Open,
            version: 0,
        }
    }

    pub(super) fn node(&self, at: Ply) -> &Node {
        self.nodes.get(at.0).unwrap_or(&self.nodes[0])
    }

    pub(super) fn node_mut(&mut self, at: Ply) -> &mut Node {
        let at = if at.0 < self.nodes.len() { at.0 } else { 0 };
        &mut self.nodes[at]
    }

    /// Whether a place still belongs to the game.
    #[must_use]
    pub fn contains(&self, at: Ply) -> bool {
        let mut at = at;
        while let Some(node) = self.nodes.get(at.0) {
            match node.parent {
                None => return at == Ply::START,
                Some(parent) if self.node(parent).next.contains(&at) => at = parent,
                Some(_) => return false,
            }
        }
        false
    }

    /// The facts about the game in their order, such as `White` and the name of that player.
    #[must_use]
    pub fn tags(&self) -> &[(String, String)] {
        &self.tags
    }

    /// The value of a fact, unless it is missing, empty or `?`.
    #[must_use]
    pub fn tag(&self, name: &str) -> Option<&str> {
        let found = self.tags.iter().find(|(n, _)| n == name)?;
        Some(found.1.as_str()).filter(|v| !v.is_empty() && *v != "?")
    }

    /// Sets a fact. A name takes letters, digits and `_`; other signs are left out.
    pub fn set_tag(&mut self, name: &str, value: impl Into<String>) {
        let name: String = name
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        let value = value.into().replace(char::is_control, " ");
        match self.tags.iter_mut().find(|(n, _)| *n == name) {
            Some(tag) => tag.1 = value,
            None if name.is_empty() => {}
            None => self.tags.push((name, value)),
        }
        self.version += 1;
    }

    /// How the game went, as its author says. A mate on the board does not change it.
    #[must_use]
    pub fn result(&self) -> ChessResult {
        self.result
    }

    /// Sets how the game went.
    pub fn set_result(&mut self, result: ChessResult) {
        self.result = result;
        self.version += 1;
    }

    /// Counts the changes, so that a view knows when to draw again.
    #[must_use]
    pub fn version(&self) -> u64 {
        self.version
    }

    /// The position at a place.
    #[must_use]
    pub fn position(&self, at: Ply) -> &ChessPosition {
        &self.node(at).position
    }

    /// The move that leads to a place; the start has none.
    #[must_use]
    pub fn move_at(&self, at: Ply) -> Option<ChessMove> {
        self.node(at).mv
    }

    /// The same in standard notation with English letters.
    #[must_use]
    pub fn san(&self, at: Ply) -> &str {
        &self.node(at).san
    }

    /// What is said about a move, or about the start.
    #[must_use]
    pub fn comment(&self, at: Ply) -> &str {
        &self.node(at).comment
    }

    /// Sets it. `}` ends a comment in PGN, so it becomes `)`.
    pub fn set_comment(&mut self, at: Ply, comment: &str) {
        self.node_mut(at).comment = comment.replace('}', ")").replace("[%", "[ %");
        self.version += 1;
    }

    /// What is said before a move that begins a side line.
    #[must_use]
    pub fn lead(&self, at: Ply) -> &str {
        &self.node(at).lead
    }

    /// The numbers of the signs behind a move, by the table of PGN: 1 is `!`, 2 is `?`.
    #[must_use]
    pub fn signs(&self, at: Ply) -> &[u8] {
        &self.node(at).signs
    }

    /// Sets them.
    pub fn set_signs(&mut self, at: Ply, signs: Vec<u8>) {
        self.node_mut(at).signs = signs;
        self.version += 1;
    }

    /// What is drawn on the board at a place.
    #[must_use]
    pub fn marks(&self, at: Ply) -> &[ChessMark] {
        &self.node(at).marks
    }

    /// Sets it.
    pub fn set_marks(&mut self, at: Ply, marks: Vec<ChessMark>) {
        self.node_mut(at).marks = marks;
        self.version += 1;
    }

    /// The place before a move.
    #[must_use]
    pub fn before(&self, at: Ply) -> Option<Ply> {
        self.node(at).parent
    }

    /// What follows on a place: the line itself first, then its side lines.
    #[must_use]
    pub fn after(&self, at: Ply) -> &[Ply] {
        &self.node(at).next
    }

    /// The last place of the line that goes on from here.
    #[must_use]
    pub fn last(&self, from: Ply) -> Ply {
        let mut at = from;
        while let Some(next) = self.after(at).first() {
            at = *next;
        }
        at
    }

    /// The moves of the game without side lines.
    #[must_use]
    pub fn main_line(&self) -> Vec<Ply> {
        let first = |at: &Ply| self.after(*at).first().copied();
        std::iter::successors(first(&Ply::START), first).collect()
    }

    /// Whether a place lies on that line.
    #[must_use]
    pub fn is_main(&self, at: Ply) -> bool {
        let mut at = at;
        while let Some(parent) = self.before(at) {
            if self.after(parent).first() != Some(&at) {
                return false;
            }
            at = parent;
        }
        true
    }

    /// Plays a move at a place. A move that is there already is found again; another one begins a side
    /// line. `None` stands for a move that the rules do not allow, and for a game with the most moves
    /// that [`ChessLimits`] allows by default. Moves that were taken out count too.
    pub fn play(&mut self, at: Ply, mv: ChessMove) -> Option<Ply> {
        let same = |next: &&Ply| self.move_at(**next) == Some(mv);
        if let Some(known) = self.after(at).iter().find(same) {
            return Some(*known);
        }
        let allowed = self.contains(at)
            && self.nodes.len() <= ChessLimits::default().moves
            && self.position(at).moves_from(mv.from).contains(&mv);
        allowed.then(|| self.append(at, mv))
    }

    /// Adds a move that is known to be allowed.
    pub(super) fn append(&mut self, at: Ply, mv: ChessMove) -> Ply {
        let position = self.position(at);
        let mut node = Node::new(Some(at), position.after(&mv));
        node.san = position.san(&mv);
        node.mv = Some(mv);
        let new = Ply(self.nodes.len());
        self.nodes.push(node);
        self.node_mut(at).next.push(new);
        self.version += 1;
        new
    }

    /// Takes a move and all that follows out of the game. Gives the place before it.
    pub fn remove(&mut self, at: Ply) -> Option<Ply> {
        let parent = self.before(at).filter(|_| self.contains(at))?;
        self.node_mut(parent).next.retain(|next| *next != at);
        self.settle_lead(parent);
        self.version += 1;
        Some(parent)
    }

    /// Makes the line of a place the main line, up to that place.
    pub fn promote(&mut self, at: Ply) {
        let mut at = at;
        while let Some(parent) = self.before(at) {
            let next = &mut self.node_mut(parent).next;
            if let Some(place) = next.iter().position(|n| *n == at) {
                next[..=place].rotate_right(1);
                self.settle_lead(parent);
            }
            at = parent;
        }
        self.version += 1;
    }

    /// Only side lines have words before them. Where one became the main line, they join the comment of
    /// the place before it.
    fn settle_lead(&mut self, parent: Ply) {
        if let Some(first) = self.after(parent).first().copied() {
            let lead = std::mem::take(&mut self.node_mut(first).lead);
            join(&mut self.node_mut(parent).comment, &lead);
        }
    }

    /// The result that the board shows at the end of the main line.
    #[must_use]
    pub fn end(&self) -> Option<ChessEnd> {
        self.position(self.last(Ply::START)).end()
    }
}

impl Ply {
    /// The place as a word, for the identity of an element.
    #[must_use]
    pub fn name(self) -> String {
        self.0.to_string()
    }

    /// The place with that word. It need not belong to a game.
    #[must_use]
    pub fn named(name: &str) -> Option<Ply> {
        name.parse().ok().map(Ply)
    }
}
