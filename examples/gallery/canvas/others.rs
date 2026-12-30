//! Two people beside the user, played by a small script: they vote when a voting begins, and write
//! notes while notes are hidden. An application gets such changes from its server.

use std::collections::VecDeque;
use std::time::Duration;

use rune_kit_extended::model::base::{Id, People, Person};
use rune_kit_extended::model::canvas::{
    Canvas, CanvasColor, Element, Form, Hue, Note, Object, SessionChange, TimerRun, VeilChange,
    VoteChange,
};
use rune_kit_extended::model::time::Instant;
use rune_kit_extended::view::canvas::CanvasState;

/// The side of a note.
const SIDE: f32 = 160.0;
/// The left end and the upper end of the row of notes.
const ROW: [f32; 2] = [0.0, 600.0];
/// The time at which the example begins, in milliseconds. It reads no clock.
const START: i64 = 1_800_000_000_000;
/// The notes on what could go better.
const IDEAS: [(&str, Hue); 4] = [
    ("Answer customers on the same day", Hue::Yellow),
    ("Shorter meetings", Hue::Green),
    ("One list for all parcels", Hue::Blue),
    ("A second printer", Hue::Violet),
];

/// What one of the others does.
enum Act {
    /// Gives a vote to one of the elements of the voting, counted from 0.
    Vote(usize),
    /// Writes a note.
    Write(&'static str),
}

/// The others, and the time that all share. It goes on only while something waits for it.
pub struct Others {
    clock: Option<f64>,
    /// Seconds since the start.
    now: f64,
    /// Who does what when, the next first.
    acts: VecDeque<(f64, &'static str, Act)>,
    /// How many notes they have written.
    written: usize,
    /// The seconds left that are shown.
    shown: [Option<i64>; 2],
}

fn note(id: Id, text: &str, place: usize, hue: Hue) -> Element {
    let form = Form::Object(Box::new(Object::Note(Note::new(text))));
    let left = ROW[0] + place as f32 * (SIDE + 40.0);
    let mut element = Element::new(id, form, [left, ROW[1], SIDE, SIDE]);
    element.look.fill = Some(CanvasColor::Named(hue));
    element
}

/// The notes that are there from the start.
pub fn ideas() -> impl Iterator<Item = Element> {
    let all = IDEAS.into_iter().enumerate();
    all.map(|(at, (text, hue))| note(Id::new(format!("idea-{at}")), text, at, hue))
}

impl Others {
    /// Brings the people and the time into the canvas.
    pub fn join(state: &mut CanvasState) -> Others {
        let all = [("ada", "Ada"), ("ben", "Ben"), ("cy", "Cy Okafor")];
        let all = all.map(|(id, name)| Person::new(Id::new(id), name));
        if let Ok(people) = People::new(Id::new("ada"), all.into()) {
            state.set_people(people);
        }
        let others = Others {
            clock: None,
            now: 0.0,
            acts: VecDeque::new(),
            written: 0,
            shown: [None; 2],
        };
        others.tell(state);
        others
    }

    fn millis(&self) -> i64 {
        START + (self.now * 1_000.0) as i64
    }

    fn tell(&self, state: &mut CanvasState) {
        if let Some(now) = Instant::from_millis(self.millis()) {
            state.set_now(now);
        }
    }

    /// Hears what the user did. An application sends it to the others.
    pub fn hear(&mut self, change: &SessionChange) {
        let plan = match change {
            SessionChange::Vote(VoteChange::Began(_)) => vec![
                (1.5, "ben", Act::Vote(2)),
                (2.5, "cy", Act::Vote(0)),
                (3.5, "ben", Act::Vote(0)),
                (5.0, "ben", Act::Vote(0)),
                (6.0, "cy", Act::Vote(2)),
            ],
            SessionChange::Veil(VeilChange::Drawn { .. }) => vec![
                (2.0, "ben", Act::Write("Boxes in three sizes only")),
                (5.0, "cy", Act::Write("Print labels in the evening")),
            ],
            SessionChange::Vote(VoteChange::Ended { .. })
            | SessionChange::Veil(VeilChange::Lifted { .. }) => Vec::new(),
            _ => return,
        };
        let votes = matches!(change, SessionChange::Vote(_));
        self.acts
            .retain(|(_, _, act)| matches!(act, Act::Vote(_)) != votes);
        let plan = plan
            .into_iter()
            .map(|(after, who, act)| (self.now + after, who, act));
        self.acts.extend(plan);
        self.acts
            .make_contiguous()
            .sort_by(|a, b| a.0.total_cmp(&b.0));
    }

    fn act(&mut self, state: &mut CanvasState, who: &str, act: &Act) {
        let who = Id::new(who);
        match act {
            Act::Vote(at) => {
                let votes = &state.session().votes;
                let element = votes.voting().and_then(|voting| voting.elements.get(*at));
                let there = |id: &Id| state.canvas().get(id).is_some();
                let cast = element.and_then(|element| votes.cast(&who, element, true, there));
                if let Some(cast) = cast {
                    state.apply_session(&SessionChange::Vote(cast), &who);
                }
            }
            Act::Write(text) => {
                let id = Id::new(format!("idea-{who}-{}", self.written));
                let Some(wrote) = state.session().veil.write([id.clone()]) else {
                    return;
                };
                state.apply_session(&SessionChange::Veil(wrote), &who);
                let place = IDEAS.len() + self.written;
                self.written += 1;
                state.edit(|canvas: &mut Canvas| {
                    let _ = canvas.add(note(id, text, place, Hue::Red));
                });
            }
        }
    }

    /// How many milliseconds the timer and the voting still run.
    fn left(&self, state: &CanvasState) -> [Option<i64>; 2] {
        let now = self.millis();
        let session = state.session();
        let timer = match session.timer.run() {
            TimerRun::Until(end) => Some(end - now),
            _ => None,
        };
        let voting = session.votes.voting().filter(|_| !session.votes.is_ended());
        let voting = voting.and_then(|voting| voting.end).map(|end| end - now);
        [timer, voting].map(|left| left.filter(|left| *left > 0))
    }

    /// Goes on with the time of a frame. Gives whether something else is to be seen, and when it wants
    /// to be called again: never while nothing runs.
    pub fn frame(&mut self, state: &mut CanvasState, clock: f64) -> (bool, Option<Duration>) {
        let ran = !self.acts.is_empty() || self.left(state).iter().any(Option::is_some);
        let passed = self.clock.map_or(0.0, |was| (clock - was).max(0.0));
        self.clock = ran.then_some(clock);
        if !ran {
            return (false, None);
        }
        self.now += passed;
        self.tell(state);
        let mut news = false;
        while self.acts.front().is_some_and(|(at, _, _)| *at <= self.now) {
            let Some((_, who, act)) = self.acts.pop_front() else {
                break;
            };
            if matches!(act, Act::Write(_)) && state.is_busy() {
                // A new note is a change of the drawing, which would end what the user writes.
                self.acts.push_back((self.now + 1.0, who, act));
                break;
            }
            self.act(state, who, &act);
            news = true;
        }
        let left = self.left(state);
        let shown = left.map(|left| left.map(|left| (left + 999) / 1_000));
        news |= std::mem::replace(&mut self.shown, shown) != shown;
        // The next whole second of what runs, or the next act.
        let seconds = left.into_iter().flatten();
        let seconds = seconds.map(|left| ((left - 1) % 1_000 + 1) as f64 / 1_000.0);
        let act = self.acts.front().map(|(at, _, _)| at - self.now);
        let next = seconds.chain(act).reduce(f64::min);
        let next = next.map(|next| Duration::from_secs_f64(next.max(0.001)));
        (news, next)
    }
}
