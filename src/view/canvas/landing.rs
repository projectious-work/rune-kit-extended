//! Notes and cards snap into a list, and entries of a list go back to the free ground or to another list.

use super::gesture::{Doing, Pointer};
use super::object::{self, Carry, Landed, Thing};
use super::state::{BESIDE, CanvasState, meet};
use super::tool::CanvasTool;
use crate::model::base::Id;
use crate::model::canvas::{Card, Element, Form, Object, Records, bounds, inside, outline, turned};

/// How near the edge of a card the pointer holds it at most, as a share of its size.
const GRIP: [f32; 2] = [0.1, 0.9];
/// The most places that are tried for a card beside its list.
const TRIES: usize = 200;

/// What the pointer holds over the drawing, drawn as cards of a list.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Landing {
    /// The list whose cards they are, and which of them.
    pub(super) looks: Id,
    pub(super) records: Vec<Id>,
    /// Where the first one floats.
    pub(super) area: [f32; 4],
    /// The list that takes them in when the pointer lets go, and what they are there.
    pub(super) target: Option<(Id, Vec<Id>)>,
}

/// What assistive technology still has to hear.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Told {
    /// A list has these new entries.
    Landed(Id, Vec<Id>),
    /// This entry became a card.
    TakenOut(String),
}

/// A card that was taken out of a list by key and still lies where it was put.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Came {
    card: Id,
    area: [f32; 4],
    list: Id,
}

fn list_in(element: &Element) -> Option<&Records> {
    match &element.form {
        Form::Object(object) => match &**object {
            Object::Records(list) => Some(list),
            _ => None,
        },
        _ => None,
    }
}

fn middle([x, y, w, h]: [f32; 4]) -> [f32; 2] {
    [x + w / 2.0, y + h / 2.0]
}

/// A point of the drawing in the points of an element from its corner.
fn within(element: &Element, at: [f32; 2]) -> [f32; 2] {
    let [x, y] = turned(at, middle(element.area), -element.angle);
    [x - element.area[0], y - element.area[1]]
}

/// How far two boxes are apart.
fn apart(a: [f32; 4], b: [f32; 4]) -> f32 {
    let by = [0, 1].map(|i| {
        let gap = (b[i] - a[i] - a[i + 2]).max(a[i] - b[i] - b[i + 2]);
        gap.max(0.0)
    });
    by[0].hypot(by[1])
}

impl CanvasState {
    /// The notes and cards among these elements as things for a list, from top to bottom. `None` where
    /// something else is among them, or something that is locked.
    fn things(&self, ids: &[Id]) -> Option<Vec<Thing>> {
        let mut found: Vec<&Element> = ids.iter().filter_map(|id| self.canvas.get(id)).collect();
        found.sort_by(|a, b| {
            let [a, b] = [a, b].map(|e| [e.area[1], e.area[0]]);
            a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1]))
        });
        let thing = |element: &Element| match &element.form {
            Form::Object(object) if !element.locked => match &**object {
                // A list would show a hidden note.
                Object::Note(note) if !self.hides(element) => Some(Thing::Note(note.clone())),
                Object::Card(card) => Some(Thing::Card(card.clone())),
                _ => None,
            },
            _ => None,
        };
        let things = found.into_iter().map(thing).collect::<Option<Vec<_>>>()?;
        (!things.is_empty()).then_some(things)
    }

    /// Whether what is chosen could go into a list by key.
    pub(super) fn can_land(&self) -> bool {
        self.things(&self.chosen).is_some() && self.nearest().is_some()
    }

    /// The list at a point of the drawing, unless another object covers it there.
    fn list_at(&self, at: [f32; 2], without: &[Id]) -> Option<&Element> {
        let mut objects = self.canvas.elements().rev().filter(|e| {
            let object = matches!(e.form, Form::Object(_) | Form::Image(_));
            object && !without.contains(&e.id)
        });
        let found = objects.find(|e| inside(at, &outline(e).0))?;
        (!found.locked && list_in(found).is_some()).then_some(found)
    }

    /// What a list would be with these things at a point of the drawing, or at its end.
    fn landed(&self, element: &Element, at: Option<[f32; 2]>, things: &[Thing]) -> Option<Landed> {
        let list = list_in(element)?;
        let size = [element.area[2], element.area[3]];
        let at = at.map(|at| within(element, at));
        object::land(list, size, self.theme.get()?, at, things)
    }

    /// Gives a list what it took in.
    fn take_in(&mut self, id: &Id, landed: &Landed) {
        self.canvas.change(std::slice::from_ref(id), |element| {
            element.form = Form::Object(Box::new(Object::Records(landed.list.clone())));
            if let Some([w, h]) = landed.size {
                // The corner stays, also of a list that is turned.
                let [x, y, old_w, old_h] = element.area;
                let old = [x + old_w / 2.0, y + old_h / 2.0];
                let [mx, my] = turned([x + w / 2.0, y + h / 2.0], old, element.angle);
                element.area = [mx - w / 2.0, my - h / 2.0, w, h];
            }
        });
    }

    /// While notes and cards move: shows what the list at the pointer would be with them. `from` is where
    /// the pointer took them.
    pub(super) fn pull_in(&mut self, from: [f32; 2], p: &Pointer) {
        self.landing = None;
        // Alt copies, and Ctrl or Command keeps things from snapping.
        if p.alt || p.cmd {
            return;
        }
        let ids = self.chosen.clone();
        let Some(things) = self.things(&ids) else {
            return;
        };
        let Some(target) = self.list_at(p.at, &ids).map(|e| e.id.clone()) else {
            return;
        };
        // The pointer holds the card at the same part as the element.
        let taken = (self.before.as_ref()).and_then(|before| {
            let all = ids.iter().filter_map(|id| before.get(id));
            let held = |e: &&Element| inside(from, &outline(e).0);
            all.rev().find(held).cloned()
        });
        let share = taken.map_or([0.5; 2], |element| {
            let at = within(&element, from);
            let size = [element.area[2], element.area[3]];
            [0, 1].map(|i| (at[i] / size[i].max(1.0)).clamp(GRIP[0], GRIP[1]))
        });
        let Some(element) = self.canvas.get(&target) else {
            return;
        };
        // The size of a card does not depend on the place, but the place on the middle of the card.
        let Some(first) = self.landed(element, Some(p.at), &things) else {
            return;
        };
        let [w, h] = first.card;
        let area = [p.at[0] - share[0] * w, p.at[1] - share[1] * h, w, h];
        let landed = self.landed(element, Some(middle(area)), &things);
        let landed = landed.unwrap_or(first);
        self.take_in(&target, &landed);
        self.canvas.remove(&ids);
        self.guides.clear();
        self.landing = Some(Landing {
            looks: target.clone(),
            records: landed.records.clone(),
            area,
            target: Some((target, landed.records)),
        });
    }

    /// After the pointer let go of notes and cards: the list has them, if they were over one.
    pub(super) fn let_in(&mut self) {
        if let Some((list, records)) = self.landing.take().and_then(|landing| landing.target) {
            self.chosen = vec![list.clone()];
            self.inside = None;
            self.told = Some(Told::Landed(list, records));
        }
    }

    /// The nearest list for what is chosen. A card that was just taken out of a list goes on to another
    /// one, if there is one.
    fn nearest(&self) -> Option<Id> {
        let own = CanvasState::box_of(self.picked())?;
        let lists: Vec<&Element> = (self.canvas.elements().rev())
            .filter(|e| !e.locked && list_in(e).is_some())
            .collect();
        let came = self.came.as_ref().filter(|came| {
            let still = |e: &Element| e.area == came.area;
            let there = self.canvas.get(&came.card).is_some_and(still);
            there && self.chosen == [came.card.clone()] && lists.len() > 1
        });
        let others = lists
            .iter()
            .filter(|e| came.is_none_or(|came| came.list != e.id));
        let far = |e: &&&Element| {
            let area = bounds(e);
            let [a, b] = [middle(own), middle(area)];
            (apart(own, area), (a[0] - b[0]).hypot(a[1] - b[1]))
        };
        let nearest = others.min_by(|a, b| {
            let (a, b) = (far(a), far(b));
            a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1))
        });
        nearest.map(|e| e.id.clone())
    }

    /// Puts the chosen notes and cards into the nearest list as one step, and goes into it, so that the
    /// keys move them on.
    pub(super) fn land(&mut self) -> bool {
        let ids = self.chosen.clone();
        let Some((things, target)) = self.things(&ids).zip(self.nearest()) else {
            return false;
        };
        let landed = (self.canvas.get(&target)).and_then(|e| self.landed(e, None, &things));
        let Some(landed) = landed else {
            return false;
        };
        let before = self.canvas.clone();
        self.take_in(&target, &landed);
        self.canvas.remove(&ids);
        self.commit(before);
        self.came = None;
        self.inside = None;
        self.enter(&target);
        self.reveal(&target);
        if let Some(first) = landed.records.first() {
            object::choose(&mut self.inner.records, &landed.list, first.clone());
        }
        self.told = Some(Told::Landed(target, landed.records));
        true
    }

    /// What becomes of a record that leaves the list in which the user is. Gives whether something was
    /// done.
    pub(super) fn carry(&mut self, carry: &Carry) -> bool {
        match carry {
            Carry::Hold {
                record,
                at,
                grip,
                size,
            } => self.hold(record, *at, *grip, *size),
            Carry::Back => self.cancel(),
            Carry::Drop => self.drop_held(),
            Carry::Aside(record) => self.take_aside(record),
        }
    }

    /// The list in which the user is.
    fn live_list(&self) -> Option<(&Element, &Records)> {
        let element = self.canvas.get(self.live.as_ref()?)?;
        Some((element, list_in(element)?))
    }

    fn hold(&mut self, record: &Id, at: [f32; 2], grip: [f32; 2], [w, h]: [f32; 2]) -> bool {
        self.renew();
        let Some((element, list)) = self.live_list() else {
            return false;
        };
        let [x, y, ..] = element.area;
        let at = turned([x + at[0], y + at[1]], middle(element.area), element.angle);
        let area = [at[0] - grip[0], at[1] - grip[1], w, h];
        let source = element.id.clone();
        let thing = list.record(record).cloned();
        let Some(thing) = thing.map(|own| Thing::Record(Box::new(list.clone()), own)) else {
            return false;
        };
        let target = self.list_at(at, std::slice::from_ref(&source));
        let landed = target.and_then(|element| {
            let landed = self.landed(element, Some(middle(area)), &[thing])?;
            Some((element.id.clone(), landed))
        });
        if self.before.is_none() {
            self.canvas.hold_names();
            self.before = Some(self.canvas.clone());
        }
        self.doing = Some(Doing::Carry);
        if let Some((id, landed)) = &landed {
            self.take_in(id, landed);
        }
        self.landing = Some(Landing {
            looks: source,
            records: vec![record.clone()],
            area,
            target: landed.map(|(id, landed)| (id, landed.records)),
        });
        true
    }

    fn drop_held(&mut self) -> bool {
        let landing = self.landing.take();
        self.doing = None;
        let before = self.before.take();
        let Some(((landing, before), record)) = (landing.zip(before))
            .and_then(|both| both.0.records.first().cloned().map(|r| (both, r)))
        else {
            return false;
        };
        let told = if let Some((list, records)) = landing.target {
            Some(Told::Landed(list, records))
        } else {
            let size = Card::USUAL;
            // The new card is a little larger than the one in the list, and lies around it.
            let [x, y] = middle(landing.area);
            let area = [x - size[0] / 2.0, y - size[1] / 2.0, size[0], size[1]];
            self.set_out(&landing.looks, &record, area)
                .map(|(_, name)| Told::TakenOut(name))
        };
        if told.is_none() {
            self.canvas = before;
            return false;
        }
        self.without(&landing.looks, &record);
        self.told = told;
        self.commit(before)
    }

    /// Takes a record out of a list.
    fn without(&mut self, list: &Id, record: &Id) {
        self.canvas.change(std::slice::from_ref(list), |element| {
            let Some(mut own) = list_in(element).cloned() else {
                return;
            };
            own.remove(record);
            element.form = Form::Object(Box::new(Object::Records(own)));
        });
    }

    /// Adds the card of a record. Gives its identity and its title.
    fn set_out(&mut self, list: &Id, record: &Id, area: [f32; 4]) -> Option<(Id, String)> {
        let list = list_in(self.canvas.get(list)?)?;
        let card = list.card_of(list.record(record)?);
        let title = card.title.clone();
        let id = self.canvas.free_id("object");
        let form = Form::Object(Box::new(Object::Card(card)));
        let element = Element::new(id.clone(), form, area);
        self.canvas.add(element).ok()?;
        self.fresh = true;
        Some((id, title))
    }

    /// Makes a card beside the list of a record, and chooses it.
    fn take_aside(&mut self, record: &Id) -> bool {
        let Some(list) = self.live.clone() else {
            return false;
        };
        self.leave();
        let Some(beside) = self.canvas.get(&list).map(bounds) else {
            return false;
        };
        let [w, h] = Card::USUAL;
        let mut area = [beside[0] + beside[2] + BESIDE, beside[1], w, h];
        for _ in 0..TRIES {
            // A frame around everything is no obstacle.
            let mut others = self.canvas.elements();
            let hit = others.find(|e| !matches!(e.form, Form::Frame(_)) && meet(bounds(e), area));
            match hit.map(bounds) {
                Some([_, y, _, high]) => area[1] = y + high + BESIDE / 2.0,
                None => break,
            }
        }
        let before = self.canvas.clone();
        let Some((id, name)) = self.set_out(&list, record, area) else {
            return false;
        };
        self.without(&list, record);
        self.commit(before);
        self.came = Some(Came {
            card: id.clone(),
            area,
            list,
        });
        self.chosen = vec![id.clone()];
        self.tool = CanvasTool::Select;
        self.reveal(&id);
        self.told = Some(Told::TakenOut(name));
        true
    }
}
