//! Order for many elements: piles by color, tag or author, and rows, columns and grids.

use std::collections::{HashMap, HashSet};

use super::{Canvas, CanvasColor, Element, Form, Hue, Object, Tag, around, bounds, moved, settle};
use crate::model::base::Id;

/// How far each element of a pile shows below the one on top, in points of the drawing.
const SHOWS: f32 = 12.0;
/// The room between piles, as a multiple of that in a pile.
const APART: f32 = 3.0;
/// The most room between elements, in points of the drawing.
const WIDEST: f32 = 1_000.0;

/// What the elements of one pile have in common.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ClusterBy {
    /// The color of their area.
    #[default]
    Color,
    /// Their first tag.
    Tag,
    /// Who wrote the note, or whose card it is.
    Author,
}

/// How elements stand to each other.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Arrangement {
    /// Side by side.
    Row,
    /// One below the other.
    Column,
    /// In rows and columns, about as wide as high.
    #[default]
    Grid,
    /// One upon the other, so that an edge of each shows.
    Pile,
}

/// Elements that belong together.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pile {
    /// The tag or the author. `None` for a color, and for elements without a tag or an author.
    pub name: Option<String>,
    /// The color of the elements or of the tag. `None` for elements without one, and for authors.
    pub color: Option<CanvasColor>,
    /// The elements in the order in which they are read.
    pub members: Vec<Id>,
    /// The box around them.
    pub area: [f32; 4],
}

/// An element or a whole group, which moves as one.
struct Unit {
    /// Its elements, and those that a frame among them holds.
    members: Vec<Id>,
    area: [f32; 4],
    name: Option<String>,
    color: Option<CanvasColor>,
}

/// The name and the color that an element is sorted by.
fn mark(element: &Element, by: ClusterBy) -> (Option<String>, Option<CanvasColor>) {
    let object = match &element.form {
        Form::Object(object) => Some(&**object),
        _ => None,
    };
    match by {
        ClusterBy::Color => {
            let paper = matches!(object, Some(Object::Note(_)));
            let paper = paper.then_some(CanvasColor::Named(Hue::Yellow));
            (None, element.look.fill.or(paper))
        }
        ClusterBy::Tag => {
            let tags: &[Tag] = match object {
                Some(Object::Note(note)) => &note.tags,
                Some(Object::Card(card)) => &card.tags,
                _ => &[],
            };
            let tag = tags.first();
            (tag.map(|t| t.name.clone()), tag.map(|t| t.color))
        }
        ClusterBy::Author => {
            let name = match object {
                Some(Object::Note(note)) => note.author.clone(),
                Some(Object::Card(card)) => card.person.clone(),
                _ => None,
            };
            (name, None)
        }
    }
}

/// Whether the element keeps its place: it is locked, or an arrow that follows others.
fn stays(element: &Element) -> bool {
    element.locked
        || matches!(&element.form, Form::Line(line) if line.ends.iter().any(Option::is_some))
}

/// The box around two boxes.
fn joined(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    let corners = |[x, y, w, h]: [f32; 4]| [[x, y], [x + w, y + h]];
    around(&[corners(a), corners(b)].concat())
}

/// What the identities stand for, in the order in which it is read: rows from the top, each from the
/// left. An element whose frame is there too moves with it.
fn units(canvas: &Canvas, ids: &[Id], by: ClusterBy) -> Vec<Unit> {
    let ids: HashSet<&Id> = ids.iter().collect();
    let mut places: HashMap<&Id, usize> = HashMap::new();
    let mut out: Vec<Unit> = Vec::new();
    for element in canvas.elements().filter(|e| ids.contains(&e.id)) {
        let framed = element.frame.as_ref().is_some_and(|id| ids.contains(id));
        if framed || stays(element) {
            continue;
        }
        let (name, color) = mark(element, by);
        let area = bounds(element);
        let place = element.groups.last().and_then(|group| {
            let next = out.len();
            let place = *places.entry(group).or_insert(next);
            (place != next).then_some(place)
        });
        if let Some(unit) = place.and_then(|at| out.get_mut(at)) {
            unit.members.push(element.id.clone());
            unit.area = joined(unit.area, area);
            unit.name = unit.name.take().or(name);
            unit.color = unit.color.or(color);
        } else {
            out.push(Unit {
                members: vec![element.id.clone()],
                area,
                name,
                color,
            });
        }
    }
    // What a chosen frame holds goes where the frame goes.
    let mut frames: HashMap<&Id, Vec<Id>> = HashMap::new();
    for element in canvas.elements().filter(|e| !e.locked) {
        if let Some(frame) = element.frame.as_ref().filter(|id| ids.contains(id)) {
            frames.entry(frame).or_default().push(element.id.clone());
        }
    }
    for unit in &mut out {
        let held: Vec<Id> = unit
            .members
            .iter()
            .filter_map(|id| frames.remove(id))
            .flatten()
            .collect();
        unit.members.extend(held);
    }
    read(out)
}

/// Sorts into rows: what begins above the middle of the first of a row belongs to it.
fn read(mut units: Vec<Unit>) -> Vec<Unit> {
    units.sort_by(|a, b| a.area[1].total_cmp(&b.area[1]));
    let mut row = 0;
    while let Some(first) = units.get(row) {
        let middle = first.area[1] + first.area[3] / 2.0;
        let more = units[row..].iter().skip(1);
        let end = row + 1 + more.take_while(|u| u.area[1] < middle).count();
        units[row..end].sort_by(|a, b| a.area[0].total_cmp(&b.area[0]));
        row = end;
    }
    units
}

/// The left top corners of boxes of these sizes, and the size of all.
fn places(sizes: &[[f32; 2]], arrangement: Arrangement, gap: f32) -> (Vec<[f32; 2]>, [f32; 2]) {
    let columns = match arrangement {
        Arrangement::Row => sizes.len(),
        Arrangement::Column => 1,
        Arrangement::Grid => (1..).find(|c| c * c >= sizes.len()).unwrap_or(1),
        Arrangement::Pile => {
            let place = |at: usize| [at as f32 * SHOWS; 2];
            let far = |i: usize| {
                let ends = sizes
                    .iter()
                    .enumerate()
                    .map(|(at, size)| place(at)[i] + size[i]);
                ends.fold(0.0, f32::max)
            };
            return ((0..sizes.len()).map(place).collect(), [far(0), far(1)]);
        }
    }
    .max(1);
    let mut wide = vec![0.0_f32; columns.min(sizes.len())];
    let mut high = vec![0.0_f32; sizes.len().div_ceil(columns)];
    for (at, [w, h]) in sizes.iter().enumerate() {
        wide[at % columns] = wide[at % columns].max(*w);
        high[at / columns] = high[at / columns].max(*h);
    }
    let starts = |sizes: &[f32]| {
        let mut at = 0.0;
        let starts: Vec<f32> = sizes
            .iter()
            .map(|size| {
                let start = at;
                at += size + gap;
                start
            })
            .collect();
        (starts, (at - gap).max(0.0))
    };
    let ((left, w), (top, h)) = (starts(&wide), starts(&high));
    let place = |at: usize| [left[at % columns], top[at / columns]];
    ((0..sizes.len()).map(place).collect(), [w, h])
}

/// The room between elements that can be used.
fn usable(gap: f32) -> f32 {
    if gap.is_finite() {
        gap.clamp(0.0, WIDEST)
    } else {
        0.0
    }
}

/// Moves the units so that their boxes begin at these places. Arrows follow.
fn put<'a>(canvas: &mut Canvas, units: impl Iterator<Item = (&'a Unit, [f32; 2])>) {
    let ways: HashMap<&Id, [f32; 2]> = units
        .flat_map(|(unit, [x, y])| {
            let by = [x - unit.area[0], y - unit.area[1]];
            unit.members.iter().map(move |id| (id, by))
        })
        .collect();
    let ids: Vec<Id> = ways.keys().map(|id| (*id).clone()).collect();
    canvas.change(&ids, |element| {
        if let Some(by) = ways.get(&element.id) {
            *element = moved(element, *by);
        }
    });
    settle(canvas, &ids);
}

/// The left top corner of the box around all units.
fn corner(units: &[Unit]) -> [f32; 2] {
    let least = |i: usize| {
        units
            .iter()
            .map(|u| u.area[i])
            .fold(f32::INFINITY, f32::min)
    };
    [least(0), least(1)]
}

/// Puts the elements in order from where the first ones are, `gap` points apart. A group and a frame
/// with what it holds move as one; locked elements stay, and arrows follow what they hold on to.
pub fn lay_out(canvas: &mut Canvas, ids: &[Id], arrangement: Arrangement, gap: f32) {
    let units = units(canvas, ids, ClusterBy::Color);
    let sizes: Vec<[f32; 2]> = units.iter().map(|u| [u.area[2], u.area[3]]).collect();
    let (places, _) = places(&sizes, arrangement, usable(gap));
    let [x, y] = corner(&units);
    let places = places.into_iter().map(|p| [p[0] + x, p[1] + y]);
    put(canvas, units.iter().zip(places));
}

/// The units of each pile, the one without a mark last.
fn sorted(units: Vec<Unit>, by: ClusterBy) -> Vec<Vec<Unit>> {
    let mut known: HashMap<(Option<String>, Option<CanvasColor>), usize> = HashMap::new();
    let mut out: Vec<Vec<Unit>> = Vec::new();
    let mut bare = Vec::new();
    for unit in units {
        if unit.name.is_none() && unit.color.is_none() {
            bare.push(unit);
            continue;
        }
        // Tags with the same name are the same, whatever their color.
        let color = unit.color.filter(|_| by == ClusterBy::Color);
        let next = out.len();
        let place = *known.entry((unit.name.clone(), color)).or_insert(next);
        if place == next {
            out.push(Vec::new());
        }
        out[place].push(unit);
    }
    if !bare.is_empty() {
        out.push(bare);
    }
    out
}

fn pile(units: &[Unit]) -> Pile {
    let first = units.first();
    Pile {
        name: first.and_then(|u| u.name.clone()),
        color: first.and_then(|u| u.color),
        members: units.iter().flat_map(|u| u.members.clone()).collect(),
        area: units
            .iter()
            .map(|u| u.area)
            .reduce(joined)
            .unwrap_or_default(),
    }
}

/// Sorts elements into piles by what they have in common, without moving them. The piles are in the
/// order in which they are read, and what has no such mark is in the last one.
pub fn cluster(canvas: &Canvas, ids: &[Id], by: ClusterBy) -> Vec<Pile> {
    let piles = sorted(units(canvas, ids, by), by);
    piles.iter().map(|units| pile(units)).collect()
}

/// Like [`cluster`], and puts the piles side by side, the elements of each in this arrangement and
/// `gap` points apart. The areas are those of the new places.
pub fn cluster_out(
    canvas: &mut Canvas,
    ids: &[Id],
    by: ClusterBy,
    arrangement: Arrangement,
    gap: f32,
) -> Vec<Pile> {
    let gap = usable(gap);
    let units = units(canvas, ids, by);
    let [mut left, top] = corner(&units);
    let piles = sorted(units, by);
    let mut ways = Vec::new();
    let mut out = Vec::new();
    for units in &piles {
        let sizes: Vec<[f32; 2]> = units.iter().map(|u| [u.area[2], u.area[3]]).collect();
        let (places, [w, h]) = places(&sizes, arrangement, gap);
        let places = places.into_iter().map(|p| [p[0] + left, p[1] + top]);
        ways.extend(units.iter().zip(places));
        out.push(Pile {
            area: [left, top, w, h],
            ..pile(units)
        });
        left += w + APART * gap.max(SHOWS);
    }
    put(canvas, ways.into_iter());
    out
}

#[cfg(test)]
#[path = "cluster_tests.rs"]
mod tests;
