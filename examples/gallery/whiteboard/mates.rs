//! Two people who draw along on the page `whiteboard`. A small script plays them, in place of the network that
//! an application brings.

use rune_kit_extended::model::base::{Id, Sent, Shared};
use rune_kit_extended::model::canvas::{Canvas, CanvasChange, CanvasSpot, Form, Object};
use rune_kit_extended::view::canvas::CanvasState;

use super::super::canvas::people;

/// How long each of their steps takes, in seconds.
const STEP: f64 = 1.1;

/// What one of them does: who, where the pointer goes, what they have chosen, and what they do with it.
struct Beat(&'static str, [f32; 2], &'static str, Does);

enum Does {
    Looks,
    Writes,
    /// Moves it by so much.
    Moves([f32; 2]),
    Says(&'static str),
}

/// It begins again after the last one, which leaves the drawing as it was.
const PLAY: [Beat; 14] = [
    Beat("ben", [600.0, 20.0], "", Does::Looks),
    Beat("ada", [900.0, 420.0], "", Does::Looks),
    Beat("ben", [500.0, 330.0], "note-1-2", Does::Writes),
    Beat("ada", [960.0, 200.0], "note-2-2", Does::Looks),
    Beat(
        "ben",
        [510.0, 340.0],
        "note-1-2",
        Does::Says("Two people were ill, get well soon"),
    ),
    Beat("ada", [980.0, 260.0], "note-2-2", Does::Moves([20.0, 30.0])),
    Beat("ben", [900.0, 700.0], "tasks", Does::Looks),
    Beat("ada", [700.0, 440.0], "", Does::Looks),
    Beat("ben", [1_500.0, 240.0], "ideas", Does::Looks),
    Beat("ada", [980.0, 260.0], "note-2-2", Does::Looks),
    Beat("ben", [500.0, 330.0], "note-1-2", Does::Writes),
    Beat(
        "ada",
        [960.0, 200.0],
        "note-2-2",
        Does::Moves([-20.0, -30.0]),
    ),
    Beat(
        "ben",
        [510.0, 340.0],
        "note-1-2",
        Does::Says("Two people were ill"),
    ),
    Beat("ada", [600.0, 200.0], "", Does::Looks),
];

/// The two, with their own copy of the drawing.
pub(super) struct Mates {
    copy: Shared<Canvas>,
    beat: usize,
    /// When the next step comes.
    next: f64,
}

impl Mates {
    /// They come to the drawing. `None` if it is not shared.
    pub(super) fn come(state: &mut CanvasState) -> Option<Mates> {
        let copy = Shared::join(Id::new("mates"), state.snapshot()?);
        state.set_people(people());
        let mut mates = Mates {
            copy,
            beat: 0,
            next: 0.0,
        };
        mates.exchange(state);
        Some(mates)
    }

    /// What a server does: gives every message to everyone, in one order.
    pub(super) fn exchange(&mut self, state: &mut CanvasState) {
        loop {
            let sent: [Option<Sent<CanvasChange>>; 2] = [state.outgoing(), self.copy.outgoing()];
            if sent.iter().all(Option::is_none) {
                return;
            }
            for message in sent.into_iter().flatten() {
                self.copy.receive(message.clone());
                state.receive(message);
            }
        }
    }

    /// Plays the next step if it is time. Gives whether something is new, and when to ask again.
    pub(super) fn play(&mut self, state: &mut CanvasState, now: f64) -> (bool, f64) {
        if now < self.next {
            return (false, self.next - now);
        }
        self.next = now + STEP;
        let Beat(who, pointer, at, does) = &PLAY[self.beat % PLAY.len()];
        self.beat += 1;
        let at = Id::new(*at);
        let mut new = self.copy.data().clone();
        new.change(std::slice::from_ref(&at), |element| match does {
            Does::Moves(by) => {
                element.area[0] += by[0];
                element.area[1] += by[1];
            }
            Does::Says(words) => {
                if let Form::Object(object) = &mut element.form
                    && let Object::Note(note) = &mut **object
                {
                    note.text = (*words).into();
                }
            }
            Does::Looks | Does::Writes => {}
        });
        if let Some(change) = CanvasChange::between(self.copy.data(), &new) {
            self.copy.change(change, false);
        }
        self.exchange(state);
        let there = new.get(&at).is_some();
        let left = if pointer[0] > 1_200.0 { 800.0 } else { -60.0 };
        let spot = CanvasSpot {
            pointer: Some(*pointer),
            chosen: there.then_some(at).into_iter().collect(),
            writing: matches!(does, Does::Writes | Does::Says(_)),
            shown: [left, -60.0, 1_260.0, 840.0],
            calls: 0,
        };
        let _ = state.set_spot(&Id::new(*who), Some(spot), now);
        state.rest(now);
        (true, STEP)
    }
}
