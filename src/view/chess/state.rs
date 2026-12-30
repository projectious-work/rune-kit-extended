//! `ChessState`: a game, the place in it that shows, and what the user has begun.

use std::cell::RefCell;
use std::rc::Rc;

use super::board::Field;
use crate::model::chess::{ChessGame, ChessLine, ChessMove, ChessSide, ChessWord, Ply, Square};
use crate::view::patterns::Fold;

/// What the user did. The state has it already.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ChessEvent {
    /// A move was made on the board; it leads to this place.
    Played(Ply),
    /// Another place of the game shows.
    Shown(Ply),
    /// Moves were taken out or put in another order.
    Changed,
}

/// A pawn that waits for what it becomes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Becoming {
    pub(super) mv: ChessMove,
    /// The choice of the keyboard.
    pub(super) at: usize,
}

/// The lines of a game with the version that they were made of.
type Lines = RefCell<Option<(u64, Rc<Vec<ChessLine>>)>>;

/// A game and the place in it that shows. The host keeps it. Its debug output holds no content.
#[derive(Clone)]
pub struct ChessState {
    pub(super) key: String,
    game: ChessGame,
    at: Ply,
    flipped: bool,
    /// Whether White and Black are moved by the user.
    plays: [bool; 2],
    lines: Lines,
    /// The game before the last change that is no move.
    before: Option<Box<(ChessGame, Ply)>>,
    pub(super) cursor: Square,
    pub(super) chosen: Option<Square>,
    /// Whether the chosen piece was chosen before this press, so that letting go puts it down.
    pub(super) again: bool,
    /// Where the pointer pressed, and where it holds the chosen piece.
    pub(super) pressed: Option<[f32; 2]>,
    pub(super) held: Option<[f32; 2]>,
    pub(super) becoming: Option<Becoming>,
    pub(super) focused: bool,
    /// The size of the board and of the whole view, in points.
    pub(super) size: [f32; 2],
    pub(super) whole: [f32; 2],
    pub(super) tools: Fold,
}

impl std::fmt::Debug for ChessState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChessState")
            .field("at", &self.at)
            .field("flipped", &self.flipped)
            .finish_non_exhaustive()
    }
}

impl ChessState {
    /// The state of a game that shows its start and is not played on. `key` names its elements.
    pub fn new(key: impl Into<String>, game: ChessGame) -> ChessState {
        ChessState {
            key: key.into(),
            game,
            at: Ply::START,
            flipped: false,
            plays: [false; 2],
            lines: Lines::default(),
            before: None,
            cursor: Square::named("e2").unwrap_or_else(|| unreachable!()),
            chosen: None,
            again: false,
            pressed: None,
            held: None,
            becoming: None,
            focused: false,
            size: [0.0; 2],
            whole: [0.0; 2],
            tools: Fold::default(),
        }
    }

    /// The sides that the user moves: both for an analysis, one against an opponent, none to read only.
    #[must_use]
    pub fn plays(mut self, sides: &[ChessSide]) -> ChessState {
        self.set_plays(sides);
        self
    }

    /// The same for a state that is in use.
    pub fn set_plays(&mut self, sides: &[ChessSide]) {
        self.plays = [ChessSide::White, ChessSide::Black].map(|side| sides.contains(&side));
        self.put_down();
    }

    /// The game.
    #[must_use]
    pub fn game(&self) -> &ChessGame {
        &self.game
    }

    /// Changes the game. If the shown place is gone after it, the start shows.
    pub fn edit(&mut self, change: impl FnOnce(&mut ChessGame)) {
        change(&mut self.game);
        self.before = None;
        // Another game may have the number of the version that is kept.
        *self.lines.borrow_mut() = None;
        if !self.game.contains(self.at) {
            self.at = Ply::START;
        }
        self.put_down();
    }

    /// The place that shows.
    #[must_use]
    pub fn at(&self) -> Ply {
        self.at
    }

    /// Shows another place. One that does not belong to the game is ignored.
    pub fn go_to(&mut self, at: Ply) {
        if self.game.contains(at) {
            self.at = at;
            self.put_down();
        }
    }

    /// Makes a move at the shown place, such as that of an opponent. Gives the place after it, or `None`
    /// if the rules do not allow it.
    pub fn play(&mut self, mv: ChessMove) -> Option<Ply> {
        let at = self.game.play(self.at, mv)?;
        self.before = None;
        self.go_to(at);
        Some(at)
    }

    /// Whether Black is at the bottom.
    #[must_use]
    pub fn is_flipped(&self) -> bool {
        self.flipped
    }

    /// Turns the board.
    pub fn set_flipped(&mut self, on: bool) {
        self.flipped = on;
        self.put_down();
    }

    pub(super) fn field(&self) -> Field {
        Field {
            flipped: self.flipped,
            ..Field::WHOLE
        }
    }

    /// Whether the user moves the side whose turn it is.
    pub(super) fn is_open(&self) -> bool {
        self.plays[usize::from(self.game.position(self.at).turn() == ChessSide::Black)]
    }

    pub(super) fn plays_any(&self) -> bool {
        self.plays.contains(&true)
    }

    /// The moves of the piece on a square, if the user may move it.
    pub(super) fn moves_of(&self, square: Square) -> Vec<ChessMove> {
        if self.is_open() {
            self.game.position(self.at).moves_from(square)
        } else {
            Vec::new()
        }
    }

    /// The moves of the chosen piece.
    pub(super) fn targets(&self) -> Vec<ChessMove> {
        self.chosen.map(|at| self.moves_of(at)).unwrap_or_default()
    }

    /// Ends whatever the user has begun on the board.
    pub(super) fn put_down(&mut self) {
        self.chosen = None;
        self.again = false;
        self.pressed = None;
        self.held = None;
        self.becoming = None;
    }

    /// The moves as lines, made again only when the game changed.
    pub(super) fn lines(&self) -> Rc<Vec<ChessLine>> {
        let mut kept = self.lines.borrow_mut();
        match kept.as_ref() {
            Some((version, lines)) if *version == self.game.version() => Rc::clone(lines),
            _ => {
                let lines = Rc::new(self.game.lines());
                *kept = Some((self.game.version(), Rc::clone(&lines)));
                lines
            }
        }
    }

    /// The line that holds the shown move.
    pub(super) fn line_of(&self, at: Ply) -> Option<usize> {
        let word = ChessWord::Move(at);
        self.lines().iter().position(|l| l.words.contains(&word))
    }

    pub(super) fn change(&mut self, change: impl FnOnce(&mut ChessGame, Ply) -> Ply) {
        let before = Box::new((self.game.clone(), self.at));
        let at = change(&mut self.game, self.at);
        self.go_to(at);
        self.before = Some(before);
    }

    pub(super) fn can_undo(&self) -> bool {
        self.before.is_some()
    }

    pub(super) fn undo(&mut self) {
        if let Some(before) = self.before.take() {
            (self.game, self.at) = *before;
            // The older game may have the number of a version that is kept.
            *self.lines.borrow_mut() = None;
            self.put_down();
        }
    }
}
