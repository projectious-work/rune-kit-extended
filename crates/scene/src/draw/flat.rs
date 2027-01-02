//! Triangles of a 2D scene, the same for the GPU and the CPU.
//!
//! They are made once, in sheets of objects that follow each other, and stay while only the camera
//! moves. What depends on each picture comes on top: the grid, the lines around objects, and an
//! object that somebody moves.

mod lamps;
mod many;
mod shadow;
mod sheet;

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

use rune_kit_extended::model::base::Id;

pub(crate) use self::shadow::Edge;
pub(crate) use self::sheet::{Look, Sheet, Vertex2};
use self::sheet::{Place, meets};
use super::bodies::Palette;
use super::{bytes, grid_step};
use crate::flat::{Camera2, Object2, Picture, Scene2, corners};
use crate::stage::Print;
use crate::tone::{SceneTokens, srgb};

/// Triangles that share a sheet and a picture or have none.
#[derive(Clone, Debug)]
pub(crate) struct Step {
    /// The number of a kept sheet, or nothing for what was made for this picture.
    pub(crate) sheet: Option<u32>,
    pub(crate) picture: Option<Arc<Picture>>,
    pub(crate) corners: Range<u32>,
}

/// The light of a scene.
#[derive(Clone, Debug)]
pub(crate) struct Lit {
    /// The light that is everywhere.
    pub(crate) everywhere: [f32; 3],
    /// What the lamps reach.
    pub(crate) lamps: Rc<Sheet>,
}

/// From points for which the sheets were made to points of the view.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Shift {
    pub(crate) scale: f32,
    pub(crate) by: [f32; 2],
}

impl Default for Shift {
    fn default() -> Shift {
        Shift {
            scale: 1.0,
            by: [0.0; 2],
        }
    }
}

impl Shift {
    pub(crate) fn to_view(self, at: [f32; 2]) -> [f32; 2] {
        [
            at[0] * self.scale + self.by[0],
            at[1] * self.scale + self.by[1],
        ]
    }

    fn back(self, at: [f32; 2]) -> [f32; 2] {
        [
            (at[0] - self.by[0]) / self.scale,
            (at[1] - self.by[1]) / self.scale,
        ]
    }
}

/// What the sheets were made from.
#[derive(Clone, Debug, Default, PartialEq)]
struct Made {
    camera: Camera2,
    size: [f32; 2],
    revision: u64,
    tokens: u64,
    /// The fingerprint of the selection, if the sheets have the lines around it.
    ringed: Option<u64>,
    /// An object that lamps see at another place.
    moved: Option<(Id, [f32; 2])>,
}

/// A 2D scene as triangles.
#[derive(Clone, Debug, Default)]
pub(crate) struct Drawing2 {
    pub(crate) background: [f32; 4],
    /// The size of the view in points.
    pub(crate) size: [f32; 2],
    pub(crate) shift: Shift,
    pub(crate) sheets: Vec<Rc<Sheet>>,
    /// What was made for this picture.
    pub(crate) fresh: Option<Rc<Sheet>>,
    pub(crate) steps: Vec<Step>,
    pub(crate) lit: Option<Lit>,
    made: Made,
    palette: Option<Rc<Palette>>,
}

/// What a view shows of a 2D scene.
pub(crate) struct Look2<'a> {
    pub(crate) scene: &'a Scene2,
    pub(crate) camera: Camera2,
    pub(crate) size: [f32; 2],
    pub(crate) selection: &'a BTreeSet<Id>,
    pub(crate) hover: Option<&'a Id>,
    /// An object that is on its way and where it is now.
    pub(crate) moved: Option<(&'a Id, [f32; 2])>,
    pub(crate) tokens: &'a SceneTokens,
}

/// Width of the line around a selected object and its distance from it, in points.
const RING: f32 = 2.5;
const RING_GAP: f32 = 2.0;
/// The least distance of grid lines in points.
const GRID_LEAST: f32 = 12.0;
/// Objects of one sheet. A change makes the sheet of the object anew.
const SHEET: usize = 256;
/// With more selected objects the sheets have the lines around them.
const MAX_RINGS: usize = 256;
/// With fewer vertices each other zoom makes the sheets anew, so that thin lines keep their width.
const FEW: usize = 20_000;
/// How much a zoom may stretch the sheets of a larger scene.
const STRETCH: f32 = 1.25;
/// How many points the camera may go until all sheets are made anew. The corners are numbers from
/// where it began, and farther away those are too coarse for small things.
const FAR: f32 = 50_000.0;

/// What is drawn for this picture around or instead of an object.
#[derive(Clone, Copy, Default)]
struct Mark {
    ring: Option<[u8; 4]>,
    moved: Option<[f32; 2]>,
}

impl Drawing2 {
    /// The triangles for a look, with as much as possible from those of the picture before.
    pub(crate) fn new(look: &Look2<'_>, old: Option<&Drawing2>) -> Drawing2 {
        let ringed = (look.selection.len() > MAX_RINGS).then(|| {
            let print = |print: Print, id: &Id| print.text(id.as_str());
            look.selection.iter().fold(Print::new(), print).end()
        });
        let made = Made {
            camera: look.camera,
            size: look.size,
            revision: look.scene.revision(),
            tokens: look.tokens.print(Print::new()).end(),
            ringed,
            moved: look.moved.map(|(id, at)| (id.clone(), at)),
        };
        let near = |old: &&Drawing2| old.made.shift(look).by.iter().all(|by| by.abs() < FAR);
        let old = old.filter(|old| old.serves(&made)).filter(near);
        let made = Made {
            camera: old.map_or(made.camera, |old| old.made.camera),
            size: old.map_or(made.size, |old| old.made.size),
            ..made
        };
        let palette = old
            .and_then(|old| old.palette.clone())
            .unwrap_or_else(|| Rc::new(Palette::new(look.tokens)));
        let shift = made.shift(look);
        let [left, top] = shift.back([0.0; 2]);
        let [right, bottom] = shift.back(look.size);
        let seen = [left, top, right, bottom];
        let mut drawing = Drawing2 {
            background: srgb(look.tokens.background),
            size: look.size,
            shift,
            sheets: sheets(look, &made, old, (seen, &palette)),
            lit: lit(look, &made, old, seen),
            made,
            palette: Some(Rc::clone(&palette)),
            ..Drawing2::default()
        };
        drawing.compose(look, seen, &palette);
        drawing
    }

    /// Whether its sheets fit a picture that is made from `made`, apart from objects that changed.
    fn serves(&self, made: &Made) -> bool {
        let own = &self.made;
        let count: usize = self.sheets.iter().map(|sheet| sheet.vertices.len()).sum();
        let factor = made.camera.zoom / own.camera.zoom;
        let zooms = if count < FEW {
            factor == 1.0
        } else {
            (1.0 / STRETCH..=STRETCH).contains(&factor)
        };
        zooms && own.tokens == made.tokens && own.ringed == made.ringed
    }

    /// Puts what was made for this picture between the sheets.
    fn compose(&mut self, look: &Look2<'_>, seen: [f32; 4], palette: &Palette) {
        let [wide, high] = look.size;
        let mut fresh = Sheet::new([0.0, 0.0, wide, high]);
        if self.lit.is_some() {
            // The ground is lit too, so it has to be a figure.
            let ground = bytes(std::mem::take(&mut self.background));
            fresh.fan(&corners([0.0, 0.0, wide, high]), ground);
        }
        fresh.grid(look);
        let marks = look.marks(self.made.ringed.is_some());
        let mut order = vec![(None, 0..fresh.end())];
        for (number, sheet) in self.sheets.iter().enumerate() {
            let (first, mut from) = ((number * SHEET) as u32, 0);
            let end = first + SHEET as u32;
            let own = Some(number as u32);
            for (rank, mark) in marks.range(first..end) {
                let at = (rank - first) as usize;
                let (Some(object), Some(&start), Some(&next)) = (
                    look.scene.ranked(*rank),
                    sheet.starts.get(at),
                    sheet.starts.get(at + 1),
                ) else {
                    continue;
                };
                order.push((own, from..start));
                from = start;
                let begin = fresh.end();
                let place = look.camera.place(look.size, object, mark.moved);
                let far = object.figure.reach() * look.camera.zoom + RING + RING_GAP;
                if fresh.reaches(place.middle, far) {
                    if mark.moved.is_some() {
                        fresh.object(object, place, palette.colors(object.tone)[0], mark.ring);
                    } else if let Some(ring) = mark.ring {
                        fresh.look.own = 255;
                        fresh.ring(object, place, ring);
                        fresh.look = Look::default();
                    }
                }
                order.push((None, begin..fresh.end()));
                if mark.moved.is_some() {
                    from = next;
                }
            }
            if meets(sheet.hull, seen) {
                order.push((own, from..sheet.end()));
            }
        }
        if self.shift != Shift::default() {
            for vertex in &mut fresh.vertices {
                vertex.at = self.shift.back(vertex.at);
            }
        }
        let fresh = fresh.done();
        for (number, corners) in order {
            let sheet = match number {
                Some(number) => self.sheets.get(number as usize).map(|own| &**own),
                None => Some(&fresh),
            };
            let parts = sheet.into_iter().flat_map(|own| own.parts(corners.clone()));
            self.steps.extend(parts.map(|(picture, corners)| Step {
                sheet: number,
                picture: picture.cloned(),
                corners,
            }));
        }
        self.fresh = Some(Rc::new(fresh));
    }
}

impl Made {
    /// From its points to those of a view.
    fn shift(&self, look: &Look2<'_>) -> Shift {
        let scale = look.camera.zoom / self.camera.zoom;
        let by = |own: f32, now: f32, before: f32, size: f32| {
            (own - now) * look.camera.zoom + size / 2.0 - before / 2.0 * scale
        };
        let ([x, y], [nx, ny]) = (self.camera.center, look.camera.center);
        Shift {
            scale,
            by: [
                by(x, nx, self.size[0], look.size[0]),
                by(y, ny, self.size[1], look.size[1]),
            ],
        }
    }
}

/// The part of the view for which new sheets are made: what shows, and more around it if only the
/// camera moves.
fn room(old: Option<&Drawing2>, made: &Made, seen: [f32; 4]) -> [f32; 4] {
    if old.is_none_or(|old| old.made.revision != made.revision) {
        return seen;
    }
    let [left, top, right, bottom] = seen;
    let (x, y) = ((right - left) / 2.0, (bottom - top) / 2.0);
    [left - x, top - y, right + x, bottom + y]
}

/// The objects in sheets. Those of the picture before stay where nothing changed.
fn sheets(
    look: &Look2<'_>,
    made: &Made,
    old: Option<&Drawing2>,
    (seen, palette): ([f32; 4], &Palette),
) -> Vec<Rc<Sheet>> {
    let count = look.scene.objects().len().div_ceil(SHEET);
    let mut kept: Vec<Option<&Rc<Sheet>>> = vec![None; count];
    if let Some(old) = old
        && let Some(changes) = look.scene.changed(old.made.revision)
        && old.sheets.len() == count
    {
        kept = old.sheets.iter().map(Some).collect();
        for at in changes.flatten() {
            let rank = look.scene.rank(at) as usize;
            if let Some(sheet) = kept.get_mut(rank / SHEET) {
                *sheet = None;
            }
        }
    }
    let room = room(old, made, seen);
    let sheet = |(number, kept): (usize, Option<&Rc<Sheet>>)| {
        if let Some(kept) = kept.filter(|own| own.shows(seen)) {
            return Rc::clone(kept);
        }
        let mut sheet = Sheet::new(room);
        for rank in number * SHEET..(number + 1) * SHEET {
            let Some(object) = look.scene.ranked(rank as u32) else {
                break;
            };
            sheet.starts.push(sheet.end());
            let place = made.camera.place(made.size, object, None);
            let far = object.figure.reach() * made.camera.zoom + RING + RING_GAP;
            if sheet.reaches(place.middle, far) {
                let selected = made.ringed.is_some() && look.selection.contains(&object.id);
                let ring = selected.then(|| bytes(srgb(look.tokens.selection)));
                sheet.object(object, place, palette.colors(object.tone)[0], ring);
            }
        }
        sheet.starts.push(sheet.end());
        Rc::new(sheet.done())
    };
    kept.into_iter().enumerate().map(sheet).collect()
}

/// The light of the scene. What the lamps reach stays while only the camera moves.
fn lit(look: &Look2<'_>, made: &Made, old: Option<&Drawing2>, seen: [f32; 4]) -> Option<Lit> {
    let lighting = look.scene.lighting()?;
    let same = |old: &&Drawing2| old.made.revision == made.revision && old.made.moved == made.moved;
    let kept = old.filter(same).and_then(|old| old.lit.as_ref());
    let kept = kept.map(|lit| &lit.lamps).filter(|own| own.shows(seen));
    Some(Lit {
        everywhere: lighting.everywhere.map(|part| part.clamp(0.0, 1.0)),
        lamps: kept.map_or_else(
            || {
                let mut sheet = Sheet::new(room(old, made, seen));
                sheet.lamps(look, (made.camera, made.size), lighting);
                Rc::new(sheet.done())
            },
            Rc::clone,
        ),
    })
}

impl Sheet {
    fn grid(&mut self, look: &Look2<'_>) {
        let Some(distance) = look.scene.grid_distance() else {
            return;
        };
        let zoom = look.camera.zoom;
        let step = grid_step(distance, zoom, GRID_LEAST);
        let [wide, high] = look.size;
        let low = look.camera.to_scene([0.0; 2], look.size);
        let high_end = look.camera.to_scene([wide, high], look.size);
        // Weak lines first, so that the strong ones lie above them.
        for strong in [false, true] {
            let color = if strong {
                look.tokens.axis
            } else {
                look.tokens.grid
            };
            let color = bytes(srgb(color));
            for (axis, (from, to)) in low.into_iter().zip(high_end).enumerate() {
                let (first, last) = ((from / step).floor() as i64, (to / step).ceil() as i64);
                for line in first..=last.min(first + 4096) {
                    if (line % 5 == 0) != strong {
                        continue;
                    }
                    let place = line as f32 * step;
                    let [x, y] = look.camera.to_view([place, place], look.size);
                    let ends = if axis == 0 {
                        [[x, 0.0], [x, high]]
                    } else {
                        [[0.0, y], [wide, y]]
                    };
                    self.line(&ends, false, if strong { 1.0 } else { 0.5 }, color);
                }
            }
        }
    }
}

impl Look2<'_> {
    /// The objects with something of their own in this picture, by their rank from below.
    /// `ringed` says that the lines around the selection are there already.
    fn marks(&self, ringed: bool) -> BTreeMap<u32, Mark> {
        let mut marks: BTreeMap<u32, Mark> = BTreeMap::new();
        let rank = |id: &Id| {
            let at = self.scene.place_of(id)?;
            Some(self.scene.rank(at as u32))
        };
        let color = |color| Some(bytes(srgb(color)));
        if let Some(rank) = self.hover.and_then(rank) {
            marks.entry(rank).or_default().ring = color(self.tokens.hover);
        }
        if ringed {
            if self.hover.is_some_and(|id| self.selection.contains(id)) {
                marks.clear();
            }
        } else {
            for rank in self.selection.iter().filter_map(rank) {
                marks.entry(rank).or_default().ring = color(self.tokens.selection);
            }
        }
        if let Some((id, at)) = self.moved
            && let Some(rank) = rank(id)
        {
            let mark = marks.entry(rank).or_default();
            mark.moved = Some(at);
            if ringed && self.selection.contains(id) {
                mark.ring = color(self.tokens.selection);
            }
        }
        marks
    }
}

impl Camera2 {
    /// Where an object is in a view of this size, also while it is moved.
    fn place(&self, size: [f32; 2], object: &Object2, moved: Option<[f32; 2]>) -> Place {
        Place {
            middle: self.to_view(moved.unwrap_or(object.at), size),
            turn: object.turn.sin_cos(),
            zoom: self.zoom,
        }
    }
}

#[cfg(test)]
mod tests;
