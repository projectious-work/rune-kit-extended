//! Many elements at once: aligned, at even distances, mirrored, resized and turned.

use std::collections::{HashMap, HashSet};

use super::connect::settle;
use super::drawing::Canvas;
use super::element::{Course, Element, Form, Words};
use super::frames::with_framed;
use super::geometry::{bounds, fitted, middle, turned};
use super::groups::whole_groups;
use super::shape::Outline;
use super::way::united;
use crate::model::base::Id;

/// How deep groups within groups are looked through.
const DEEP: usize = 32;
/// The least share that is left of an element that is made smaller.
const LEAST: f32 = 0.001;

/// What elements are aligned at.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Edge {
    /// Their left sides.
    Left,
    /// Their middles, on a line from top to bottom.
    Center,
    /// Their right sides.
    Right,
    /// Their upper sides.
    Top,
    /// Their middles, on a line from left to right.
    Middle,
    /// Their lower sides.
    Bottom,
}

/// What moves as one: a single element or a group, with what stands in its frames.
struct Unit {
    ids: Vec<Id>,
    area: [f32; 4],
}

/// Whether a line holds on to something, so that its place follows from that.
fn held(element: &Element) -> bool {
    matches!(&element.form, Form::Line(line) if line.ends.iter().any(Option::is_some))
}

/// The box around elements.
fn area_of<'a>(elements: impl Iterator<Item = &'a Element>) -> Option<[f32; 4]> {
    elements.map(bounds).reduce(united)
}

/// The units of what is chosen. Elements in a chosen frame go with it, and a line that holds on to
/// something is no unit of its own. A single group falls into its parts.
fn units(canvas: &Canvas, ids: &[Id]) -> Vec<Unit> {
    let chosen: HashSet<&Id> = ids.iter().collect();
    let wholes = whole_groups(canvas, &chosen);
    let framed = |e: &Element| e.frame.as_ref().is_some_and(|id| chosen.contains(id));
    let all: Vec<&Element> = canvas
        .elements()
        .filter(|e| chosen.contains(&e.id) && !framed(e))
        .collect();
    let mut opened: HashSet<&Id> = HashSet::new();
    let mut parts: Vec<Vec<&Element>> = Vec::new();
    for _ in 0..DEEP {
        parts.clear();
        let mut places: HashMap<&Id, usize> = HashMap::new();
        for element in &all {
            let mut groups = element.groups.iter().rev();
            let group = groups.find(|id| wholes.contains(*id) && !opened.contains(*id));
            let at = match group {
                Some(group) => *places.entry(group).or_insert(parts.len()),
                None if held(element) => continue,
                None => parts.len(),
            };
            if at == parts.len() {
                parts.push(Vec::new());
            }
            parts[at].push(element);
        }
        match places.keys().next() {
            Some(group) if parts.len() == 1 => opened.insert(*group),
            _ => break,
        };
    }
    let unit = |part: Vec<&Element>| {
        let area = area_of(part.iter().copied())?;
        let ids: Vec<Id> = part.iter().map(|e| e.id.clone()).collect();
        Some(Unit {
            ids: with_framed(canvas, &ids),
            area,
        })
    };
    parts.into_iter().filter_map(unit).collect()
}

/// Moves each unit by its way, and the arrows that hold on to it.
fn shift(canvas: &mut Canvas, moves: impl Iterator<Item = (Unit, [f32; 2])>) {
    let mut ways: HashMap<Id, [f32; 2]> = HashMap::new();
    for (unit, by) in moves.filter(|(_, by)| *by != [0.0; 2]) {
        ways.extend(unit.ids.into_iter().map(|id| (id, by)));
    }
    let ids: Vec<Id> = ways.keys().cloned().collect();
    canvas.change(&ids, |element| {
        let [x, y] = ways.get(&element.id).copied().unwrap_or_default();
        element.area[0] += x;
        element.area[1] += y;
    });
    settle(canvas, &ids);
}

/// Aligns the elements with each other in the box around all of them. A group that is chosen as a whole
/// moves as one, and so does a frame with what it holds; where only one group is chosen, its parts are
/// aligned. Arrows follow what they hold on to.
pub fn align(canvas: &mut Canvas, ids: &[Id], edge: Edge) {
    let units = units(canvas, ids);
    let Some([x, y, w, h]) = units.iter().map(|unit| unit.area).reduce(united) else {
        return;
    };
    let moves = units.into_iter().map(|unit| {
        let [ux, uy, uw, uh] = unit.area;
        let by = match edge {
            Edge::Left => [x - ux, 0.0],
            Edge::Center => [x + w / 2.0 - ux - uw / 2.0, 0.0],
            Edge::Right => [x + w - ux - uw, 0.0],
            Edge::Top => [0.0, y - uy],
            Edge::Middle => [0.0, y + h / 2.0 - uy - uh / 2.0],
            Edge::Bottom => [0.0, y + h - uy - uh],
        };
        (unit, by)
    });
    shift(canvas, moves);
}

/// Puts the elements at even distances, from left to right or from top to bottom. The outer ones stay.
/// Where there is no room between them, their middles get even distances. Groups, frames and arrows
/// are treated as by [`align`].
pub fn distribute(canvas: &mut Canvas, ids: &[Id], down: bool) {
    let axis = usize::from(down);
    let mut units = units(canvas, ids);
    if units.len() < 3 {
        return;
    }
    let center = |unit: &Unit| unit.area[axis] + unit.area[axis + 2] / 2.0;
    units.sort_by(|a, b| center(a).total_cmp(&center(b)));
    let (first, last) = (&units[0], &units[units.len() - 1]);
    let steps = (units.len() - 1) as f32;
    let start = first.area[axis];
    let room = last.area[axis] + last.area[axis + 2] - start;
    let sizes: f32 = units.iter().map(|unit| unit.area[axis + 2]).sum();
    let gap = (room - sizes) / steps;
    let (from, step) = (center(first), (center(last) - center(first)) / steps);
    let end = units.len() - 1;
    let mut next = start;
    let moves = units.into_iter().enumerate().map(|(at, unit)| {
        let to = if gap >= 0.0 {
            next
        } else {
            from + step * at as f32 - unit.area[axis + 2] / 2.0
        };
        next += unit.area[axis + 2] + gap;
        let mut by = [0.0; 2];
        if at != 0 && at != end {
            by[axis] = to - unit.area[axis];
        }
        (unit, by)
    });
    shift(canvas, moves);
}

/// The shape that is this one in a mirror, where there is one.
fn mirrored(shape: Outline, down: bool) -> Outline {
    use Outline as O;
    let pairs: &[(O, O)] = if down {
        &[(O::ArrowUp, O::ArrowDown), (O::Triangle, O::Merge)]
    } else {
        &[
            (O::ArrowLeft, O::ArrowRight),
            (O::BraceLeft, O::BraceRight),
            (O::BracketLeft, O::BracketRight),
        ]
    };
    let other = pairs.iter().find_map(|&(a, b)| match shape {
        s if s == a => Some(b),
        s if s == b => Some(a),
        _ => None,
    });
    other.unwrap_or(shape)
}

/// Mirrors the elements in the box around all of them, left to right or top to bottom. Texts, pictures
/// and objects change their places and stay readable; a shape becomes its counterpart if it has one.
/// Arrows hold on to the mirrored point.
pub fn flip(canvas: &mut Canvas, ids: &[Id], down: bool) {
    let axis = usize::from(down);
    let chosen: HashSet<&Id> = ids.iter().collect();
    let picked = || canvas.elements().filter(|e| chosen.contains(&e.id));
    let area = area_of(picked().filter(|e| !held(e))).or_else(|| area_of(picked()));
    let Some(area) = area else {
        return;
    };
    let all = with_framed(canvas, ids);
    let sum = 2.0 * area[axis] + area[axis + 2];
    canvas.change(&all, |element| {
        let long = element.area[axis + 2];
        element.area[axis] = sum - element.area[axis] - long;
        if element.angle != 0.0 {
            element.angle = (-element.angle).rem_euclid(std::f32::consts::TAU);
        }
        let turn = |points: &mut Vec<[f32; 2]>| {
            for point in points {
                point[axis] = long - point[axis];
            }
        };
        match &mut element.form {
            Form::Line(line) => turn(&mut line.points),
            Form::Pen(line) => turn(&mut line.points),
            Form::Shape(shape) => *shape = mirrored(*shape, down),
            _ => {}
        }
    });
    let turned: HashSet<&Id> = all.iter().collect();
    let lines = canvas.elements().filter(|e| held(e));
    let lines: Vec<Id> = lines.map(|e| e.id.clone()).collect();
    canvas.change(&lines, |element| {
        if let Form::Line(line) = &mut element.form {
            for end in line.ends.iter_mut().flatten() {
                if turned.contains(&end.to) {
                    end.at[axis] = 1.0 - end.at[axis];
                }
            }
        }
    });
    settle(canvas, &all);
}

/// Brings elements from the box around them into another one, `from` and `to` as left, top, width and
/// height. What stands in a chosen frame goes with it. Letters, and texts that do not wrap, change by
/// what both sides have in common, so that a wider box alone does not make them larger. What is turned
/// keeps its shape, except by quarters.
pub fn resize(canvas: &mut Canvas, ids: &[Id], from: [f32; 4], to: [f32; 4]) {
    let share = [2, 3].map(|i| {
        let share = if from[i] > 0.0 { to[i] / from[i] } else { 1.0 };
        share.max(LEAST)
    });
    let least = share[0].min(share[1]);
    let common = if least > 1.0 {
        least
    } else {
        share[0].max(share[1]).min(1.0)
    };
    let all = with_framed(canvas, ids);
    canvas.change(&all, |element| {
        let own = match &element.form {
            Form::Text(words) if !words.wraps => [common; 2],
            _ => match quarters(element.angle) {
                Some(false) => share,
                Some(true) => [share[1], share[0]],
                None => [least; 2],
            },
        };
        let at = middle(element.area);
        let at = [0, 1].map(|i| to[i] + (at[i] - from[i]) * share[i]);
        let size = [element.area[2] * own[0], element.area[3] * own[1]];
        let area = [
            at[0] - size[0] / 2.0,
            at[1] - size[1] / 2.0,
            size[0],
            size[1],
        ];
        *element = fitted(element, area);
        let letters = |words: &mut Words| words.size = (words.size * common).clamp(1.0, 1_000.0);
        if let Form::Text(words) = &mut element.form {
            letters(words);
        }
        if let Some(words) = &mut element.label {
            letters(words);
        }
    });
    settle(canvas, &all);
}

/// Whether an angle is a number of quarters, and whether that number is odd, so that the sides are
/// swapped.
fn quarters(angle: f32) -> Option<bool> {
    let count = angle / std::f32::consts::FRAC_PI_2;
    let whole = count.round();
    ((count - whole).abs() < 1e-3).then(|| whole.rem_euclid(2.0) == 1.0)
}

/// Turns elements together around a point, in radians, with the clock. What stands in a chosen frame goes
/// with it.
pub fn rotate(canvas: &mut Canvas, ids: &[Id], around: [f32; 2], angle: f32) {
    let all = with_framed(canvas, ids);
    canvas.change(&all, |element| {
        if matches!(&element.form, Form::Line(line) if line.course == Course::Elbow) {
            // Its parts stay level and upright: only its ends turn, and it finds its way again.
            let own = middle(element.area);
            let points = element.points().into_iter();
            let points = points.map(|p| turned(turned(p, own, element.angle), around, angle));
            let points: Vec<[f32; 2]> = points.collect();
            element.angle = 0.0;
            element.set_points(&points);
            if let Form::Line(line) = &mut element.form {
                line.pinned.clear();
            }
            return;
        }
        let [x, y, w, h] = element.area;
        let at = turned(middle([x, y, w, h]), around, angle);
        element.area = [at[0] - w / 2.0, at[1] - h / 2.0, w, h];
        element.angle = (element.angle + angle).rem_euclid(std::f32::consts::TAU);
    });
    settle(canvas, &all);
}

#[cfg(test)]
mod tests;
