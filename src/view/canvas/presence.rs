//! The others on a canvas: their pointers, what they have chosen, and going where one of them is.

use crate::view::tokens::Readable;
use std::cell::Cell;
use std::collections::BTreeMap;

use rune::{El, LiveRegion, Tx, TxHandler, col, row, text};
use rune_kit::{Button, ButtonVariant, Kit};

use super::camera::{Camera, SCALES};
use super::frame::boxed;
use super::gesture::Doing;
use super::state::CanvasState;
use super::view::{CanvasEvent, Link};
use crate::model::base::{Id, ModelError, People, Person, Presence, Spot};
use crate::model::canvas::{CanvasSpot, bounds};
use crate::view::messages::{CanvasPresenceMessages, PeopleMessages, fill};
use crate::view::patterns::people::{color, flag, pointer, small};
use crate::view::patterns::{Motion, PeopleBar, PeopleEvent};
use crate::view::render::{Over, over};
use crate::view::tokens::measures;

/// How long a pointer stays after it moved last, in seconds.
const REST: f64 = 8.0;
/// The most elements of each person that have a frame.
const FRAMES: usize = 50;

/// Someone else, as they were seen last.
#[derive(Debug)]
struct Seen {
    spot: CanvasSpot,
    /// When their pointer moved last.
    moved: f64,
    /// Whether it has stood still for long.
    rests: bool,
}

/// The others on a canvas, and what they know of the user.
#[derive(Debug, Default)]
pub(super) struct Others {
    presence: Presence,
    seen: BTreeMap<Id, Seen>,
    /// Whose view this one shows.
    following: Option<Id>,
    /// Whether they called the user to it.
    called: bool,
    /// How often the user has called the others.
    calls: u64,
    /// Where the pointer of the user is, a point of the drawing.
    pub(super) pointer: Option<[f32; 2]>,
    /// What the others know of the user.
    told: Option<CanvasSpot>,
    /// Whether a change of the user was not kept, and they have not read so yet.
    pub(super) missed: bool,
    /// Whether the list of the people is open.
    open: bool,
    /// The camera of the last picture: pointers glide only while the ground stands still.
    camera: Cell<Option<Camera>>,
}

impl CanvasState {
    /// Who works on the drawing together.
    pub fn people(&self) -> &People {
        self.others.presence.people()
    }

    /// Says who works on the drawing together. The host calls it when someone comes or goes. The people
    /// then have a button in the toolbar.
    pub fn set_people(&mut self, people: People) {
        let others = &mut self.others;
        others.seen.retain(|id, _| people.get(id).is_some());
        others.following.take_if(|id| people.get(id).is_none());
        others.presence.set_people(people);
        self.retell();
    }

    /// Someone is somewhere else now, `None` for nowhere. `now` is a time in seconds that only grows,
    /// such as that of the window; with it [`CanvasState::rest`] knows whose pointer stands still.
    /// `false` for the user and for someone who is not among the people.
    ///
    /// # Errors
    ///
    /// As [`CanvasSpot::check`].
    pub fn set_spot(
        &mut self,
        person: &Id,
        spot: Option<CanvasSpot>,
        now: f64,
    ) -> Result<bool, ModelError> {
        let place = match &spot {
            Some(spot) => {
                spot.check()?;
                let first = spot.chosen.first().cloned();
                let item = first.unwrap_or_else(|| Id::new("canvas"));
                Some(Spot::at(item).writing(spot.writing))
            }
            None => None,
        };
        if !self.others.presence.set(person, place)? {
            return Ok(false);
        }
        let Some(spot) = spot else {
            self.others.seen.remove(person);
            self.others.following.take_if(|id| id == person);
            return Ok(true);
        };
        let was = self.others.seen.get(person);
        // A call from before the user came is none for them.
        let calls = was.is_some_and(|was| was.spot.calls < spot.calls);
        let still = was.filter(|was| was.spot.pointer == spot.pointer);
        let (moved, rests) = still.map_or((now, false), |was| (was.moved, was.rests));
        let seen = Seen { spot, moved, rests };
        self.others.seen.insert(person.clone(), seen);
        if calls {
            self.others.following = Some(person.clone());
            self.others.called = true;
        }
        self.go_along();
        Ok(true)
    }

    /// Lets pointers go that have not moved for some seconds. Gives the time at which the host calls it
    /// again, `None` while all of them are gone.
    pub fn rest(&mut self, now: f64) -> Option<f64> {
        let mut next: Option<f64> = None;
        for seen in self.others.seen.values_mut() {
            seen.rests = now - seen.moved >= REST;
            if !seen.rests && seen.spot.pointer.is_some() {
                let end = seen.moved + REST;
                next = Some(next.map_or(end, |next| next.min(end)));
            }
        }
        next
    }

    /// Where the user is, for the others.
    pub fn spot(&self) -> CanvasSpot {
        let draws = !matches!(
            self.doing,
            None | Some(Doing::Pan(_) | Doing::Band { .. } | Doing::Laser)
        );
        // Who follows shows what they follow. Two who follow each other would go farther away with
        // each step otherwise.
        let leader = self.others.following.as_ref();
        let leader = leader.and_then(|id| self.others.seen.get(id));
        let own = || self.look_at().shown(self.view.get());
        CanvasSpot {
            pointer: self.others.pointer,
            chosen: self.chosen.clone(),
            writing: draws || self.writing.is_some() || self.live.is_some(),
            shown: leader.map_or_else(own, |seen| seen.spot.shown),
            calls: self.others.calls,
        }
        .short()
    }

    /// Where the user is, if that is another place than at the last call. The host asks after
    /// [`CanvasEvent::Moved`], a few times in a second at most, so that quick moves do not become as many
    /// messages, and sends the answer to the others.
    pub fn moved(&mut self) -> Option<CanvasSpot> {
        let spot = self.spot();
        let moved = self.others.told.as_ref() != Some(&spot);
        moved.then(|| {
            self.others.told = Some(spot.clone());
            spot
        })
    }

    /// Whose view this one shows.
    pub fn following(&self) -> Option<&Id> {
        self.others.following.as_ref()
    }

    /// Shows what someone else sees, also while they go on, until the user moves the drawing or draws
    /// themselves. `None` ends it. `false` for someone of whom nobody knows where they are.
    pub fn follow(&mut self, person: Option<&Id>) -> bool {
        self.others.following = None;
        let Some(person) = person else {
            return true;
        };
        if !self.others.seen.contains_key(person) {
            return false;
        }
        self.others.following = Some(person.clone());
        self.others.called = false;
        self.go_along();
        true
    }

    /// Whether the user has hidden the pointers of the others and what they have chosen.
    pub fn others_are_hidden(&self) -> bool {
        self.others.presence.is_hidden()
    }

    /// Hides the pointers of the others and what they have chosen, or shows them.
    pub fn hide_others(&mut self, hidden: bool) {
        self.others.presence.set_hidden(hidden);
    }

    /// Calls everyone to the part of the drawing that the user sees. They see it as soon as the host has
    /// sent [`CanvasState::moved`]. `false` where nobody else is there.
    pub fn gather(&mut self) -> bool {
        let there = self.people().others().next().is_some();
        if there {
            self.others.following = None;
            self.others.calls += 1;
        }
        there
    }

    pub(super) fn stop_following(&mut self) -> bool {
        self.others.following.take().is_some()
    }

    /// Goes to where the person is whom the user follows, unless the user is doing something.
    fn go_along(&mut self) {
        let leader = self.others.following.as_ref();
        let Some(seen) = leader.and_then(|id| self.others.seen.get(id)) else {
            return;
        };
        if self.doing.is_some() || self.writing.is_some() || self.live.is_some() {
            return;
        }
        let [x, y, w, h] = seen.spot.shown;
        let view = self.view.get();
        if w < 1.0 || h < 1.0 || view.iter().any(|side| *side < 1.0) {
            return;
        }
        let scale = (view[0] / w).min(view[1] / h);
        let scale = scale.clamp(SCALES[0], SCALES[1]);
        let at = [
            x + w / 2.0 - view[0] / scale / 2.0,
            y + h / 2.0 - view[1] / scale / 2.0,
        ];
        self.camera = Some(Camera { at, scale });
    }

    /// Whether the ground stands where it stood in the last picture.
    pub(super) fn stands(&self, camera: &Camera) -> bool {
        self.others.camera.get() == Some(*camera)
    }

    /// The others who show, with their places.
    fn shown_others(&self) -> impl Iterator<Item = (&Person, &Seen)> {
        let others = &self.others;
        let people = (!others.presence.is_hidden()).then(|| self.people().others());
        let people = people.into_iter().flatten();
        people.filter_map(|person| Some((person, others.seen.get(person.id())?)))
    }

    /// Who of the others is at an element, for assistive technology.
    pub(super) fn said_at(&self, id: &Id, messages: &PeopleMessages) -> Option<String> {
        let at = self.shown_others();
        let words = at.filter(|(_, seen)| seen.spot.chosen.contains(id));
        let words = words.map(|(person, seen)| {
            let words = if seen.spot.writing {
                &messages.writing
            } else {
                &messages.at
            };
            fill(words, &[("name", person.name())])
        });
        let words: Vec<String> = words.collect();
        (!words.is_empty()).then(|| words.join(", "))
    }
}

/// What stands over the drawing for the others: frames around what they have chosen with their names, and
/// their pointers.
pub(super) fn others(state: &CanvasState, camera: &Camera, kit: &Kit, key: &str) -> Vec<El> {
    let layout = measures(kit);
    let glides = state.stands(camera);
    state.others.camera.set(Some(*camera));
    let view = state.view.get();
    let (mut lines, mut out, mut pointers) = (Vec::new(), Vec::new(), Vec::new());
    let mut flags: BTreeMap<&Id, usize> = BTreeMap::new();
    for (person, seen) in state.shown_others() {
        let color = color(kit, person);
        let chosen = seen.spot.chosen.iter().take(FRAMES);
        let chosen: Vec<_> = chosen.filter_map(|id| state.canvas.get(id)).collect();
        for element in &chosen {
            // Those of several people lie around each other.
            let others = flags.get(&element.id).copied().unwrap_or(0);
            let room = layout.space.hairline * (1 + others) as f32;
            let corners = boxed(element, camera, room);
            lines.push(Over::Line(corners, true, layout.shape.line_strong, color));
        }
        if let Some(first) = chosen.first() {
            let [x, y, ..] = bounds(first);
            let [x, y] = camera.place([x, y]);
            let high = small(kit) + layout.space.hairline;
            let others = flags.entry(&first.id).or_default();
            let y = y - layout.space.hairline * 2.0 - high * (*others + 1) as f32;
            *others += 1;
            if x < view[0] && y < view[1] {
                out.push(
                    col()
                        .absolute(x, y)
                        .inert()
                        .child(flag(kit, person, seen.spot.writing)),
                );
            }
        }
        if let Some(at) = seen.spot.pointer.filter(|_| !seen.rests) {
            let [x, y] = camera.place(at);
            if x < 0.0 || y < 0.0 || x > view[0] || y > view[1] {
                continue;
            }
            let name = person.id().key_part();
            let sign = pointer(kit, person, [x, y]).key(format!("{key}/pointer/{name}"));
            let motion = Motion::of(kit);
            let sign = motion.swap(sign);
            pointers.push(if glides { motion.travel(sign) } else { sign });
        }
    }
    if !lines.is_empty() {
        out.insert(0, over(format!("{key}/others"), lines));
    }
    out.extend(pointers);
    out
}

/// What the user has to know of the others, at the top of the drawing: whom they follow, and that a change
/// of theirs was not kept.
pub(super) fn notices<S: 'static>(link: &Link<S>, state: &CanvasState, kit: &Kit) -> Vec<El> {
    let person = state.following().and_then(|id| state.people().get(id));
    let mut lines = Vec::new();
    lines.extend(person.map(|person| following(link, state, person, kit)));
    lines.extend(state.others.missed.then(|| missed(link, kit)));
    if lines.is_empty() {
        return Vec::new();
    }
    let layout = measures(kit);
    let space = layout.space.related;
    let place = col()
        .pin(Some(space), Some(space), Some(space), None)
        .items_center()
        .gap(space)
        .children(lines);
    let mut out: Vec<El> = person
        .map(|person| el_edge(kit, person))
        .into_iter()
        .collect();
    out.push(place);
    out
}

/// Says that others changed the same thing, with the button that closes the notice.
fn missed<S: 'static>(link: &Link<S>, kit: &Kit) -> El {
    let layout = measures(kit);
    let words = kit.ext::<CanvasPresenceMessages>();
    let close = link.clone();
    let button = Button::new(words.close.clone())
        .variant(ButtonVariant::Outline)
        .press_on_return(true)
        .on_press(TxHandler::new(move |s: &mut S, tx| {
            close.act(s, tx, |state| state.others.missed = false);
            // The button is gone then.
            tx.focus(close.stage(), false);
        }));
    line(
        words.missed.clone(),
        kit,
        layout.shape.line,
        kit.c.border_strong,
    )
    .child(
        text(words.missed.clone())
            .readable(kit)
            .font(kit.ty.body)
            .color(kit.c.text_base)
            .wrap()
            .min_w(0.0)
            .shrink(),
    )
    .child(button.build(kit).key(format!("{}/close-missed", link.key)))
}

/// The box of a notice, which assistive technology says by itself.
fn line(words: String, kit: &Kit, width: f32, color: rune::Color) -> El {
    let layout = measures(kit);
    row()
        .role("status")
        .live_region(LiveRegion::Polite)
        .label(words)
        .max_w_full()
        .items_center()
        .gap(layout.space.related)
        .px(layout.space.related)
        .py(layout.space.hairline)
        .radius(layout.shape.panel)
        .fill(kit.c.bg_base)
        .border(width, color)
}

/// Says whom the user follows, with the button that ends it.
fn following<S: 'static>(link: &Link<S>, state: &CanvasState, person: &Person, kit: &Kit) -> El {
    let layout = measures(kit);
    let words = kit.ext::<CanvasPresenceMessages>();
    let stop = link.clone();
    let button = Button::new(words.stop.clone())
        .variant(ButtonVariant::Outline)
        .press_on_return(true)
        .on_press(TxHandler::new(move |s: &mut S, tx| {
            stop.act(s, tx, |state| state.follow(None));
            // The button is gone then.
            tx.focus(stop.stage(), false);
        }));
    let words = if state.others.called {
        &words.called
    } else {
        &words.following
    };
    let words = fill(words, &[("name", person.name())]);
    line(
        words.clone(),
        kit,
        layout.shape.line_strong,
        color(kit, person),
    )
    .child(
        text(words)
            .readable(kit)
            .font(kit.ty.body)
            .color(kit.c.text_base)
            .single_line()
            .truncate()
            .min_w(0.0),
    )
    .child(
        button
            .build(kit)
            .key(format!("{}/stop-following", link.key)),
    )
}

/// An edge around the whole drawing in the color of someone.
fn el_edge(kit: &Kit, person: &Person) -> El {
    let layout = measures(kit);
    col()
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .inert()
        .a11y_hidden()
        .radius(layout.shape.panel)
        .border(layout.shape.line_strong, color(kit, person))
}

/// The button with the people for the toolbar. `None` for someone who works alone.
pub(super) fn bar<S: 'static>(
    link: &Link<S>,
    state: &CanvasState,
    kit: &Kit,
    layer: &mut Vec<El>,
) -> Option<El> {
    state.people().others().next()?;
    let narrow = state.view.get()[0] < kit.ext::<crate::view::tokens::Design>().breakpoint.small;
    let own = link.clone();
    let bar = PeopleBar::new(format!("{}/people", link.key), &state.others.presence)
        .open(state.others.open)
        .narrow(narrow)
        .on_event(move |s: &mut S, event, tx| {
            own.act(s, tx, |state| match event {
                PeopleEvent::Opened(open) => state.others.open = open,
                PeopleEvent::Hidden(hidden) => state.hide_others(hidden),
                PeopleEvent::Chosen(person) => {
                    state.others.open = false;
                    state.follow(Some(&person));
                }
            });
        });
    Some(bar.build(kit, layer))
}

impl<S: 'static> Link<S> {
    /// The pointer of the user is at this point of the view.
    pub(super) fn point(&self, s: &mut S, there: Option<[f32; 2]>, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        if state.people().others().next().is_none() {
            return;
        }
        let camera = state.look_at();
        let at = there.map(|there| camera.point(there));
        if state.others.pointer != at {
            state.others.pointer = at;
            self.say_moved(s, tx);
        }
    }

    /// Tells the host that the user is somewhere else now, if anybody wants to know.
    pub(super) fn say_moved(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.get)(s);
        let alone = state.people().others().next().is_none();
        if !alone && let Some(emit) = &self.emit {
            emit(s, CanvasEvent::Moved, tx);
        }
    }
}
