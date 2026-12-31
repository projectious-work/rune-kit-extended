//! Copies of elements: on the same canvas, to a drawing of their own, and from there onto another canvas.

use std::collections::{HashMap, HashSet};

use super::drawing::Canvas;
use super::element::{Element, Form};
use super::frames::{refit, with_framed};
use super::groups::whole_groups;
use crate::model::base::{Id, ModelError};

/// Gives new identities: always the same one for the same old one of a kind.
struct Names {
    taken: HashSet<Id>,
    next: usize,
    start: String,
}

impl Names {
    fn of(canvas: &Canvas) -> Names {
        let elements = canvas.elements();
        let taken = elements.flat_map(|e| e.groups.iter().chain([&e.id]));
        let taken = taken.chain(canvas.images().map(|(id, _)| id));
        Names {
            taken: taken.cloned().collect(),
            next: canvas.elements().len(),
            start: canvas.marked("copy"),
        }
    }

    fn fresh(&mut self) -> Id {
        loop {
            self.next += 1;
            let id = Id::new(format!("{}-{}", self.start, self.next));
            if self.taken.insert(id.clone()) {
                return id;
            }
        }
    }

    fn all<'a>(&mut self, ids: impl Iterator<Item = &'a Id>) -> HashMap<Id, Id> {
        let mut out = HashMap::new();
        for id in ids {
            if !out.contains_key(id) {
                out.insert(id.clone(), self.fresh());
            }
        }
        out
    }
}

/// Lets go of what is not known any more.
fn loosen(element: &mut Element, known: impl Fn(&Id) -> bool) {
    if let Form::Line(line) = &mut element.form {
        for end in &mut line.ends {
            if end.as_ref().is_some_and(|end| !known(&end.to)) {
                *end = None;
            }
        }
    }
}

/// Adds elements under new names, moved. `renews` says which groups are copied; copies stay in the others.
fn add(
    canvas: &mut Canvas,
    names: &mut Names,
    elements: &[&Element],
    by: [f32; 2],
    renews: impl Fn(&Id) -> bool,
) -> Result<Vec<Id>, ModelError> {
    let ids = names.all(elements.iter().map(|e| &e.id));
    let groups = elements.iter().flat_map(|e| &e.groups);
    let groups = names.all(groups.filter(|id| renews(id)));
    let mut loose = Vec::new();
    let mut new = Vec::with_capacity(elements.len());
    let copy = |element: &&Element| {
        let mut copy = (*element).clone();
        if let Some(id) = ids.get(&element.id) {
            // Another seed, so that the copy is drawn by hand anew.
            let fresh = Element::new(id.clone(), Form::Rectangle, element.area);
            (copy.id, copy.seed) = (fresh.id, fresh.seed);
        }
        copy.area[0] += by[0];
        copy.area[1] += by[1];
        for group in &mut copy.groups {
            if let Some(id) = groups.get(group) {
                *group = id.clone();
            }
        }
        match copy.frame.as_ref().and_then(|id| ids.get(id)) {
            Some(frame) => copy.frame = Some(frame.clone()),
            None => loose.push(copy.id.clone()),
        }
        loosen(&mut copy, |id| ids.contains_key(id));
        if let Form::Line(line) = &mut copy.form {
            for end in line.ends.iter_mut().flatten() {
                if let Some(id) = ids.get(&end.to) {
                    end.to = id.clone();
                }
            }
        }
        new.push(copy.id.clone());
        copy
    };
    let copies: Vec<Element> = elements.iter().map(copy).collect();
    canvas.add_all(copies)?;
    refit(canvas, &loose);
    Ok(new)
}

/// Copies elements on their canvas, moved, on top of all others, and gives the names of the copies. A
/// frame brings what it holds. Groups that are chosen as a whole are copied with their members, and the
/// copy of a part of a group stays in it. Arrows between the elements hold on to the copies, others let
/// go. Empty where the canvas has no room for all of them.
pub fn duplicate(canvas: &mut Canvas, ids: &[Id], by: [f32; 2]) -> Vec<Id> {
    duplicate_of(canvas, ids, by, |_| true)
}

/// The same with those only that `may` be copied, also of what a frame holds.
pub(crate) fn duplicate_of(
    canvas: &mut Canvas,
    ids: &[Id],
    by: [f32; 2],
    may: impl Fn(&Element) -> bool,
) -> Vec<Id> {
    let mut all = with_framed(canvas, ids);
    all.retain(|id| canvas.get(id).is_some_and(&may));
    let chosen: HashSet<&Id> = all.iter().collect();
    let wholes = whole_groups(canvas, &chosen);
    // It shares its elements, so that this costs little.
    let before = canvas.clone();
    let elements = before.elements().filter(|e| chosen.contains(&e.id));
    let elements: Vec<&Element> = elements.collect();
    let mut names = Names::of(canvas);
    let new = add(canvas, &mut names, &elements, by, |id| wholes.contains(id));
    new.unwrap_or_default()
}

/// The elements as a drawing of their own, with their pictures, under the same names. A frame brings what
/// it holds. Groups that are not chosen as a whole stay behind, and arrows let go of what does.
pub fn copy_out(canvas: &Canvas, ids: &[Id]) -> Canvas {
    copy_of(canvas, ids, |_| true)
}

/// The same with those only that `may` be copied, also of what a frame holds.
pub(crate) fn copy_of(canvas: &Canvas, ids: &[Id], may: impl Fn(&Element) -> bool) -> Canvas {
    let mut all = with_framed(canvas, ids);
    all.retain(|id| canvas.get(id).is_some_and(&may));
    let chosen: HashSet<&Id> = all.iter().collect();
    let wholes = whole_groups(canvas, &chosen);
    let copy = |element: &Element| {
        let mut copy = element.clone();
        copy.groups.retain(|id| wholes.contains(id));
        copy.frame = copy.frame.filter(|id| chosen.contains(id));
        loosen(&mut copy, |id| chosen.contains(id));
        copy
    };
    let elements = canvas.elements().filter(|e| chosen.contains(&e.id));
    let elements: Vec<Element> = elements.map(copy).collect();
    let mut out = Canvas::new();
    for element in &elements {
        if let Form::Image(id) = &element.form
            && let Some(image) = canvas.image(id)
        {
            // They fitted onto the canvas that they come from.
            let _ = out.add_image(id.clone(), image.clone());
        }
    }
    let _ = out.add_all(elements);
    out
}

/// Puts all of another drawing on top of this one, moved, under new names, which it gives. What lands in a
/// frame belongs to it. Empty, with the canvas as it was, where there is no room for all of its elements
/// and pictures.
pub fn paste_in(canvas: &mut Canvas, from: &Canvas, by: [f32; 2]) -> Vec<Id> {
    let mut next = canvas.clone();
    match paste(&mut next, from, by) {
        Ok(ids) => {
            *canvas = next;
            ids
        }
        Err(_) => Vec::new(),
    }
}

fn paste(canvas: &mut Canvas, from: &Canvas, by: [f32; 2]) -> Result<Vec<Id>, ModelError> {
    let mut names = Names::of(canvas);
    let mut renamed: HashMap<Id, Id> = HashMap::new();
    for (id, image) in from.images() {
        // The same name can stand for another picture here.
        let known = match canvas.image(id) {
            None if !names.taken.contains(id) => None,
            Some(own) if own == image => continue,
            _ => canvas.images().find(|(_, own)| *own == image),
        };
        let to = match known.map(|(id, _)| id.clone()) {
            Some(known) => known,
            None => {
                let free = names.taken.insert(id.clone());
                let new = if free { id.clone() } else { names.fresh() };
                canvas.add_image(new.clone(), image.clone())?;
                new
            }
        };
        renamed.insert(id.clone(), to);
    }
    let elements: Vec<&Element> = from.elements().collect();
    let new = add(canvas, &mut names, &elements, by, |_| true)?;
    canvas.change(&new, |element| {
        if let Form::Image(id) = &mut element.form
            && let Some(to) = renamed.get(id)
        {
            *id = to.clone();
        }
    });
    Ok(new)
}

#[cfg(test)]
mod tests;
