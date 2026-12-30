//! From keys, presses and the pointer to moves and places.

use std::rc::Rc;

use rune::{Key, KeyEvent, LiveRegion, Tx};

use super::spoken;
use super::state::{Becoming, ChessEvent, ChessState};
use crate::model::chess::{ChessKind, ChessMove, Ply, Square};
use crate::view::messages::{ChessMessages, fill};
use crate::view::render::ChessTouch;

/// How far the pointer goes before it takes the piece along, in points.
const SLACK: f32 = 4.0;

pub(super) type Emit<S> = Rc<dyn Fn(&mut S, ChessEvent, &mut Tx)>;

/// The way from an element to the state of the host.
pub(super) struct Link<S> {
    pub(super) get: fn(&S) -> &ChessState,
    pub(super) get_mut: fn(&mut S) -> &mut ChessState,
    pub(super) emit: Option<Emit<S>>,
}

impl<S> Clone for Link<S> {
    fn clone(&self) -> Link<S> {
        Link {
            emit: self.emit.clone(),
            ..*self
        }
    }
}

/// Where a key or button leads in the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Step {
    First,
    Previous,
    Next,
    Last,
    /// The side line above or below that begins at the same place.
    Aside(bool),
}

fn say(said: String, tx: &mut Tx) {
    tx.announce(said, LiveRegion::Polite);
}

impl<S: 'static> Link<S> {
    fn emit(&self, s: &mut S, event: ChessEvent, tx: &mut Tx) {
        if let Some(emit) = self.emit.clone() {
            emit(s, event, tx);
        }
    }

    /// Shows a place, brings its move into view and says it.
    pub(super) fn go(&self, s: &mut S, at: Ply, words: &ChessMessages, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        if state.at() == at {
            return;
        }
        state.go_to(at);
        self.follow(s, tx);
        say(spoken::said(words, (self.get)(s).game(), at), tx);
        self.emit(s, ChessEvent::Shown(at), tx);
    }

    /// Brings the shown move into view.
    pub(super) fn follow(&self, s: &S, tx: &mut Tx) {
        let state = (self.get)(s);
        let line = state.line_of(state.at()).unwrap_or(0);
        let list = format!("{}/moves", state.key);
        tx.scroll_into_view_in(list, format!("{}/line/{line}", state.key));
    }

    pub(super) fn step(&self, s: &mut S, step: Step, words: &ChessMessages, tx: &mut Tx) {
        let state = (self.get)(s);
        let (game, at) = (state.game(), state.at());
        let to = match step {
            Step::First => Some(Ply::START),
            Step::Previous => game.before(at),
            Step::Next => game.after(at).first().copied(),
            Step::Last => Some(game.last(at)),
            Step::Aside(down) => game.before(at).and_then(|parent| {
                let beside = game.after(parent);
                let place = beside.iter().position(|p| *p == at)?;
                let to = if down {
                    place.checked_add(1)
                } else {
                    place.checked_sub(1)
                };
                beside.get(to?).copied()
            }),
        };
        if let Some(to) = to {
            self.go(s, to, words, tx);
        }
    }

    /// The keys of the list of moves.
    pub(super) fn moves_key(
        &self,
        s: &mut S,
        event: &KeyEvent,
        words: &ChessMessages,
        tx: &mut Tx,
    ) -> bool {
        let mods = event.mods;
        if mods.cmd || mods.ctrl || mods.alt || mods.shift {
            return false;
        }
        let step = match event.key {
            Key::Left => Step::Previous,
            Key::Right => Step::Next,
            Key::Home => Step::First,
            Key::End => Step::Last,
            Key::Up => Step::Aside(false),
            Key::Down => Step::Aside(true),
            _ => return false,
        };
        self.step(s, step, words, tx);
        true
    }

    /// The keys of the board.
    pub(super) fn board_key(
        &self,
        s: &mut S,
        event: &KeyEvent,
        words: &ChessMessages,
        tx: &mut Tx,
    ) -> bool {
        let mods = event.mods;
        if mods.cmd || mods.ctrl || mods.alt || mods.shift {
            return false;
        }
        let state = (self.get_mut)(s);
        let enters =
            matches!(&event.key, Key::Enter) || matches!(&event.key, Key::Text(t) if t == " ");
        if let Some(becoming) = &mut state.becoming {
            let last = ChessKind::PROMOTIONS.len() - 1;
            match event.key {
                Key::Up | Key::Left => becoming.at = becoming.at.saturating_sub(1),
                Key::Down | Key::Right => becoming.at = (becoming.at + 1).min(last),
                Key::Escape => state.put_down(),
                _ if enters => {
                    let at = becoming.at;
                    self.become_kind(s, at, words, tx);
                }
                _ => return false,
            }
            return true;
        }
        let way = match event.key {
            Key::Up => [0, 1],
            Key::Down => [0, -1],
            Key::Left => [-1, 0],
            Key::Right => [1, 0],
            Key::Escape if state.chosen.is_some() => {
                state.put_down();
                return true;
            }
            _ if enters => {
                let at = state.cursor;
                self.choose(s, at, words, tx);
                return true;
            }
            _ => return false,
        };
        let turn = if state.is_flipped() { -1 } else { 1 };
        let [files, ranks] = way.map(|v: i8| v * turn);
        state.cursor = state.cursor.away(files, ranks).unwrap_or(state.cursor);
        true
    }

    /// Enter on a square: takes the piece there, or moves the chosen one to it.
    fn choose(&self, s: &mut S, at: Square, words: &ChessMessages, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        if state.chosen == Some(at) {
            state.put_down();
            return;
        }
        if state.targets().iter().any(|mv| mv.to == at) {
            self.move_to(s, at, words, tx);
            return;
        }
        let count = state.moves_of(at).len();
        if count > 0 {
            state.chosen = Some(at);
            let (square, count) = (at.to_string(), count.to_string());
            let values = [("square", square.as_str()), ("count", count.as_str())];
            say(fill(&words.said_chosen, &values), tx);
        } else if state.plays_any() {
            say(words.said_refused.clone(), tx);
        }
    }

    /// Moves the chosen piece, or asks first what the pawn becomes.
    fn move_to(&self, s: &mut S, to: Square, words: &ChessMessages, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let found = state.targets().into_iter().find(|mv| mv.to == to);
        let Some(mv) = found else {
            state.put_down();
            say(words.said_refused.clone(), tx);
            return;
        };
        state.cursor = to;
        if mv.promotion.is_some() {
            state.held = None;
            state.pressed = None;
            state.becoming = Some(Becoming { mv, at: 0 });
            say(words.promotion.clone(), tx);
        } else {
            self.play(s, mv, words, tx);
        }
    }

    pub(super) fn become_kind(&self, s: &mut S, at: usize, words: &ChessMessages, tx: &mut Tx) {
        let becoming = (self.get)(s).becoming;
        if let (Some(becoming), Some(kind)) = (becoming, ChessKind::PROMOTIONS.get(at)) {
            let mv = ChessMove {
                promotion: Some(*kind),
                ..becoming.mv
            };
            self.play(s, mv, words, tx);
        }
    }

    fn play(&self, s: &mut S, mv: ChessMove, words: &ChessMessages, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        state.put_down();
        if let Some(at) = state.play(mv) {
            say(spoken::said(words, state.game(), at), tx);
            self.follow(s, tx);
            self.emit(s, ChessEvent::Played(at), tx);
        }
    }

    /// What the pointer does on the board.
    pub(super) fn touched(&self, s: &mut S, touch: ChessTouch, words: &ChessMessages, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let square = |state: &ChessState, at| state.field().at(at, state.size);
        match touch {
            ChessTouch::Down(at) => {
                tx.focus(format!("{}/board", state.key), false);
                // Any press beside the choice of a piece ends it.
                if state.becoming.take().is_some() {
                    state.put_down();
                    return;
                }
                let Some(on) = square(state, at) else {
                    return;
                };
                state.cursor = on;
                state.again = state.chosen == Some(on);
                if state.targets().iter().any(|mv| mv.to == on) {
                    self.move_to(s, on, words, tx);
                } else if state.moves_of(on).is_empty() {
                    state.put_down();
                } else {
                    state.chosen = Some(on);
                    state.pressed = Some(at);
                }
            }
            ChessTouch::Move(at) => {
                let Some([x, y]) = state.pressed else {
                    return;
                };
                if state.held.is_some() || (at[0] - x).hypot(at[1] - y) > SLACK {
                    state.held = Some(at);
                }
            }
            ChessTouch::Up(at) => {
                let (held, again) = (state.held.take().is_some(), state.again);
                if state.pressed.take().is_none() {
                    return;
                }
                let on = square(state, at);
                if held && on != state.chosen {
                    match on {
                        Some(on) => self.move_to(s, on, words, tx),
                        None => state.put_down(),
                    }
                } else if again && !held {
                    state.put_down();
                }
            }
            ChessTouch::Gone => state.put_down(),
        }
    }
}
