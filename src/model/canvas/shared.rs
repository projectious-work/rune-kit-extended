//! Drawing together: a canvas that several people change at the same time, on the ground of
//! [`Shared`](crate::model::base::Shared), and the changes of one step as a value.
//!
//! A change names the elements and which of their parts it sets: the place, the look, the text and so on.
//! So two people can move and color the same element at the same time, and both count. Where both set
//! the same part, the later one in the common order counts for everyone. The inside of a list, a table and
//! a mind map is no single part: there the entries and their fields, the cells and the topics count each
//! for itself.

mod diff;
mod spot;
#[cfg(test)]
mod tests;
mod text;

use std::collections::{BTreeSet, HashMap, HashSet};
use std::rc::Rc;

use super::connect::settle;
use super::drawing::{Canvas, CanvasImage, ELEMENTS};
use super::element::{CanvasColor, Element, Form};
use super::merge::{Wins, entries, merged, records};
use super::records::Record;
use crate::model::base::{Id, Joint};

pub use spot::{CanvasSpot, read_spot, write_spot};
pub use text::{read_message, read_snapshot, write_message, write_snapshot};

/// Which parts of an element a change sets.
type Parts = u16;
const PLACE: Parts = 1;
const FORM: Parts = 1 << 1;
const LOOK: Parts = 1 << 2;
const LABEL: Parts = 1 << 3;
const GROUPS: Parts = 1 << 4;
const FRAME: Parts = 1 << 5;
const EXTRA: Parts = 1 << 6;
const ALL: Parts = (1 << 7) - 1;
/// The element is new. It is not one of its parts.
const NEW: Parts = 1 << 7;

/// The parts in which two elements differ.
fn differing(a: &Element, b: &Element) -> Parts {
    // Without `..`, so that a new field is not forgotten.
    let Element {
        id: _,
        form,
        area,
        angle,
        look,
        label,
        groups,
        frame,
        locked,
        link,
        seed,
    } = a;
    let mut parts = 0;
    let mut add = |differs: bool, part: Parts| parts |= if differs { part } else { 0 };
    add(*area != b.area || *angle != b.angle, PLACE);
    add(*form != b.form, FORM);
    add(*look != b.look, LOOK);
    add(*label != b.label, LABEL);
    add(*groups != b.groups, GROUPS);
    add(*frame != b.frame, FRAME);
    let extra = *locked != b.locked || *link != b.link || *seed != b.seed;
    add(extra, EXTRA);
    // The box of a line comes from its points, so they stay together.
    let drawn = |form: &Form| matches!(form, Form::Line(_) | Form::Pen(_));
    if parts & (PLACE | FORM) != 0 && (drawn(form) || drawn(&b.form)) {
        parts |= PLACE | FORM;
    }
    parts
}

/// Puts parts of one element into another.
fn take(into: &mut Element, from: &Element, parts: Parts) {
    let has = |part: Parts| parts & part != 0;
    if has(PLACE) {
        (into.area, into.angle) = (from.area, from.angle);
    }
    if has(FORM) {
        into.form = from.form.clone();
    }
    if has(LOOK) {
        into.look = from.look;
    }
    if has(LABEL) {
        into.label.clone_from(&from.label);
    }
    if has(GROUPS) {
        into.groups.clone_from(&from.groups);
    }
    if has(FRAME) {
        into.frame.clone_from(&from.frame);
    }
    if has(EXTRA) {
        (into.locked, into.seed) = (from.locked, from.seed);
        into.link.clone_from(&from.link);
    }
}

/// Where an element goes in the order: right above the one, else right below the other, else on top.
#[derive(Clone, Debug, Default, PartialEq)]
struct Place {
    above: Option<Id>,
    below: Option<Id>,
}

/// What a change does with one element.
#[derive(Clone, Debug, PartialEq)]
struct Part {
    /// The element as a whole, also what the change does not set.
    element: Rc<Element>,
    /// The element before the change, where the inside of its object changes.
    was: Option<Rc<Element>>,
    parts: Parts,
    /// Its new place in the order. Elements with the same place follow each other as they stand here.
    place: Option<Place>,
}

impl Part {
    /// Whether it takes an entry out of its list that someone else has changed since.
    fn takes_other(&self, here: &HashMap<&Id, &Element>) -> bool {
        let lists = self.was.as_deref().zip(here.get(&self.element.id));
        lists.is_some_and(|(was, now)| {
            let [was, new, now] = [was, &self.element, now].map(records);
            let new: HashSet<&Id> = new.iter().map(|record| &record.id).collect();
            let gone = was.iter().filter(|record| !new.contains(&record.id));
            let gone: HashMap<&Id, &Record> = gone.map(|record| (&record.id, record)).collect();
            let known = now.iter().filter_map(|now| Some((now, gone.get(&now.id)?)));
            { known }.any(|(now, was)| now.values != was.values)
        })
    }

    /// Puts what it sets into an element, but for the parts of `own`, which the user has changed.
    fn take(&self, into: &mut Element, own: Parts, wins: Wins) {
        let mut parts = self.parts & ALL & !own;
        if let Some(was) = self.was.as_ref().filter(|_| self.parts & FORM != 0) {
            parts &= !FORM;
            // Something else by now, or beyond a limit: then it stays as it is.
            if let Some(form) = merged([was, &self.element, into], wins) {
                into.form = form;
            }
        }
        take(into, &self.element, parts);
        if !into.takes_label() {
            into.label = None;
        }
    }

    /// What remains of it to take a step back, after someone else changed the inside of the same object.
    fn rebase(&mut self, theirs: &Part) {
        let both = self.was.as_ref().zip(theirs.was.as_ref());
        let rebased = both.and_then(|(was, before)| {
            let on = |own: &Element| {
                let mut own = own.clone();
                own.form = merged([before, &theirs.element, &own], Wins::Back)?;
                Some(Rc::new(own))
            };
            on(was).zip(on(&self.element))
        });
        match rebased {
            Some((was, new)) if was.form != new.form => {
                self.was = Some(was);
                self.element = new;
            }
            _ => {
                self.was = None;
                self.parts &= !FORM;
            }
        }
    }

    /// The element, and those that it wants to stand beside.
    fn names(&self) -> impl Iterator<Item = &Id> {
        let beside = self
            .place
            .iter()
            .flat_map(|p| p.above.iter().chain(&p.below));
        beside.chain([&self.element.id])
    }
}

/// What a change does.
#[derive(Clone, Debug, Default, PartialEq)]
struct Step {
    gone: Vec<Id>,
    /// Where the step brings something too, those that go, as it knew them: a note that someone else has
    /// written on since does not become an entry with the old text.
    left: Vec<Rc<Element>>,
    elements: Vec<Part>,
    ground: Option<Option<CanvasColor>>,
    slides: Option<Vec<Id>>,
    notes: Vec<(Id, String)>,
    left_out: Vec<(Id, bool)>,
    images: Vec<(Id, CanvasImage)>,
}

impl Step {
    fn is_empty(&self) -> bool {
        *self == Step::default()
    }
}

/// What one step changed on a canvas: elements that are new, different or gone, their order, the ground,
/// the slides and the pictures. [`Shared`](crate::model::base::Shared) brings those of several people
/// together, and [`write_message`] writes them for the network.
///
/// A copy costs little.
///
/// ```
/// # use rune_kit_extended::model::base::{Id, Shared};
/// # use rune_kit_extended::model::canvas::{Canvas, CanvasChange, Element, Form};
/// # fn main() -> Result<(), rune_kit_extended::model::base::ModelError> {
/// let [mut ann, mut ben] = ["ann", "ben"].map(|name| Shared::new(Id::new(name), Canvas::new()));
///
/// let mut drawing = ann.data().clone();
/// drawing.add(Element::new(Id::new("box"), Form::Rectangle, [0.0, 0.0, 80.0, 40.0]))?;
/// if let Some(change) = CanvasChange::between(ann.data(), &drawing) {
///     ann.change(change, false);
/// }
/// let message = ann.outgoing().expect("there is something to tell");
/// ann.receive(message.clone());
/// ben.receive(message);
/// assert_eq!(ann.data(), ben.data());
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct CanvasChange(Rc<Step>);

/// What the ends of an arrow hold on to.
fn ends(element: &Element) -> impl Iterator<Item = &Id> {
    let line = match &element.form {
        Form::Line(line) => Some(line),
        _ => None,
    };
    let ends = line.into_iter().flat_map(|line| line.ends.iter().flatten());
    ends.map(|end| &end.to)
}

/// What a step takes away and what it brings: elements, and entries of lists with the element of the list.
type Sides<'a> = [BTreeSet<(Option<&'a Id>, &'a Id)>; 2];

impl Step {
    fn sides(&self) -> Sides<'_> {
        let mut gone: BTreeSet<_> = self.gone.iter().map(|id| (None, id)).collect();
        let new = self.elements.iter().filter(|part| part.parts & NEW != 0);
        let mut new: BTreeSet<_> = new.map(|part| (None, &part.element.id)).collect();
        for part in &self.elements {
            let Some(was) = part.was.as_ref().filter(|_| part.parts & FORM != 0) else {
                continue;
            };
            let id = Some(&part.element.id);
            let [old, now] = [was, &part.element].map(|e| entries(e).collect::<HashSet<_>>());
            gone.extend(old.difference(&now).map(|entry| (id, *entry)));
            new.extend(now.difference(&old).map(|entry| (id, *entry)));
        }
        [gone, new]
    }

    /// Whether it moves something, such as a note that becomes an entry of a list, and only one half of
    /// that could be done here. The other half alone would lose it or have it twice.
    fn is_torn(&self, canvas: &Canvas) -> bool {
        let [gone, new] = self.sides();
        if gone.is_empty() || new.is_empty() {
            return false;
        }
        let here: HashMap<&Id, &Element> = canvas.elements().map(|e| (&e.id, e)).collect();
        let from: HashSet<&Id> = gone.iter().filter_map(|(list, _)| *list).collect();
        let mut there: HashSet<(Option<&Id>, &Id)> = here.keys().map(|id| (None, *id)).collect();
        for list in from.iter().filter_map(|id| here.get(id)) {
            there.extend(entries(list).map(|entry| (Some(&list.id), entry)));
        }
        if !gone.iter().all(|one| there.contains(one)) {
            return true;
        }
        let other = |was: &Rc<Element>| {
            let line = matches!(was.form, Form::Line(_) | Form::Pen(_));
            let now = here.get(&was.id);
            !line && now.is_some_and(|now| now.form != was.form || now.label != was.label)
        };
        if self.left.iter().any(other) || self.elements.iter().any(|p| p.takes_other(&here)) {
            return true;
        }
        let added = new.iter().filter(|(list, _)| list.is_none()).count();
        let brings: HashSet<&Id> = new.iter().filter_map(|(list, _)| *list).collect();
        let mut lists = self.elements.iter();
        let refuses = |part: &Part| {
            let list = here.get(&part.element.id).zip(part.was.as_ref());
            list.is_none_or(|(e, was)| merged([was, &part.element, e], Wins::Change).is_none())
        };
        here.len() + added > ELEMENTS + self.gone.len()
            || lists.any(|part| brings.contains(&part.element.id) && refuses(part))
    }
}

impl CanvasChange {
    /// The elements that it adds, changes or removes.
    pub fn elements(&self) -> impl Iterator<Item = &Id> {
        let there = self.0.elements.iter().map(|part| &part.element.id);
        there.chain(&self.0.gone)
    }

    /// The elements that it removes.
    pub(crate) fn gone(&self) -> &[Id] {
        &self.0.gone
    }

    /// Makes the change. With `mine`, the drawing before what the user is just doing, the parts that they
    /// have changed since then stay as they are, and what they have changed does not go. Whether
    /// anything is different.
    pub(crate) fn put(&self, canvas: &mut Canvas, mine: Option<&Canvas>) -> bool {
        let old: HashMap<&Id, &Rc<Element>> = mine
            .into_iter()
            .flat_map(|old| old.shared())
            .map(|element| (&element.id, element))
            .collect();
        let own = |element: &Rc<Element>| match old.get(&element.id) {
            Some(old) if !Rc::ptr_eq(old, element) => differing(old, element),
            _ => 0,
        };
        let wins = if mine.is_some() {
            Wins::Now
        } else {
            Wins::Change
        };
        let step = &*self.0;
        let gone: HashSet<&Id> = step.gone.iter().collect();
        let gone = canvas.shared().iter().filter(|e| gone.contains(&e.id));
        let gone: Vec<Id> = gone.filter(|e| own(e) == 0).map(|e| e.id.clone()).collect();
        let mut changed = !gone.is_empty();
        if changed {
            canvas.remove(&gone);
        }
        // Only what the change names, because a drawing can be large.
        let named: HashSet<&Id> = step.elements.iter().flat_map(Part::names).collect();
        let here = canvas.shared().iter().filter(|e| named.contains(&e.id));
        let here: HashMap<&Id, &Rc<Element>> = here.map(|e| (&e.id, e)).collect();
        let mut set: HashMap<&Id, Rc<Element>> = HashMap::new();
        let mut placed = Placed::default();
        let mut moved: Vec<Id> = Vec::new();
        let mut room = ELEMENTS.saturating_sub(canvas.shared().len());
        for part in &step.elements {
            let id = &part.element.id;
            let new = match here.get(id) {
                Some(element) => {
                    let mut new = Rc::clone(element);
                    part.take(Rc::make_mut(&mut new), own(element), wins);
                    // One and the same element is drawn once only.
                    if new == **element {
                        Rc::clone(element)
                    } else if *new == *part.element {
                        Rc::clone(&part.element)
                    } else {
                        new
                    }
                }
                // What is gone stays gone, unless a step brings it back.
                None if part.parts & NEW == 0 || old.contains_key(id) || room == 0 => continue,
                None => {
                    room -= 1;
                    Rc::clone(&part.element)
                }
            };
            let object = matches!(new.form, Form::Object(_));
            let place = part.parts & (PLACE | NEW) != 0 || (part.parts & FORM != 0 && !object);
            if place {
                moved.push(id.clone());
            }
            if let Some(place) = &part.place {
                placed.add(id, place, |id| here.contains_key(id));
            } else if !here.contains_key(id) {
                placed.top.push(id);
            }
            set.insert(id, new);
        }
        if !set.is_empty() {
            changed |= placed.lay(canvas, &mut set);
            loosen(canvas, &step.elements);
            settle(canvas, &moved);
            let objects = |part: &Part| matches!(part.element.form, Form::Object(_));
            if step.elements.iter().any(objects) {
                canvas.mark_lists();
            }
        }
        self.put_rest(canvas, mine) || changed
    }

    fn put_rest(&self, canvas: &mut Canvas, mine: Option<&Canvas>) -> bool {
        let step = &*self.0;
        let deck = canvas.deck.clone();
        let ground = canvas.ground;
        let mut pictures = false;
        if let Some(new) = step.ground
            && mine.is_none_or(|old| old.ground == canvas.ground)
        {
            canvas.ground = new;
        }
        if let Some(order) = &step.slides {
            let _ = canvas.deck.set_order(order.clone());
        }
        for (id, notes) in &step.notes {
            // Beyond the limit of all notes together, the former ones stay.
            let _ = canvas.deck.set_notes(id.clone(), notes.as_str());
        }
        for (id, out) in &step.left_out {
            canvas.deck.leave_out(id.clone(), *out);
        }
        for (id, image) in &step.images {
            if canvas.image(id).is_none() {
                pictures |= canvas.add_image(id.clone(), image.clone()).is_ok();
            }
        }
        pictures || canvas.ground != ground || canvas.deck != deck
    }
}

/// Takes out of changed elements what holds on to something that is not there.
fn loosen(canvas: &mut Canvas, changed: &[Part]) {
    let changed: HashSet<&Id> = changed.iter().map(|part| &part.element.id).collect();
    let changed = canvas.elements().filter(|e| changed.contains(&e.id));
    let holding: Vec<&Element> = changed
        .filter(|e| e.frame.is_some() || ends(e).next().is_some())
        .collect();
    if holding.is_empty() {
        return;
    }
    let wanted = holding.iter().flat_map(|e| ends(e).chain(&e.frame));
    let wanted: HashSet<&Id> = wanted.collect();
    let there = canvas.elements().filter(|e| wanted.contains(&e.id));
    let there: HashMap<Id, bool> = there
        .map(|e| (e.id.clone(), matches!(e.form, Form::Frame(_))))
        .collect();
    let ids: Vec<Id> = holding.iter().map(|e| e.id.clone()).collect();
    canvas.change(&ids, |element| {
        element.frame.take_if(|id| there.get(id) != Some(&true));
        if let Form::Line(line) = &mut element.form {
            for end in &mut line.ends {
                end.take_if(|end| !there.contains_key(&end.to));
            }
        }
    });
}

/// The elements that go to another place in the order.
#[derive(Default)]
struct Placed<'a> {
    all: HashSet<&'a Id>,
    above: HashMap<&'a Id, Vec<&'a Id>>,
    below: HashMap<&'a Id, Vec<&'a Id>>,
    top: Vec<&'a Id>,
}

impl<'a> Placed<'a> {
    fn add(&mut self, id: &'a Id, place: &'a Place, there: impl Fn(&Id) -> bool) {
        self.all.insert(id);
        let above = place.above.as_ref().filter(|id| there(id));
        let below = place.below.as_ref().filter(|id| there(id));
        match (above, below) {
            // What was on top goes on top, also of what others put there meanwhile.
            _ if place.below.is_none() => self.top.push(id),
            (Some(above), _) => self.above.entry(above).or_default().push(id),
            (_, Some(below)) => self.below.entry(below).or_default().push(id),
            _ => self.top.push(id),
        }
    }

    /// Puts the changed elements into the canvas, in their new order. Whether anything is different.
    fn lay(mut self, canvas: &mut Canvas, set: &mut HashMap<&Id, Rc<Element>>) -> bool {
        let old = canvas.shared();
        if self.all.is_empty() && self.top.is_empty() {
            let new = old.iter().map(|e| set.get(&e.id).unwrap_or(e));
            let new: Vec<Rc<Element>> = new.cloned().collect();
            let same = new.iter().zip(old).all(|(a, b)| Rc::ptr_eq(a, b));
            canvas.set_shared(new);
            return !same;
        }
        // An element that something goes beside, and that goes elsewhere itself, takes that along.
        let here: HashMap<&Id, &Rc<Element>> = old.iter().map(|e| (&e.id, e)).collect();
        let mut out: Vec<Rc<Element>> = Vec::with_capacity(old.len() + set.len());
        let start = old
            .iter()
            .map(|e| &e.id)
            .filter(|id| !self.all.contains(id));
        let start: Vec<&Id> = start.collect();
        let end = std::mem::take(&mut self.top);
        let mut done: HashSet<Id> = HashSet::with_capacity(old.len());
        let mut todo: Vec<(&Id, bool)> = Vec::new();
        for id in start.into_iter().chain(end) {
            todo.push((id, false));
            // What stands below, the element, what stands above, each with what stands beside it.
            while let Some((id, ready)) = todo.pop() {
                if !ready {
                    let above = self.above.remove(id).unwrap_or_default();
                    todo.extend(above.into_iter().rev().map(|id| (id, false)));
                    todo.push((id, true));
                    let below = self.below.remove(id).unwrap_or_default();
                    todo.extend(below.into_iter().rev().map(|id| (id, false)));
                } else if done.insert(id.clone())
                    && let Some(e) = set.get(id).or(here.get(id).copied())
                {
                    out.push(Rc::clone(e));
                }
            }
        }
        // Two that shall stand beside each other, and nowhere else, stay where they were at the end.
        let rest = old.iter().filter(|e| !done.contains(&e.id));
        let rest: Vec<Rc<Element>> = rest.map(|e| set.get(&e.id).unwrap_or(e).clone()).collect();
        out.extend(rest);
        let same = out.len() == old.len() && out.iter().zip(old).all(|(a, b)| Rc::ptr_eq(a, b));
        canvas.set_shared(out);
        !same
    }
}

impl Joint for Canvas {
    type Change = CanvasChange;

    fn apply(&mut self, change: &CanvasChange) -> bool {
        !change.0.is_torn(self) && change.put(self, None)
    }

    fn weight(change: &CanvasChange) -> usize {
        let of = |part: &Part| match &part.element.form {
            Form::Line(line) => 1 + line.points.len(),
            Form::Pen(line) => 1 + line.points.len(),
            // A table or a mind map has records of its own.
            Form::Object(_) => 100,
            _ => 1,
        };
        let step = &change.0;
        let images = step.images.iter();
        let images = images.map(|(_, image)| 1 + image.bytes.len() / 1_000);
        let rest = step.gone.len() + step.notes.len() + step.left_out.len();
        1 + rest + images.sum::<usize>() + step.elements.iter().map(of).sum::<usize>()
    }

    fn inverse(&self, change: &CanvasChange) -> Option<CanvasChange> {
        let mut after = self.clone();
        after.apply(change);
        CanvasChange::between(&after, self)
    }

    fn kept(change: &CanvasChange, other: &CanvasChange) -> Option<CanvasChange> {
        let (own, other) = (&*change.0, &*other.0);
        let theirs: HashMap<&Id, &Part> =
            other.elements.iter().map(|p| (&p.element.id, p)).collect();
        let touched = |id: &Id| theirs.contains_key(id);
        let gone: HashSet<&Id> = other.gone.iter().collect();
        let crosses = own.gone.iter().any(touched)
            || own
                .elements
                .iter()
                .any(|p| touched(&p.element.id) || gone.contains(&p.element.id))
            || (own.ground.is_some() && other.ground.is_some())
            || (own.slides.is_some() && other.slides.is_some())
            || !(own.notes.is_empty() || other.notes.is_empty())
            || !(own.left_out.is_empty() || other.left_out.is_empty());
        if !crosses {
            return Some(change.clone());
        }
        let mut own = own.clone();
        // What someone else has worked on since does not go with the step that brought it.
        own.gone.retain(|id| !touched(id));
        own.left.retain(|element| !touched(&element.id));
        own.elements.retain_mut(|part| {
            if gone.contains(&part.element.id) {
                return false;
            }
            if let Some(theirs) = theirs.get(&part.element.id) {
                if part.parts & theirs.parts & FORM != 0 {
                    part.rebase(theirs);
                }
                part.parts &= !(theirs.parts & !FORM);
                part.place.take_if(|_| theirs.place.is_some());
            }
            part.parts != 0 || part.place.is_some()
        });
        own.ground.take_if(|_| other.ground.is_some());
        own.slides.take_if(|_| other.slides.is_some());
        own.notes
            .retain(|(id, _)| other.notes.iter().all(|(theirs, _)| theirs != id));
        own.left_out
            .retain(|(id, _)| other.left_out.iter().all(|(theirs, _)| theirs != id));
        // What belongs together, such as a card and the entry that it comes from, goes or stays as a whole.
        let [before, now] = [change.0.sides(), own.sides()];
        let moves = before.iter().all(|side| !side.is_empty());
        let whole = !own.is_empty() && !(moves && before != now);
        whole.then(|| CanvasChange(Rc::new(own)))
    }
}

/// A short text that stands for a window in the names of new elements, so that no two windows give the
/// same name. It does not show who that is. `number` is that of its last message, so that it gives other
/// names after it was opened again.
pub(crate) fn mark(site: &Id, number: u64) -> String {
    // FNV-1a.
    let bytes = site.as_str().bytes();
    let hash = bytes.fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    match number {
        0 => format!("{hash:016x}"),
        _ => format!("{hash:016x}-{number}"),
    }
}
