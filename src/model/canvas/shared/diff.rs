//! What is different between two drawings, as a change.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use super::super::drawing::Canvas;
use super::super::element::Element;
use super::super::merge::{alike, ascending};
use super::{ALL, CanvasChange, FORM, NEW, Part, Parts, Place, Step, differing};
use crate::model::base::Id;

/// The elements of `new` that keep their place in the order: as many as possible.
fn staying<'a>(new: &'a Canvas, was: &HashMap<&Id, (usize, &Rc<Element>)>) -> HashSet<&'a Id> {
    let both = new
        .shared()
        .iter()
        .filter_map(|e| Some((&e.id, was.get(&e.id)?.0)));
    let (ids, from): (Vec<&Id>, Vec<usize>) = both.unzip();
    if from.is_sorted() {
        return ids.into_iter().collect();
    }
    ascending(&from).into_iter().map(|at| ids[at]).collect()
}

/// The former element, where a change of its inside can be brought together with those of others.
fn before(old: &Rc<Element>, new: &Element, parts: Parts) -> Option<Rc<Element>> {
    (parts & FORM != 0 && alike(old, new)).then(|| Rc::clone(old))
}

impl CanvasChange {
    /// What makes `new` of `old`. `None` where nothing is different.
    pub fn between(old: &Canvas, new: &Canvas) -> Option<CanvasChange> {
        let mut step = Step::default();
        slides(old, new, &mut step);
        step.ground = (old.ground != new.ground).then_some(new.ground);
        let images = new.images().filter(|(id, _)| old.image(id).is_none());
        step.images = images
            .map(|(id, image)| (id.clone(), image.clone()))
            .collect();
        let pairs = || old.shared().iter().zip(new.shared());
        let alike = |(a, b): (&Rc<Element>, &Rc<Element>)| Rc::ptr_eq(a, b) || a.id == b.id;
        if old.shared().len() == new.shared().len() && pairs().all(alike) {
            // The usual case, which needs no search.
            for (was, element) in pairs().filter(|(a, b)| !Rc::ptr_eq(a, b)) {
                let parts = differing(was, element);
                if parts != 0 {
                    step.elements.push(Part {
                        element: Rc::clone(element),
                        was: before(was, element, parts),
                        parts,
                        place: None,
                    });
                }
            }
        } else {
            step.order(old, new);
        }
        if step.sides().iter().all(|side| !side.is_empty()) && !step.gone.is_empty() {
            let gone: HashSet<&Id> = step.gone.iter().collect();
            let left = old.shared().iter().filter(|e| gone.contains(&e.id));
            step.left = left.cloned().collect();
        }
        (!step.is_empty()).then(|| CanvasChange(Rc::new(step)))
    }
}

impl Step {
    /// The elements that are new, gone, different or elsewhere in the order.
    fn order(&mut self, old: &Canvas, new: &Canvas) {
        let step = self;
        let was = old.shared().iter().zip(0..);
        let was: HashMap<&Id, (usize, &Rc<Element>)> =
            was.map(|(e, at)| (&e.id, (at, e))).collect();
        let there: HashSet<&Id> = new.shared().iter().map(|e| &e.id).collect();
        let stays = staying(new, &was);
        let gone = old.shared().iter().filter(|e| !there.contains(&e.id));
        step.gone = gone.map(|e| e.id.clone()).collect();
        let mut above = None;
        // The first of those whose place has nothing above it yet.
        let mut open = 0;
        for element in new.shared() {
            let parts = match was.get(&element.id) {
                Some((_, old)) if Rc::ptr_eq(old, element) => 0,
                Some((_, old)) => differing(old, element),
                None => ALL | NEW,
            };
            let stays = stays.contains(&element.id);
            if stays {
                for part in &mut step.elements[open..] {
                    if let Some(place) = &mut part.place {
                        place.below = Some(element.id.clone());
                    }
                }
                above = Some(&element.id);
            }
            if parts != 0 || !stays {
                let old = was.get(&element.id);
                step.elements.push(Part {
                    element: Rc::clone(element),
                    was: old.and_then(|(_, old)| before(old, element, parts)),
                    parts,
                    place: (!stays).then(|| Place {
                        above: above.cloned(),
                        below: None,
                    }),
                });
            }
            if stays {
                open = step.elements.len();
            }
        }
    }
}

fn slides(old: &Canvas, new: &Canvas, step: &mut Step) {
    let (old, new) = (&old.deck, &new.deck);
    if old == new {
        return;
    }
    step.slides = (old.order() != new.order()).then(|| new.order().to_vec());
    let set = new
        .all_notes()
        .filter(|(id, notes)| old.notes(id) != *notes);
    let empty = old.all_notes().filter(|(id, _)| new.notes(id).is_empty());
    let empty = empty.map(|(id, _)| (id, ""));
    // First what makes room.
    let notes = empty
        .chain(set)
        .map(|(id, notes)| (id.clone(), notes.to_owned()));
    step.notes = notes.collect();
    let [before, now]: [HashSet<&Id>; 2] = [old.left_out().collect(), new.left_out().collect()];
    let back = old
        .left_out()
        .filter(|id| !now.contains(id))
        .map(|id| (id.clone(), false));
    let out = new
        .left_out()
        .filter(|id| !before.contains(id))
        .map(|id| (id.clone(), true));
    step.left_out = back.chain(out).collect();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cnv300_only_few_have_to_move() {
        assert!(ascending(&[]).is_empty());
        for (numbers, length) in [
            (&[0, 1, 2][..], 3),
            (&[3, 0, 1, 2], 3),
            (&[1, 2, 3, 0], 3),
            (&[2, 1, 0], 1),
            (&[5, 1, 6, 2, 7, 3], 3),
        ] {
            let mut run = ascending(numbers);
            run.reverse();
            assert_eq!(run.len(), length, "{numbers:?}");
            assert!(run.is_sorted_by(|a, b| a < b && numbers[*a] < numbers[*b]));
        }
    }
}
