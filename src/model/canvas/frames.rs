//! Frames: what belongs into them, and frames around what is chosen.

use std::collections::{HashMap, HashSet};

use super::drawing::Canvas;
use super::element::{Element, Form};
use super::geometry::{bounds, inside, middle, outline};
use super::way::united;
use crate::model::base::Id;

/// The room between a new frame and what it goes around, in points.
const ROOM: f32 = 20.0;

fn is_frame(element: &Element) -> bool {
    matches!(element.form, Form::Frame(_))
}

/// A frame with what decides whether something belongs into it.
struct Frame<'a> {
    id: &'a Id,
    edge: Vec<[f32; 2]>,
    area: [f32; 4],
}

impl Frame<'_> {
    fn of(element: &Element) -> Frame<'_> {
        Frame {
            id: &element.id,
            edge: outline(element).0,
            area: bounds(element),
        }
    }

    /// Whether the middle of a box is in the frame, and the box does not reach around the frame.
    fn takes(&self, area: [f32; 4]) -> bool {
        let covers = |i: usize| {
            area[i] <= self.area[i] && area[i] + area[i + 2] >= self.area[i] + self.area[i + 2]
        };
        inside(middle(area), &self.edge) && !(covers(0) && covers(1))
    }
}

/// The top frame that a box belongs into: the middle of the box is in the frame, and the box does not
/// reach around the frame. A point is a box without a size.
pub fn frame_at(canvas: &Canvas, area: [f32; 4]) -> Option<Id> {
    let mut frames = canvas.elements().rev().filter(|e| is_frame(e));
    let frame = frames.find(|e| Frame::of(e).takes(area))?;
    Some(frame.id.clone())
}

/// These elements, and what stands in the frames among them.
pub fn with_framed(canvas: &Canvas, ids: &[Id]) -> Vec<Id> {
    let known: HashSet<&Id> = ids.iter().collect();
    let held = canvas.elements().filter(|e| {
        let frame = e.frame.as_ref();
        frame.is_some_and(|frame| known.contains(frame)) && !known.contains(&e.id)
    });
    ids.iter().chain(held.map(|e| &e.id)).cloned().collect()
}

/// Puts elements that have moved into the frames where they are now, or out of the one where they were.
/// A group stays together, and what is still in its frame stays there, even if another frame lies
/// above it. Call it at the end of a move.
pub fn refit(canvas: &mut Canvas, moved: &[Id]) {
    fit(canvas, moved, None);
}

/// Takes into a frame what lies in it and has no frame yet, and lets go of what is outside. Call it when a
/// frame is new or has another size.
pub fn fill_frame(canvas: &mut Canvas, frame: &Id) {
    let ids = canvas.elements();
    let ids = ids.filter(|e| e.frame.as_ref().is_none_or(|id| id == frame));
    let ids: Vec<Id> = ids.map(|e| e.id.clone()).collect();
    fit(canvas, &ids, Some(frame));
}

/// Finds the frames of elements anew, all of them or `only` one.
fn fit(canvas: &mut Canvas, ids: &[Id], only: Option<&Id>) {
    let chosen: HashSet<&Id> = ids.iter().collect();
    let frames: Vec<Frame> = canvas
        .elements()
        .rev()
        .filter(|e| is_frame(e) && only.is_none_or(|id| e.id == *id))
        .map(Frame::of)
        .collect();
    // Groups are looked at with all of their members.
    let outer = |e: &Element| e.groups.last().cloned();
    let touched: HashSet<Id> = canvas
        .elements()
        .filter(|e| chosen.contains(&e.id))
        .filter_map(outer)
        .collect();
    let mut units: Vec<Vec<&Element>> = Vec::new();
    let mut places: HashMap<&Id, usize> = HashMap::new();
    for element in canvas.elements() {
        let group = element.groups.last().filter(|id| touched.contains(*id));
        let at = match group {
            Some(group) => *places.entry(group).or_insert(units.len()),
            None if chosen.contains(&element.id) => units.len(),
            None => continue,
        };
        if at == units.len() {
            units.push(Vec::new());
        }
        units[at].push(element);
    }
    let mut new: HashMap<Id, Option<Id>> = HashMap::new();
    for unit in units {
        // What stands in a frame of the same group belongs to that one.
        let own: HashSet<&Id> = unit.iter().filter(|e| is_frame(e)).map(|e| &e.id).collect();
        let framed = |e: &Element| e.frame.as_ref().is_some_and(|id| own.contains(id));
        let parts: Vec<&Element> = unit
            .into_iter()
            .filter(|e| !is_frame(e) && !framed(e))
            .collect();
        let Some(area) = parts.iter().map(|e| bounds(e)).reduce(united) else {
            continue;
        };
        let now = parts[0].frame.as_ref();
        let takes = |frame: &&Frame| !own.contains(frame.id) && frame.takes(area);
        let stays = frames.iter().filter(takes).find(|f| Some(f.id) == now);
        let found = stays.or_else(|| frames.iter().find(takes));
        let found = found.map(|frame| frame.id.clone());
        for element in parts.iter().filter(|e| e.frame != found) {
            new.insert(element.id.clone(), found.clone());
        }
    }
    let ids: Vec<Id> = new.keys().cloned().collect();
    canvas.change(&ids, |element| {
        if let Some(frame) = new.remove(&element.id) {
            element.frame = frame;
        }
    });
}

/// Puts a new frame with this name around elements, which then belong to it, and gives its identity.
/// Frames among the elements stay as they are. `None` where there is nothing else, or no room for
/// another element.
pub fn frame_around(canvas: &mut Canvas, ids: &[Id], name: impl Into<String>) -> Option<Id> {
    let chosen: HashSet<&Id> = ids.iter().collect();
    let held: Vec<&Element> = canvas
        .elements()
        .filter(|e| chosen.contains(&e.id) && !is_frame(e))
        .collect();
    let [x, y, w, h] = held.iter().map(|e| bounds(e)).reduce(united)?;
    let held: Vec<Id> = held.iter().map(|e| e.id.clone()).collect();
    let area = [x - ROOM, y - ROOM, w + 2.0 * ROOM, h + 2.0 * ROOM];
    let id = canvas.free_id("frame");
    let frame = Element::new(id.clone(), Form::Frame(name.into()), area);
    canvas.add(frame).ok()?;
    canvas.change(&held, |element| element.frame = Some(id.clone()));
    Some(id)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::model::canvas::{group, moved};

    fn id(name: &str) -> Id {
        Id::new(name)
    }

    fn board() -> Canvas {
        let mut canvas = Canvas::new();
        for (name, frame, area) in [
            ("f", true, [0.0, 0.0, 200.0, 200.0]),
            ("g", true, [300.0, 0.0, 200.0, 200.0]),
            ("a", false, [10.0, 10.0, 40.0, 40.0]),
            ("b", false, [60.0, 10.0, 40.0, 40.0]),
            ("wide", false, [-50.0, -50.0, 300.0, 300.0]),
        ] {
            let form = if frame {
                Form::Frame(name.into())
            } else {
                Form::Rectangle
            };
            canvas.add(Element::new(id(name), form, area)).unwrap();
        }
        canvas
    }

    fn shift(canvas: &mut Canvas, name: &str, x: f32) {
        canvas.change(&[id(name)], |e| *e = moved(e, [x, 0.0]));
    }

    fn frame_of(canvas: &Canvas, name: &str) -> Option<String> {
        let frame = canvas.get(&id(name)).unwrap().frame.as_ref()?;
        Some(frame.as_str().to_owned())
    }

    #[test]
    fn cnv170_a_frame_takes_what_has_its_middle_in_it() {
        let mut canvas = board();
        assert_eq!(frame_at(&canvas, [190.0, 50.0, 18.0, 0.0]), Some(id("f")));
        assert_eq!(frame_at(&canvas, [190.0, 50.0, 22.0, 0.0]), None);
        fill_frame(&mut canvas, &id("f"));
        assert_eq!(frame_of(&canvas, "a").as_deref(), Some("f"));
        assert_eq!(frame_of(&canvas, "wide"), None, "it is around the frame");
        assert_eq!(frame_of(&canvas, "g"), None, "no frame in a frame");
        // The frame gets smaller.
        canvas.change(&[id("f")], |e| e.area[2] = 55.0);
        fill_frame(&mut canvas, &id("f"));
        assert_eq!(frame_of(&canvas, "a").as_deref(), Some("f"));
        assert_eq!(frame_of(&canvas, "b"), None);
    }

    #[test]
    fn cnv171_elements_change_their_frame_when_they_move() {
        let mut canvas = board();
        refit(&mut canvas, &[id("a")]);
        assert_eq!(frame_of(&canvas, "a").as_deref(), Some("f"));
        assert_eq!(frame_of(&canvas, "b"), None, "it was not moved");
        shift(&mut canvas, "a", 300.0);
        refit(&mut canvas, &[id("a")]);
        assert_eq!(frame_of(&canvas, "a").as_deref(), Some("g"));
        // Another frame comes to lie above it.
        shift(&mut canvas, "f", 300.0);
        canvas.reorder(&[id("f")], crate::model::canvas::Order::Front);
        refit(&mut canvas, &[id("a")]);
        assert_eq!(frame_of(&canvas, "a").as_deref(), Some("g"));
        shift(&mut canvas, "a", 900.0);
        refit(&mut canvas, &[id("a")]);
        assert_eq!(frame_of(&canvas, "a"), None);
    }

    #[test]
    fn cnv171_a_group_is_in_one_frame() {
        let mut canvas = board();
        group(&mut canvas, &[id("a"), id("b")]).unwrap();
        shift(&mut canvas, "b", 100.0);
        refit(&mut canvas, &[id("b")]);
        assert_eq!(frame_of(&canvas, "a").as_deref(), Some("f"));
        assert_eq!(frame_of(&canvas, "b").as_deref(), Some("f"));
        shift(&mut canvas, "b", 700.0);
        refit(&mut canvas, &[id("b")]);
        assert_eq!(frame_of(&canvas, "a").as_deref(), Some("g"));
    }

    #[test]
    fn cnv172_a_frame_goes_around_what_is_chosen() {
        let mut canvas = board();
        let new = frame_around(&mut canvas, &[id("a"), id("b"), id("g")], "Two").unwrap();
        let frame = canvas.get(&new).unwrap();
        assert_eq!(frame.area, [-10.0, -10.0, 130.0, 80.0]);
        assert_eq!(frame.form, Form::Frame("Two".into()));
        assert_eq!(
            with_framed(&canvas, std::slice::from_ref(&new)),
            [new, id("a"), id("b")]
        );
        assert_eq!(frame_of(&canvas, "g"), None);
        assert_eq!(frame_around(&mut canvas, &[id("g")], ""), None);
    }
}
