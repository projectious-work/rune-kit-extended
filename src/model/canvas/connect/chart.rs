//! Quick flow charts: a new shape beside another one, and the way from shape to shape.

use super::super::drawing::Canvas;
use super::super::element::{Attachment, Course, Element, Form, Head};
use super::super::geometry::{bounds, middle};
use super::{GAP, settle};
use crate::model::base::{Id, ModelError};

/// The room between a shape and the one that grows from it, in points.
const NEXT: f32 = 100.0;
/// The room between shapes that grow from the same side, in points.
const APART: f32 = 40.0;
/// The room that a new shape keeps to others, in points.
const FREE: f32 = 16.0;
/// How many places beside each other are tried.
const PLACES: usize = 200;

/// A side of an element.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Side {
    /// The left one.
    Left,
    /// The upper one.
    Top,
    /// The right one.
    Right,
    /// The lower one.
    Bottom,
}

impl Side {
    fn way(self) -> [f32; 2] {
        match self {
            Side::Left => [-1.0, 0.0],
            Side::Top => [0.0, -1.0],
            Side::Right => [1.0, 0.0],
            Side::Bottom => [0.0, 1.0],
        }
    }
}

/// Adds a copy of the element `from` without its text beside it, joined by an arrow, for quick flow
/// charts. Where another element is in the way, the new one goes beside it, so that several of them
/// fan out. Gives the identity of the new shape.
///
/// # Errors
///
/// An unknown identity, an element that is no shape, or a full canvas.
pub fn grow(canvas: &mut Canvas, from: &Id, side: Side) -> Result<Id, ModelError> {
    let source = canvas
        .get(from)
        .ok_or_else(|| ModelError::UnknownId { id: from.clone() })?;
    let kind = match source.form {
        Form::Rectangle => "rectangle",
        Form::Diamond => "diamond",
        Form::Ellipse => "ellipse",
        Form::Shape(_) => "shape",
        _ => return Err(ModelError::InvalidDomain),
    };
    let by = free_place(canvas, source, side);
    let mut shape = source.clone();
    shape.id = canvas.free_id(kind);
    // Another hand, or the two would waver in the same way.
    shape.seed = Element::new(shape.id.clone(), Form::Rectangle, [0.0; 4]).seed;
    shape.area[0] += by[0];
    shape.area[1] += by[1];
    shape.label = None;
    shape.link = None;
    shape.locked = false;
    shape.groups.clear();
    shape.frame = source.frame.clone().filter(|frame| {
        let area = canvas.get(frame).map(bounds);
        area.is_some_and(|area| covers(area, bounds(&shape)))
    });
    let points = [middle(source.area), middle(shape.area)];
    let mut arrow = Element::line(canvas.free_id("arrow"), &points, [Head::None, Head::Arrow]);
    arrow.look = source.look;
    arrow.look.fill = None;
    arrow.frame.clone_from(&shape.frame);
    if let Form::Line(line) = &mut arrow.form {
        line.course = Course::Elbow;
        let way = side.way();
        // A turned shape has no level sides; there the arrow finds its own.
        let far = if source.angle == 0.0 { 0.5 } else { 0.0 };
        let end = |to: &Id, sign: f32| {
            let at = way.map(|v| 0.5 + v * far * sign);
            let to = to.clone();
            Some(Attachment { to, at, gap: GAP })
        };
        line.ends = [end(from, 1.0), end(&shape.id, -1.0)];
    }
    let (id, joint) = (shape.id.clone(), arrow.id.clone());
    canvas.add_all([shape, arrow])?;
    settle(canvas, &[joint]);
    Ok(id)
}

fn covers(outer: [f32; 4], inner: [f32; 4]) -> bool {
    (0..2).all(|i| outer[i] <= inner[i] && inner[i] + inner[i + 2] <= outer[i] + outer[i + 2])
}

/// How far the new shape stands from the old one: straight ahead, or where nothing else is, in turns on
/// both sides.
fn free_place(canvas: &Canvas, source: &Element, side: Side) -> [f32; 2] {
    let area = bounds(source);
    let way = side.way();
    let axis = usize::from(way[0] == 0.0);
    let ahead = way[axis] * (area[axis + 2] + NEXT);
    let step = area[3 - axis] + APART;
    let at = |aside: f32| {
        let mut by = [0.0; 2];
        by[axis] = ahead;
        by[1 - axis] = aside * step;
        by
    };
    // Only what stands in the row of the new shapes can be in the way. Arrows are not, nor is what
    // the old shape itself stands in.
    let taken: Vec<[f32; 4]> = canvas
        .elements()
        .filter(|e| e.holds_arrows() && !matches!(e.form, Form::Frame(_)))
        .map(bounds)
        .filter(|other| {
            let low = area[axis] + ahead - FREE;
            other[axis] < low + area[axis + 2] + 2.0 * FREE
                && other[axis] + other[axis + 2] > low
                && !covers(*other, area)
        })
        .collect();
    (0..PLACES)
        .map(|place| {
            let far = place.div_ceil(2) as f32;
            at(if place % 2 == 1 { far } else { -far })
        })
        .find(|by| {
            taken.iter().all(|other| {
                (0..2).any(|i| {
                    let low = area[i] + by[i] - FREE;
                    other[i] >= low + area[i + 2] + 2.0 * FREE || other[i] + other[i + 2] <= low
                })
            })
        })
        .unwrap_or_else(|| at(0.0))
}

/// The element on this side of `from` that an arrow joins with it, whichever way the arrow points: the
/// nearest one if there are several. With it, the keyboard walks through a flow chart.
pub fn joined(canvas: &Canvas, from: &Id, side: Side) -> Option<Id> {
    let source = canvas.get(from)?;
    let here = middle(source.area);
    let way = side.way();
    let others: Vec<&Id> = canvas
        .elements()
        .filter_map(|element| match &element.form {
            Form::Line(line) => match &line.ends {
                [Some(a), Some(b)] if a.to == *from => Some(&b.to),
                [Some(a), Some(b)] if b.to == *from => Some(&a.to),
                _ => None,
            },
            _ => None,
        })
        .collect();
    canvas
        .elements()
        .filter(|e| e.id != *from && others.contains(&&e.id))
        .filter_map(|element| {
            let there = middle(element.area);
            let [dx, dy] = [there[0] - here[0], there[1] - here[1]];
            let ahead = dx * way[0] + dy * way[1];
            let aside = (dx * way[1]).abs() + (dy * way[0]).abs();
            // The sides of the two boxes decide: whoever begins behind this side is on it.
            let (a, b) = (bounds(source), bounds(element));
            let axis = usize::from(way[0] == 0.0);
            let behind = if way[axis] > 0.0 {
                b[axis] >= a[axis] + a[axis + 2]
            } else {
                b[axis] + b[axis + 2] <= a[axis]
            };
            (ahead > 0.0 && (behind || ahead >= aside)).then_some((aside + ahead, element))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, element)| element.id.clone())
}
