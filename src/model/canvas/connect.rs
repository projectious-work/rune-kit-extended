//! Arrows that hold on to elements: where they end, how they follow, and their way around corners.

mod chart;
mod edge;
mod elbow;
mod points;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, HashMap, HashSet};

pub use chart::{Side, grow, joined};
pub use points::{add_point, free_part, loop_out, move_part, move_point, remove_points};

use super::drawing::Canvas;
use super::element::{Attachment, Connector, Course, Element, Form};
use super::geometry::{inside, middle, turned};
use crate::model::base::Id;
use edge::{Held, edge_of, nearest, place_of, share_of};
use elbow::{End, Pin, Route};

/// The room between an edge and the end of a new arrow, in points.
const GAP: f32 = 6.0;
/// How near to the middle of an element, as a share of its box, an arrow aims at the middle itself.
const CENTER: f32 = 0.1;
/// The room between arrows that join the same two places, in points.
const BESIDE: f32 = 14.0;

/// What an end of an arrow at `at` would hold on to: the top element there or within `reach` of it
/// whose identity is not in `except`. An element that can be seen through gives way to a smaller one
/// under it, a frame is held at its edge only, and what is locked is not held at all.
pub fn attach(canvas: &Canvas, at: [f32; 2], reach: f32, except: &[Id]) -> Option<Attachment> {
    struct Found<'a> {
        element: &'a Element,
        within: bool,
        away: f32,
        size: f32,
        on_edge: [f32; 2],
    }
    let mut best: Option<Found> = None;
    for element in canvas.elements().rev() {
        if element.locked || !element.holds_arrows() || except.contains(&element.id) {
            continue;
        }
        let [_, _, w, h] = element.area;
        let center = middle(element.area);
        if (at[0] - center[0]).hypot(at[1] - center[1]) > w.hypot(h) / 2.0 + reach {
            continue;
        }
        let edge = edge_of(element);
        let (on_edge, away) = nearest(at, &edge);
        let framed = matches!(element.form, Form::Frame(_));
        let within = !framed && inside(at, &edge);
        if !within && away > reach {
            continue;
        }
        let found = Found {
            element,
            within,
            away,
            size: w * h,
            on_edge,
        };
        let better = match &best {
            None => true,
            Some(best) if found.within && best.within => found.size < best.size,
            Some(best) if !found.within && !best.within => found.away < best.away,
            // The pointer is in one of them and beside the other one, which counts if it is in there.
            Some(best) if best.within => inside(middle(element.area), &edge_of(best.element)),
            Some(best) => !inside(middle(best.element.area), &edge),
        };
        if better {
            best = Some(found);
        }
        if within && solid(element) {
            break;
        }
    }
    let found = best?;
    let share = share_of(found.element, if found.within { at } else { found.on_edge });
    let central = found.within && share.iter().all(|v| (v - 0.5).abs() <= CENTER);
    Some(Attachment {
        to: found.element.id.clone(),
        at: if central { [0.5, 0.5] } else { share },
        gap: GAP,
    })
}

/// Whether nothing under the element can be seen.
fn solid(element: &Element) -> bool {
    matches!(
        element.form,
        Form::Text(_) | Form::Image(_) | Form::Object(_)
    ) || element.look.fill.is_some()
}

/// Where an arrow that comes from `from` ends at an attachment, in the drawing: on its way to the point
/// it aims at, with the room of the attachment before the edge. An arrow that comes from inside the
/// element ends at the point itself.
pub fn end_of(canvas: &Canvas, end: &Attachment, from: [f32; 2]) -> Option<[f32; 2]> {
    let element = canvas.get(&end.to).filter(|e| e.holds_arrows())?;
    let held = Held::new(element, end);
    Some(held.stop(from, held.gap))
}

/// Moves the ends of all arrows that hold on to one of `moved`, or that are one of them, to where they
/// belong, and finds the ways of elbow arrows again. Call it after each change of the elements.
/// Points between the ends stay where they are.
pub fn settle(canvas: &mut Canvas, moved: &[Id]) {
    let moved: HashSet<&Id> = moved.iter().collect();
    let mut lines: Vec<(&Element, &Connector)> = Vec::new();
    let mut held: HashSet<&Id> = HashSet::new();
    for element in canvas.elements() {
        let Form::Line(line) = &element.form else {
            continue;
        };
        let mut ends = line.ends.iter().flatten().map(|end| &end.to);
        let touched = moved.contains(&element.id) || ends.any(|to| moved.contains(to));
        let bound = line.ends.iter().any(Option::is_some);
        if touched && (bound || line.course == Course::Elbow) {
            held.extend(line.ends.iter().flatten().map(|end| &end.to));
            lines.push((element, line));
        }
    }
    if lines.is_empty() {
        return;
    }
    let targets: HashMap<&Id, &Element> = canvas
        .elements()
        .filter(|e| held.contains(&e.id) && e.holds_arrows())
        .map(|e| (&e.id, e))
        .collect();
    let beside = Beside::of(canvas, &lines, &targets);
    let mut new: BTreeMap<Id, Route> = BTreeMap::new();
    for (element, line) in lines {
        let pins = pins_of(element, line);
        let route = laid(element, line, &targets, &beside, &pins);
        new.insert(element.id.clone(), route);
    }
    put(canvas, new);
}

/// Gives lines their new points, which are not turned any further.
fn put(canvas: &mut Canvas, mut new: BTreeMap<Id, Route>) {
    let ids: Vec<Id> = new.keys().cloned().collect();
    canvas.change(&ids, |element| {
        let Some(route) = new.remove(&element.id) else {
            return;
        };
        element.angle = 0.0;
        element.set_points(&route.points);
        if let Form::Line(line) = &mut element.form {
            line.pinned = route.pinned;
        }
    });
}

/// The points of a line in the drawing as they are turned.
fn plain(element: &Element) -> Vec<[f32; 2]> {
    let around = middle(element.area);
    let points = element.points().into_iter();
    points.map(|p| turned(p, around, element.angle)).collect()
}

/// The parts of an elbow line that stay.
fn pins_of(element: &Element, line: &Connector) -> Vec<Pin> {
    if line.course != Course::Elbow {
        return Vec::new();
    }
    let points = plain(element);
    let part = |at: &usize| Pin::of(*points.get(*at)?, *points.get(at.checked_add(1)?)?);
    line.pinned.iter().filter_map(part).collect()
}

/// The way of a line whose ends are where they belong.
fn laid(
    element: &Element,
    line: &Connector,
    targets: &HashMap<&Id, &Element>,
    beside: &Beside,
    pins: &[Pin],
) -> Route {
    let mut points = plain(element);
    let last = points.len().saturating_sub(1);
    let shift = beside.shift(&element.id);
    let ends = line.ends.each_ref().map(|end| {
        let end = end.as_ref()?;
        let mut held = Held::new(targets.get(&end.to)?, end);
        held.shift(shift, line.course == Course::Elbow);
        Some(held)
    });
    let itself = matches!(&line.ends, [Some(a), Some(b)] if a.to == b.to);
    if line.course == Course::Elbow {
        let [from, to] = ends;
        let ends = [End::new(points[0], from), End::new(points[last], to)];
        return elbow::route(ends, itself, shift, pins);
    }
    match &ends {
        [Some(a), Some(b)] if last == 1 && itself => points = vec![a.aim, b.aim],
        [Some(a), Some(b)] if last == 1 => points = edge::between(a, b).to_vec(),
        [a, b] => {
            let (first, final_) = (points[1.min(last)], points[last.saturating_sub(1)]);
            if let Some(a) = a {
                points[0] = a.stop(first, a.gap);
            }
            if let Some(b) = b {
                points[last] = b.stop(final_, b.gap);
            }
        }
    }
    Route {
        points,
        pinned: line.pinned.clone(),
    }
}

/// How far arrows that would cover each other step aside.
struct Beside(HashMap<Id, [f32; 2]>);

impl Beside {
    fn shift(&self, id: &Id) -> [f32; 2] {
        self.0.get(id).copied().unwrap_or_default()
    }

    /// The first arrow between two places keeps its way, and the others go to its left and right in
    /// turns, whichever way they point.
    fn of(
        canvas: &Canvas,
        lines: &[(&Element, &Connector)],
        targets: &HashMap<&Id, &Element>,
    ) -> Beside {
        type Key<'a> = (&'a Id, &'a Id, bool);
        /// The two ends in one order for both directions, and where they aim.
        fn joins<'a>(
            line: &'a Connector,
            targets: &HashMap<&Id, &Element>,
        ) -> Option<(Key<'a>, [[f32; 2]; 2])> {
            let elbow = line.course == Course::Elbow;
            let [Some(a), Some(b)] = &line.ends else {
                return None;
            };
            if !elbow && (line.points.len() != 2 || a.to == b.to) {
                return None;
            }
            let aim = |end: &Attachment| Some(place_of(targets.get(&end.to)?, end.at));
            let (from, to) = (aim(a)?, aim(b)?);
            Some(if a.to <= b.to {
                ((&a.to, &b.to, elbow), [from, to])
            } else {
                ((&b.to, &a.to, elbow), [to, from])
            })
        }
        let mut pairs: HashMap<Key, Vec<[[f32; 2]; 2]>> = lines
            .iter()
            .filter_map(|(_, line)| Some((joins(line, targets)?.0, Vec::new())))
            .collect();
        let mut out = HashMap::new();
        if pairs.is_empty() {
            return Beside(out);
        }
        for element in canvas.elements() {
            let Form::Line(line) = &element.form else {
                continue;
            };
            let Some((key, aims)) = joins(line, targets) else {
                continue;
            };
            let Some(before) = pairs.get_mut(&key) else {
                continue;
            };
            let near = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).hypot(a[1] - b[1]) < BESIDE / 2.0;
            let same = |other: &&[[f32; 2]; 2]| (0..2).all(|i| near(aims[i], other[i]));
            let count = before.iter().filter(same).count();
            before.push(aims);
            if count == 0 {
                continue;
            }
            let side = if count % 2 == 1 { BESIDE } else { -BESIDE };
            let far = side * count.div_ceil(2) as f32;
            let [dx, dy] = [aims[1][0] - aims[0][0], aims[1][1] - aims[0][1]];
            let long = dx.hypot(dy);
            let by = match key {
                // Around the same corner, the outer way has to stay the outer one.
                (_, _, true) if dx * dy > 0.0 => [-far, far],
                (_, _, true) => [far, far],
                _ if long > 0.0 => [-dy / long * far, dx / long * far],
                _ => [far, 0.0],
            };
            out.insert(element.id.clone(), by);
        }
        Beside(out)
    }
}
