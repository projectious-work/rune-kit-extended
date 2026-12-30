//! Changes of the points of a line, for an editor of lines.

use std::collections::BTreeMap;

use super::super::drawing::Canvas;
use super::super::element::{Attachment, Connector, Course, Element, Form, POINTS};
use super::elbow::{Pin, Route};
use super::{Beside, laid, pins_of, plain, put, settle};
use crate::model::base::Id;

fn line_of<'a>(canvas: &'a Canvas, id: &Id) -> Option<(&'a Element, &'a Connector)> {
    let element = canvas.get(id)?;
    match &element.form {
        Form::Line(line) => Some((element, line)),
        _ => None,
    }
}

/// Changes the points and the ends of a line, and lets it find its way again.
fn change(
    canvas: &mut Canvas,
    id: &Id,
    points: Vec<[f32; 2]>,
    ends: [Option<Attachment>; 2],
) -> bool {
    let before = canvas.get(id).cloned();
    canvas.change(std::slice::from_ref(id), |element| {
        element.angle = 0.0;
        element.set_points(&points);
        if let Form::Line(line) = &mut element.form {
            line.ends = ends.clone();
        }
    });
    settle(canvas, std::slice::from_ref(id));
    canvas.get(id) != before.as_ref()
}

/// Adds a point to a line, `before` the one with this number: 0 begins the line there, the count of its
/// points ends it there. The end of an arrow that is no longer the end lets go. An elbow line finds its
/// points itself and takes none. Gives whether the line has changed.
pub fn add_point(canvas: &mut Canvas, id: &Id, before: usize, at: [f32; 2]) -> bool {
    let Some((element, line)) = line_of(canvas, id) else {
        return false;
    };
    let mut points = plain(element);
    if line.course == Course::Elbow || before > points.len() || points.len() >= POINTS {
        return false;
    }
    let mut ends = line.ends.clone();
    if before == 0 {
        ends[0] = None;
    } else if before == points.len() {
        ends[1] = None;
    }
    points.insert(before, at);
    change(canvas, id, points, ends)
}

/// Moves a point of a line. The first and the last one then hold on to `hold`, or to nothing; those
/// between them ignore it. A line that ends where it starts stays closed. An elbow line moves only at
/// its ends; for the rest of it there is [`move_part`]. Gives whether the line has changed.
pub fn move_point(
    canvas: &mut Canvas,
    id: &Id,
    index: usize,
    to: [f32; 2],
    hold: Option<Attachment>,
) -> bool {
    let Some((element, line)) = line_of(canvas, id) else {
        return false;
    };
    let mut points = plain(element);
    let last = points.len().saturating_sub(1);
    let end = [0, last].iter().position(|end| *end == index);
    if index > last || (line.course == Course::Elbow && end.is_none()) {
        return false;
    }
    let mut ends = line.ends.clone();
    let closed = super::super::geometry::closed(&points) && ends == [None, None];
    points[index] = to;
    if let Some(end) = end {
        if closed && hold.is_none() {
            points[last - index] = to;
        }
        ends[end] = hold;
    }
    change(canvas, id, points, ends)
}

/// Takes points away from a line, which keeps at least two. The end of an arrow whose point goes lets
/// go. A line that ends where it starts stays closed. An elbow line finds its points itself and
/// loses none. Gives whether the line has changed.
pub fn remove_points(canvas: &mut Canvas, id: &Id, gone: &[usize]) -> bool {
    let Some((element, line)) = line_of(canvas, id) else {
        return false;
    };
    let mut points = plain(element);
    let last = points.len().saturating_sub(1);
    if line.course == Course::Elbow {
        return false;
    }
    let mut ends = line.ends.clone();
    let closed = super::super::geometry::closed(&points);
    if closed {
        // The first and the last one are the same corner.
        points.pop();
    }
    let goes = |at: usize| gone.contains(&at) || (closed && at == 0 && gone.contains(&last));
    let mut left: Vec<[f32; 2]> = points
        .iter()
        .enumerate()
        .filter(|(at, _)| !goes(*at))
        .map(|(_, point)| *point)
        .collect();
    if closed && left.len() > 2 {
        left.extend(left.first().copied());
    }
    if left.len() < 2 || left.len() == last + 1 {
        return false;
    }
    if goes(0) {
        ends[0] = None;
    }
    if goes(last) {
        ends[1] = None;
    }
    change(canvas, id, left, ends)
}

/// Moves a part of an elbow line to a place: a level part up or down, an upright one left or right. It
/// stays there when the line finds its way again. Part 0 goes from the first point to the second. Gives
/// the number that the part now has, because the way around it can have more or fewer points; nothing
/// if there is no such part, or no more need of it.
pub fn move_part(canvas: &mut Canvas, id: &Id, part: usize, to: [f32; 2]) -> Option<usize> {
    let (element, line) = line_of(canvas, id)?;
    if line.course != Course::Elbow {
        return None;
    }
    let points = plain(element);
    let own = Pin::of(*points.get(part)?, *points.get(part.checked_add(1)?)?)?;
    let set = Pin {
        axis: own.axis,
        at: to[1 - own.axis],
    };
    let pins = |numbers: &mut dyn Iterator<Item = &usize>| -> Vec<Pin> {
        let part = |at: &usize| Pin::of(*points.get(*at)?, *points.get(at.checked_add(1)?)?);
        numbers.filter_map(part).collect()
    };
    let mut all = pins(&mut line.pinned.iter().filter(|at| **at < part));
    all.push(set);
    all.extend(pins(&mut line.pinned.iter().filter(|at| **at > part)));
    let route = again(canvas, element, line, &all);
    let found = route.pinned.iter().copied().find(|at| {
        let now = Pin::of(route.points[*at], route.points[*at + 1]);
        now.is_some_and(|now| now.axis == set.axis && (now.at - set.at).abs() < 0.1)
    });
    put(canvas, BTreeMap::from([(id.clone(), route)]));
    found
}

/// Lets a part of an elbow line that the user has moved find its place itself again. Gives whether the
/// line has changed.
pub fn free_part(canvas: &mut Canvas, id: &Id, part: usize) -> bool {
    let Some((element, line)) = line_of(canvas, id) else {
        return false;
    };
    if !line.pinned.contains(&part) {
        return false;
    }
    let mut fewer = line.clone();
    fewer.pinned.retain(|at| *at != part);
    let route = again(canvas, element, line, &pins_of(element, &fewer));
    put(canvas, BTreeMap::from([(id.clone(), route)]));
    true
}

/// Leads a straight or curved arrow of two points that starts and ends at the same element around its
/// corner, where one can see it. Gives whether the line has changed.
pub fn loop_out(canvas: &mut Canvas, id: &Id) -> bool {
    let Some((element, line)) = line_of(canvas, id) else {
        return false;
    };
    let itself = matches!(&line.ends, [Some(a), Some(b)] if a.to == b.to);
    if !itself || line.points.len() != 2 || line.course == Course::Elbow {
        return false;
    }
    let mut elbow = line.clone();
    elbow.course = Course::Elbow;
    let route = again(canvas, element, &elbow, &[]);
    let ends = line.ends.clone();
    change(canvas, id, route.points, ends)
}

/// The way of one line with these parts set.
fn again(canvas: &Canvas, element: &Element, line: &Connector, pins: &[Pin]) -> Route {
    let ends = line.ends.iter().flatten();
    let targets = ends
        .filter_map(|end| Some((&end.to, canvas.get(&end.to)?)))
        .filter(|(_, to)| to.holds_arrows())
        .collect();
    let beside = Beside::of(canvas, &[(element, line)], &targets);
    laid(element, line, &targets, &beside, pins)
}
