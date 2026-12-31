//! What the views of hierarchies, networks and topologies share while a user edits (`graph-editing@v1`):
//! dragging, names, the choice of a target, keys and the line of buttons. The view proposes a change
//! and the host makes it.

use std::rc::Rc;

use rune::{Drag, Key, KeyEvent, LiveRegion, Phase, TextEdit, Tx, TxHandler};
use rune_kit::Kit;
use rune_kit::zoom_pan::DRAG_THRESHOLD;

use super::board::{Board, Tap};
use crate::model::base::Id;
use crate::model::base::effort::{Room, brief};
use crate::model::graph::Editable;
use crate::view::messages::{GraphMessages, fill};
use crate::view::patterns::Fold;
use crate::view::tokens::measures;

/// How far beside a dot the end of a link still finds it, in points of the pane.
pub(super) const LINK_SLACK: f32 = 12.0;

/// What a user wants from the host while editing a hierarchy, a network or a topology. The host gives a
/// change to its [`EditHistory`] and shows that again; otherwise nothing changes.
///
/// [`EditHistory`]: crate::model::graph::EditHistory
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum GraphEdit<C> {
    /// This change.
    Proposed(C),
    /// The last step back.
    Undo,
    /// The step again that was last undone.
    Redo,
}

/// What gets a name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Subject {
    /// An entry, a node, a system or a group.
    Part(Id),
    /// A connection.
    Link(Id),
    /// Something that comes with its name; below, beside or in this one.
    New(Option<Id>),
    /// A group that comes with its name.
    NewGroup(Option<Id>),
}

/// The name that the user types.
#[derive(Debug)]
pub(super) struct Naming {
    pub(super) subject: Subject,
    /// The name, and the second line or the group.
    pub(super) texts: [TextEdit; 2],
    /// Those of which the fields show only the beginning: what they show, and the whole text.
    whole: [Option<[String; 2]>; 2],
}

impl Naming {
    fn new(subject: Subject, texts: [String; 2]) -> Naming {
        let room = Room::new();
        let mut whole = [None, None];
        let mut at = 0;
        let texts = texts.map(|text| {
            let shown = if room.takes(&text) {
                text
            } else {
                let shown = brief(text.clone());
                whole[at] = Some([shown.clone(), text]);
                shown
            };
            at += 1;
            let mut edit = TextEdit::new(shown);
            let end = edit.text.len();
            edit.set_selection(0, end);
            edit
        });
        Naming {
            subject,
            texts,
            whole,
        }
    }

    /// The texts as typed. One that shows only its beginning stays whole until the user changes it.
    fn typed(self) -> (Subject, [String; 2]) {
        let mut whole = self.whole.into_iter();
        let texts = self.texts.map(|edit| match whole.next().flatten() {
            Some([shown, all]) if shown == edit.text => all,
            _ => edit.text.clone(),
        });
        (self.subject, texts)
    }

    /// Takes a change of a field back that would stop the application.
    pub(super) fn write(&mut self, at: usize) {
        let room = Room::new();
        if self.texts.iter().any(|edit| !room.takes(&edit.text)) {
            self.texts[at].undo();
        }
    }
}

/// What a target is chosen for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Purpose {
    Link,
    Unlink,
    Place,
}

/// The choice of a target from a list or in the drawing.
#[derive(Debug)]
pub(super) struct Choosing {
    pub(super) purpose: Purpose,
    pub(super) from: Id,
    pub(super) find: TextEdit,
    pub(super) page: usize,
}

/// Where something lands.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Spot {
    /// Below an entry or in a group; at the top without one.
    Within(Option<Id>),
    /// In a row of entries, before one of all entries or at the end.
    Between(Option<Id>, Option<Id>),
    /// At a free place.
    At([f32; 2]),
    /// The other end of a link.
    End(Id),
}

/// Where something would land, how that shows, and in words.
#[derive(Clone, Debug)]
pub(super) struct Landing {
    pub(super) spot: Spot,
    /// The box in the drawing that takes it: a part, or a thin one between two.
    pub(super) mark: Option<[f32; 4]>,
    pub(super) said: String,
    /// Whether the model takes it.
    pub(super) fits: bool,
}

/// What the pointer holds.
#[derive(Clone, Debug)]
pub(super) struct Carried {
    pub(super) id: Id,
    /// Whether it draws a link instead of moving the part.
    pub(super) link: bool,
    /// Where the pointer took it and where the pointer is, in points of the content.
    pub(super) from: [f32; 2],
    pub(super) at: [f32; 2],
    pub(super) moved: bool,
    pub(super) landing: Option<Landing>,
}

/// What a view remembers for editing.
#[derive(Debug, Default)]
pub(super) struct Edits {
    pub(super) steps: [bool; 2],
    pub(super) naming: Option<Naming>,
    pub(super) choosing: Option<Choosing>,
    pub(super) carried: Option<Carried>,
    pub(super) tools: Fold,
    /// What a field writes to that is gone already.
    pub(super) spare: TextEdit,
}

impl Edits {
    /// The part that moves with the pointer.
    pub(super) fn held(&self) -> Option<&Carried> {
        self.carried.as_ref().filter(|c| c.moved && !c.link)
    }

    /// Whether the user looks for the other end of a link, so that nothing may step back.
    pub(super) fn seeks(&self) -> bool {
        let draws = self.carried.as_ref().is_some_and(|c| c.moved && c.link);
        draws || self.choosing.is_some()
    }

    /// Drops what refers to parts that are gone.
    pub(super) fn clean(&mut self, there: impl Fn(&Id) -> bool) {
        self.carried = None;
        if self.choosing.as_ref().is_some_and(|c| !there(&c.from)) {
            self.choosing = None;
        }
        let gone = |naming: &Naming| match &naming.subject {
            Subject::Part(id) | Subject::New(Some(id)) | Subject::NewGroup(Some(id)) => !there(id),
            _ => false,
        };
        if self.naming.as_ref().is_some_and(gone) {
            self.naming = None;
        }
    }
}

/// What a button of the line does.
pub(super) enum Doing<C> {
    Name(Subject),
    Choose(Purpose),
    Change(C, String),
}

/// A button of the line for editing. Without something to do it is disabled.
pub(super) struct Tool<C> {
    pub(super) part: &'static str,
    pub(super) label: String,
    pub(super) doing: Option<Doing<C>>,
    /// How long it stays in the line; without a number it stands in the menu.
    pub(super) keep: Option<u8>,
}

/// The change of a view.
pub(super) type ChangeOf<T> = <<T as Edited>::Model as Editable>::Change;

/// The state of a view whose drawing can be edited. Points and boxes `[left, top, width, height]` are
/// those of the content.
pub(super) trait Edited: 'static {
    type Model: Editable<Change: Clone + 'static> + Clone + PartialEq;

    fn key(&self) -> &str;
    fn model(&self) -> &Self::Model;
    fn board(&self) -> &Board;
    fn board_mut(&mut self) -> &mut Board;
    fn edits(&self) -> &Edits;
    fn edits_mut(&mut self) -> &mut Edits;

    /// The selected part.
    fn chosen(&self) -> Option<Id>;
    /// The selected part or connection.
    fn subject(&self) -> Option<Subject> {
        self.chosen().map(Subject::Part)
    }
    /// The part at a point.
    fn part_at(&self, at: [f32; 2], slack: f32) -> Option<Id>;
    /// The box of a part or connection that shows.
    fn room(&self, subject: &Subject) -> Option<[f32; 4]>;
    fn name_of(&self, id: &Id) -> String;
    /// The name in a list, with what tells two of the same name apart.
    fn full_name(&self, id: &Id, words: &GraphMessages) -> String;
    /// The name of something, and its second line or group, as they are.
    fn texts(&self, subject: &Subject, words: &GraphMessages) -> [String; 2];
    /// What the second field is called; none where there is no such field.
    fn second(&self, subject: &Subject, words: &GraphMessages) -> Option<String>;
    /// The change that gives these texts; none where they are the same.
    fn named(&self, subject: &Subject, name: &str, second: Option<&str>) -> Option<ChangeOf<Self>>;
    /// The change that deletes what is selected, and what that is called.
    fn removed(&self, words: &GraphMessages) -> Option<(ChangeOf<Self>, String)>;
    /// What can be chosen; `None` in the list is the top.
    fn targets(&self, purpose: Purpose, from: &Id) -> Vec<Option<Id>>;
    /// The change of a drop or a choice.
    fn placed(&self, purpose: Purpose, from: &Id, spot: &Spot) -> Option<ChangeOf<Self>>;
    /// Where something would land, without a look at whether the model takes it.
    fn landing(&self, carried: &Carried, words: &GraphMessages) -> Option<Landing>;
    /// The part that keeps its place in the pane while a change is made.
    fn steady(&self, change: Option<&ChangeOf<Self>>) -> Option<Id>;
    /// What is selected after a change, where that is not what was before.
    fn follow(&self, change: &ChangeOf<Self>) -> Option<Option<Id>>;
    /// Lays the drawing out again and brings a part back to its place in the pane.
    fn settle(&mut self, steady: Option<(Id, [f32; 2])>, kit: &Kit, tx: &mut Tx);
    /// The change of an arrow key with Alt, and what it does in words.
    fn stepped(&self, by: [f32; 2]) -> Option<ChangeOf<Self>>;
    /// The buttons after those for the steps back and forth.
    fn tools(&self, words: &GraphMessages) -> Vec<Tool<ChangeOf<Self>>>;
    /// The purpose of a drag of a part.
    fn links(&self) -> bool;
}

fn corner([x, y, ..]: [f32; 4]) -> [f32; 2] {
    [x, y]
}

/// The place of the round handle beside a part, from which a link is drawn, in the pane.
pub(super) fn handle<T: Edited>(state: &T, kit: &Kit) -> Option<[f32; 2]> {
    if !state.links() || state.edits().naming.is_some() || state.edits().choosing.is_some() {
        return None;
    }
    let [x, y, w, h] = state.room(&Subject::Part(state.chosen()?))?;
    let board = state.board();
    let (left, right) = (
        board.place([x, y + h / 2.0]),
        board.place([x + w, y + h / 2.0]),
    );
    let side = reach(kit);
    // Without room at the right it stands at the left.
    let turned = right[0] + 2.0 * side > board.viewport()[0] && left[0] >= 2.0 * side;
    Some(if turned {
        [left[0] - side, left[1]]
    } else {
        [right[0] + side, right[1]]
    })
}

/// How far around its middle the handle takes a press.
pub(super) fn reach(kit: &Kit) -> f32 {
    let layout = measures(kit);
    if kit.touch_controls() {
        layout.size.touch / 2.0
    } else {
        layout.space.group
    }
}

/// The handlers of a view as its editing uses them.
pub(super) trait Hand<S: 'static>: Clone + 'static {
    type State: Edited;

    fn state<'a>(&self, s: &'a mut S) -> &'a mut Self::State;
    fn kit(&self) -> &Kit;
    fn edit(&self, s: &mut S, edit: GraphEdit<ChangeOf<Self::State>>, tx: &mut Tx);
    /// Selects a part for the user.
    fn select(&self, s: &mut S, id: Option<Id>, tx: &mut Tx);
    /// Tells the host that the selection went with what was selected.
    fn lost(&self, s: &mut S, tx: &mut Tx);
    fn tapped(&self, s: &mut S, tap: Tap, tx: &mut Tx);
    /// How far beside a part a press still means it, in points of the pane.
    fn slack(&self) -> f32;

    fn words(&self) -> GraphMessages {
        self.kit().ext::<GraphMessages>().into_owned()
    }

    fn say(&self, words: String, tx: &mut Tx) {
        tx.announce(words, LiveRegion::Polite);
    }

    /// Gives the pane the keys.
    fn to_pane(&self, s: &mut S, tx: &mut Tx) {
        let key = format!("{}/pane", self.state(s).key());
        tx.focus(key, tx.by_keys());
    }

    /// Lets the host do something and shows what became of it. It says whether something changed.
    fn hand_over(
        &self,
        s: &mut S,
        edit: GraphEdit<ChangeOf<Self::State>>,
        steady: Option<Id>,
        tx: &mut Tx,
    ) -> bool {
        tx.instant();
        let state = self.state(s);
        state.board_mut().still(tx);
        let before = state.model().clone();
        let selected = state.subject();
        let steady = steady.and_then(|id| {
            let room = state.room(&Subject::Part(id.clone()))?;
            Some((id, state.board().place(corner(room))))
        });
        self.edit(s, edit, tx);
        let state = self.state(s);
        if *state.model() == before {
            return false;
        }
        state.settle(steady, self.kit(), tx);
        if selected.is_some() && state.subject().is_none() {
            self.lost(s, tx);
        }
        true
    }

    /// Gives a change to the host. It says whether the host made it.
    fn propose(&self, s: &mut S, change: ChangeOf<Self::State>, said: String, tx: &mut Tx) -> bool {
        let state = self.state(s);
        let steady = state.steady(Some(&change));
        let follow = state.follow(&change);
        if !self.hand_over(s, GraphEdit::Proposed(change), steady, tx) {
            self.say(self.words().refused, tx);
            return false;
        }
        self.say(said, tx);
        if let Some(next) = follow {
            self.select(s, next, tx);
        }
        true
    }

    fn step(&self, s: &mut S, redo: bool, tx: &mut Tx) {
        let state = self.state(s);
        if !state.edits().steps[usize::from(redo)] {
            return;
        }
        let steady = state.steady(None);
        let edit = if redo {
            GraphEdit::Redo
        } else {
            GraphEdit::Undo
        };
        if self.hand_over(s, edit, steady, tx) {
            let words = self.words();
            self.say(if redo { words.redone } else { words.undone }, tx);
        }
    }

    /// Opens the box for a name.
    fn start_naming(&self, s: &mut S, subject: Subject, tx: &mut Tx) {
        tx.instant();
        let words = self.words();
        let state = self.state(s);
        state.board_mut().still(tx);
        let texts = state.texts(&subject, &words);
        let key = format!("{}/name/0", state.key());
        let edits = state.edits_mut();
        edits.choosing = None;
        edits.naming = Some(Naming::new(subject, texts));
        tx.focus(key, false);
    }

    /// Takes what was typed. A name that is empty or the same changes nothing.
    fn take_name(&self, s: &mut S, tx: &mut Tx) {
        let words = self.words();
        let state = self.state(s);
        let Some(naming) = state.edits_mut().naming.take() else {
            return;
        };
        tx.instant();
        let (subject, texts) = naming.typed();
        let [name, second] = texts.map(|text| text.trim().to_owned());
        let has_second = state.second(&subject, &words).is_some();
        let second = has_second.then_some(second.as_str());
        let change = state.named(&subject, &name, second);
        self.to_pane(s, tx);
        if let Some(change) = change {
            let said = match subject {
                Subject::Part(_) | Subject::Link(_) => words.renamed,
                Subject::New(_) | Subject::NewGroup(_) => words.added,
            };
            self.propose(s, change, fill(&said, &[("name", &name)]), tx);
        }
    }

    fn drop_name(&self, s: &mut S, tx: &mut Tx) {
        tx.instant();
        self.state(s).edits_mut().naming = None;
        self.to_pane(s, tx);
    }

    /// Opens the choice of a target for the selected part.
    fn start_choosing(&self, s: &mut S, purpose: Purpose, tx: &mut Tx) {
        let state = self.state(s);
        let Some(from) = state.chosen() else {
            return;
        };
        tx.instant();
        state.board_mut().still(tx);
        let key = format!("{}/choice/find", state.key());
        let edits = state.edits_mut();
        edits.naming = None;
        edits.choosing = Some(Choosing {
            purpose,
            from,
            find: TextEdit::new(""),
            page: 0,
        });
        tx.focus(key, false);
    }

    fn end_choosing(&self, s: &mut S, tx: &mut Tx) {
        tx.instant();
        let state = self.state(s);
        state.board_mut().still(tx);
        state.edits_mut().choosing = None;
        self.to_pane(s, tx);
    }

    /// Takes a target from the list or the drawing.
    fn take_choice(&self, s: &mut S, to: Option<Id>, tx: &mut Tx) {
        let state = self.state(s);
        let Some(choosing) = &state.edits().choosing else {
            return;
        };
        let (purpose, from) = (choosing.purpose, choosing.from.clone());
        let spot = match (purpose, to) {
            (Purpose::Place, to) => Spot::Within(to),
            (_, Some(to)) => Spot::End(to),
            (_, None) => return,
        };
        self.end_choosing(s, tx);
        self.place(s, purpose, &from, &spot, tx);
    }

    /// Proposes what a drop or a choice means.
    fn place(&self, s: &mut S, purpose: Purpose, from: &Id, spot: &Spot, tx: &mut Tx) {
        let words = self.words();
        let state = self.state(s);
        let Some(change) = state.placed(purpose, from, spot) else {
            return;
        };
        let name = state.name_of(from);
        let said = match (purpose, spot) {
            (Purpose::Place, _) => fill(&words.moved, &[("name", &name)]),
            (_, Spot::End(to)) => {
                let text = if purpose == Purpose::Link {
                    &words.linked
                } else {
                    &words.unlinked
                };
                fill(text, &[("from", &name), ("to", &state.name_of(to))])
            }
            _ => return,
        };
        self.propose(s, change, said, tx);
    }

    fn delete(&self, s: &mut S, tx: &mut Tx) -> bool {
        let words = self.words();
        let Some((change, name)) = self.state(s).removed(&words) else {
            return false;
        };
        let said = fill(&words.removed, &[("name", &name)]);
        self.propose(s, change, said, tx);
        true
    }

    fn act(&self, s: &mut S, doing: Doing<ChangeOf<Self::State>>, tx: &mut Tx) {
        match doing {
            Doing::Name(subject) => self.start_naming(s, subject, tx),
            Doing::Choose(purpose) => self.start_choosing(s, purpose, tx),
            Doing::Change(change, said) => {
                self.propose(s, change, said, tx);
            }
        }
    }

    /// The keys of editing. `None` leaves the key to the view.
    fn edit_key(&self, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> Option<bool> {
        let state = self.state(s);
        if state.edits().naming.is_some() {
            // The box has the keys.
            return Some(false);
        }
        if let Some(done) = self.step_key(s, event, tx) {
            return Some(done);
        }
        let mods = event.mods;
        let state = self.state(s);
        if mods.alt && !mods.ctrl && !mods.cmd && !mods.shift {
            let by = match event.key {
                Key::Left => [-1.0, 0.0],
                Key::Right => [1.0, 0.0],
                Key::Up => [0.0, -1.0],
                Key::Down => [0.0, 1.0],
                _ => return None,
            };
            let name = state.name_of(&state.chosen()?);
            if let Some(change) = state.stepped(by) {
                let said = fill(&self.words().moved, &[("name", &name)]);
                self.propose(s, change, said, tx);
            }
            return Some(true);
        }
        if mods.ctrl || mods.cmd || mods.alt || mods.shift {
            return None;
        }
        match event.key {
            Key::Escape if state.edits().choosing.is_some() => self.end_choosing(s, tx),
            Key::Function(2) => {
                let subject = state.subject()?;
                self.start_naming(s, subject, tx);
            }
            Key::Insert => {
                let near = state.chosen();
                self.start_naming(s, Subject::New(near), tx);
            }
            Key::Delete | Key::Backspace => return self.delete(s, tx).then_some(true),
            _ => return None,
        }
        Some(true)
    }

    /// The keys for the steps back and forth.
    fn step_key(&self, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> Option<bool> {
        let redo = if event.is_command('z') {
            event.mods.shift
        } else if event.is_command('y') {
            true
        } else {
            return None;
        };
        self.step(s, redo, tx);
        Some(true)
    }

    /// Takes a drag on the pane where it moves a part or draws a link.
    fn grab(&self, s: &mut S, drag: &Drag, tx: &mut Tx) -> bool {
        let state = self.state(s);
        let here = state.board().content([drag.x, drag.y]);
        match drag.phase {
            Phase::Down => {
                state.edits_mut().carried = None;
                if state.edits().naming.is_some() {
                    self.take_name(s, tx);
                    return true;
                }
                if state.edits().choosing.is_some() {
                    return false;
                }
                let on_handle = handle(state, self.kit())
                    .is_some_and(|[x, y]| (x - drag.x).hypot(y - drag.y) <= reach(self.kit()));
                let chosen = state.chosen();
                let id = if on_handle {
                    chosen
                } else {
                    let hit = state.part_at(here, self.slack() / state.board().scale());
                    // A finger that moves over the drawing pans it, other than on what is selected.
                    hit.filter(|hit| !drag.touch || chosen.as_ref() == Some(hit))
                };
                let Some(id) = id else {
                    return false;
                };
                state.edits_mut().carried = Some(Carried {
                    id,
                    link: on_handle,
                    from: here,
                    at: here,
                    moved: false,
                    landing: None,
                });
                true
            }
            Phase::Move => {
                let Some(mut carried) = state.edits_mut().carried.take() else {
                    return false;
                };
                carried.moved |= drag.dx.hypot(drag.dy) >= DRAG_THRESHOLD;
                if carried.moved {
                    tx.instant();
                    self.follow_edge(s, drag, tx);
                    let state = self.state(s);
                    carried.at = state.board().content([drag.x, drag.y]);
                    self.land(s, &mut carried);
                }
                self.state(s).edits_mut().carried = Some(carried);
                true
            }
            Phase::Up => {
                let Some(carried) = state.edits_mut().carried.take() else {
                    return false;
                };
                tx.instant();
                if drag.cancelled() {
                    return true;
                }
                if !carried.moved {
                    let twice = drag.clicks == 2;
                    if !carried.link {
                        self.tapped(s, Tap { at: here, twice }, tx);
                    }
                    return true;
                }
                let Some(landing) = carried.landing else {
                    return true;
                };
                if !landing.fits {
                    self.say(self.words().refused, tx);
                    return true;
                }
                let purpose = if carried.link {
                    Purpose::Link
                } else {
                    Purpose::Place
                };
                self.place(s, purpose, &carried.id, &landing.spot, tx);
                // What was moved is what the user works on.
                let state = self.state(s);
                if !carried.link && state.chosen().as_ref() != Some(&carried.id) {
                    self.select(s, Some(carried.id), tx);
                }
                true
            }
        }
    }

    /// Lets the drawing follow while something is held near the edge of the pane.
    fn follow_edge(&self, s: &mut S, drag: &Drag, tx: &mut Tx) {
        let layout = measures(self.kit());
        let (edge, step) = (layout.space.section, layout.space.control);
        let by = [(drag.x, drag.w), (drag.y, drag.h)].map(|(at, far)| {
            if far < 4.0 * edge {
                0.0
            } else if at < edge {
                step
            } else if at > far - edge {
                -step
            } else {
                0.0
            }
        });
        if by != [0.0; 2] {
            self.state(s).board_mut().nudge(by, tx);
        }
    }

    /// Finds where what is held would land, and asks the model where that is another place.
    fn land(&self, s: &mut S, carried: &mut Carried) {
        let words = self.words();
        let state = self.state(s);
        let old = carried.landing.take();
        let Some(mut landing) = state.landing(carried, &words) else {
            return;
        };
        landing.fits = match &landing.spot {
            Spot::At(_) => true,
            spot => match old.filter(|old| old.spot == *spot) {
                Some(old) => old.fits,
                None => {
                    let purpose = if carried.link {
                        Purpose::Link
                    } else {
                        Purpose::Place
                    };
                    let change = state.placed(purpose, &carried.id, spot);
                    change.is_some_and(|change| state.model().clone().apply(&change).is_ok())
                }
            },
        };
        if !landing.fits {
            landing.said = words.refused;
        }
        carried.landing = Some(landing);
    }

    /// A press on the drawing while a target is chosen. It says whether that took it.
    fn choose_at(&self, s: &mut S, at: [f32; 2], tx: &mut Tx) -> bool {
        let state = self.state(s);
        let Some(choosing) = &state.edits().choosing else {
            return false;
        };
        let targets = state.targets(choosing.purpose, &choosing.from);
        let hit = state.part_at(at, self.slack() / state.board().scale());
        match hit {
            Some(id) if targets.contains(&Some(id.clone())) => self.take_choice(s, Some(id), tx),
            _ => self.say(self.words().refused, tx),
        }
        true
    }

    /// A handler for a button.
    fn press(&self, f: impl Fn(&Self, &mut S, &mut Tx) + 'static) -> TxHandler {
        let hand = self.clone();
        TxHandler::new(move |s: &mut S, tx: &mut Tx| f(&hand, s, tx))
    }

    /// What the pane asks before it pans.
    fn grabs(&self) -> super::board::Grab<S> {
        let hand = self.clone();
        Rc::new(move |s: &mut S, drag: &Drag, tx: &mut Tx| hand.grab(s, drag, tx))
    }
}

/// How far beside a dot or line a press still means it: a finger is wide, a pointer is not.
pub(super) fn slack(kit: &Kit, pointer: f32) -> f32 {
    if kit.touch_controls() {
        measures(kit).size.touch / 2.0
    } else {
        pointer
    }
}
