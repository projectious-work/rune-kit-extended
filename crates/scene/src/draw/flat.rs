//! Triangles of a 2D scene in points of its view, the same for the GPU and the CPU.

mod lamps;
mod many;
mod shadow;

use std::collections::BTreeSet;
use std::f32::consts::TAU;
use std::ops::Range;
use std::sync::Arc;

use rune_kit_extended::model::base::Id;

pub(crate) use self::shadow::Edge;
use super::{bytes, grid_step};
use crate::flat::{Camera2, Figure, Object2, Picture, Scene2, corners};
use crate::tone::{SceneTokens, srgb};

/// A corner of a triangle.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct Vertex2 {
    /// In points of the view.
    pub(crate) at: [f32; 2],
    /// In pixels of the picture, or from -1 to 1 across something round or a light.
    pub(crate) uv: [f32; 2],
    /// sRGB, not multiplied by its opacity.
    pub(crate) color: [u8; 4],
    pub(crate) look: Look,
}

/// How a corner takes its color.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct Look {
    /// 255 if light does not matter to it, else 0.
    pub(crate) own: u8,
    /// 255 if it adds to what is below, else 0.
    pub(crate) adds: u8,
    /// 0, or 1 to 255 for something round, from a sharp to a soft edge.
    pub(crate) round: u8,
    /// Nothing; the size has to be a multiple of four.
    pub(crate) rest: u8,
}

/// Triangles that share a picture or have none.
#[derive(Clone, Debug)]
pub(crate) struct Batch {
    pub(crate) picture: Option<Arc<Picture>>,
    pub(crate) corners: Range<u32>,
}

/// What the lamps of a scene reach.
#[derive(Clone, Debug)]
pub(crate) struct Lit {
    /// The light that is everywhere.
    pub(crate) everywhere: [f32; 3],
    pub(crate) corners: Range<u32>,
}

/// A 2D scene as triangles.
#[derive(Clone, Debug, Default)]
pub(crate) struct Drawing2 {
    pub(crate) background: [f32; 4],
    /// The size of the view in points.
    pub(crate) size: [f32; 2],
    pub(crate) vertices: Vec<Vertex2>,
    pub(crate) corners: Vec<u32>,
    pub(crate) batches: Vec<Batch>,
    pub(crate) lit: Option<Lit>,
    /// The look of the corners that come next.
    look: Look,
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

impl Drawing2 {
    pub(crate) fn new(look: &Look2<'_>) -> Drawing2 {
        let tokens = look.tokens;
        let mut drawing = Drawing2 {
            background: srgb(tokens.background),
            size: look.size,
            ..Drawing2::default()
        };
        if let Some(lighting) = look.scene.lighting() {
            drawing.lamps(look, lighting);
            // The ground is lit too, so it has to be a figure.
            let ground = bytes(std::mem::take(&mut drawing.background));
            let [wide, high] = look.size;
            drawing.fan(&corners([0.0, 0.0, wide, high]), ground);
        }
        drawing.grid(look);
        for object in look.scene.from_below() {
            let place = look.place(object);
            let middle = place.middle;
            let reach = object.figure.reach() * look.camera.zoom + RING + RING_GAP;
            let shows = (0..2).all(|axis| {
                let size = look.size.get(axis).copied().unwrap_or(0.0);
                let middle = middle.get(axis).copied().unwrap_or(0.0);
                middle + reach >= 0.0 && middle - reach <= size
            });
            if !shows {
                continue;
            }
            let ring = if look.selection.contains(&object.id) {
                Some(tokens.selection)
            } else if look.hover == Some(&object.id) {
                Some(tokens.hover)
            } else {
                None
            };
            if let Some(ring) = ring {
                drawing.look.own = 255;
                drawing.ring(object, place, bytes(srgb(ring)));
            }
            let [color, _] = tokens.colors(object.tone);
            drawing.look.own = if object.glows { 255 } else { 0 };
            drawing.figure(object, place, bytes(srgb(color)));
            drawing.look = Look::default();
        }
        drawing
    }

    fn vertex(&mut self, at: [f32; 2], color: [u8; 4]) -> u32 {
        self.vertex_at(at, [0.0; 2], color)
    }

    fn vertex_at(&mut self, at: [f32; 2], uv: [f32; 2], color: [u8; 4]) -> u32 {
        let look = self.look;
        self.vertices.push(Vertex2 {
            at,
            uv,
            color,
            look,
        });
        self.vertices.len() as u32 - 1
    }

    /// Two triangles from four corners in order around them, each with its place in the picture.
    fn quad(
        &mut self,
        picture: Option<&Arc<Picture>>,
        corners: [([f32; 2], [f32; 2]); 4],
        color: [u8; 4],
    ) {
        let first = self.vertices.len() as u32;
        for (at, uv) in corners {
            self.vertex_at(at, uv, color);
        }
        self.push(picture, [0, 1, 2, 0, 2, 3].map(|i| first + i));
    }

    /// Adds corners of triangles to the batch of `picture`.
    fn push(&mut self, picture: Option<&Arc<Picture>>, corners: impl IntoIterator<Item = u32>) {
        let from = self.corners.len() as u32;
        self.corners.extend(corners);
        let to = self.corners.len() as u32;
        let number = |picture: Option<&Arc<Picture>>| picture.map(|p| p.number());
        match self.batches.last_mut() {
            Some(last) if number(last.picture.as_ref()) == number(picture) => {
                last.corners.end = to;
            }
            _ => self.batches.push(Batch {
                picture: picture.cloned(),
                corners: from..to,
            }),
        }
    }

    /// Fills an outline whose corners all see its first one.
    fn fan(&mut self, outline: &[[f32; 2]], color: [u8; 4]) {
        let first = self.vertices.len() as u32;
        for at in outline {
            self.vertex(*at, color);
        }
        let count = outline.len() as u32;
        self.push(
            None,
            (2..count).flat_map(|i| [first, first + i - 1, first + i]),
        );
    }

    /// Draws a line through points with square ends, `width` points wide.
    fn line(&mut self, points: &[[f32; 2]], closed: bool, width: f32, color: [u8; 4]) {
        let half = width / 2.0;
        let close = closed.then(|| points.first()).flatten();
        let next = points.iter().skip(1).chain(close);
        for (&[ax, ay], &[bx, by]) in points.iter().zip(next) {
            let (dx, dy) = (bx - ax, by - ay);
            let long = dx.hypot(dy);
            if long <= 0.0 {
                continue;
            }
            // Longer by half the width at both ends, so that corners close.
            let (dx, dy) = (dx / long * half, dy / long * half);
            let corners = [
                [ax - dx - dy, ay - dy + dx],
                [ax - dx + dy, ay - dy - dx],
                [bx + dx + dy, by + dy - dx],
                [bx + dx - dy, by + dy + dx],
            ];
            self.fan(&corners, color);
        }
    }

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

    fn figure(&mut self, object: &Object2, place: Place, color: [u8; 4]) {
        match &object.figure {
            Figure::Circle { radius } => self.fan(&place.circle(*radius), color),
            Figure::Box {
                width,
                height,
                corner,
            } => self.fan(&place.rounded([*width, *height], *corner), color),
            Figure::Polygon(polygon) => {
                let first = self.vertices.len() as u32;
                for corner in polygon.corners() {
                    self.vertex(place.at(*corner), color);
                }
                let corners = polygon.triangles().as_flattened();
                self.push(None, corners.iter().map(|i| first + i));
            }
            Figure::Line { points, width } => {
                let points: Vec<_> = points.iter().map(|p| place.at(*p)).collect();
                self.line(&points, false, (width * place.zoom).max(1.0), color);
            }
            Figure::Sprite {
                picture,
                part: [left, top, wide, high],
                width,
                height,
                mirrored,
            } => {
                let (x, y) = (width / 2.0, height / 2.0);
                let x = if *mirrored { -x } else { x };
                let (u, v) = (*left as f32, *top as f32);
                let (right, bottom) = (u + *wide as f32, v + *high as f32);
                let corners = [
                    ([-x, -y], [u, v]),
                    ([x, -y], [right, v]),
                    ([x, y], [right, bottom]),
                    ([-x, y], [u, bottom]),
                ];
                let corners = corners.map(|(corner, uv)| (place.at(corner), uv));
                self.quad(Some(picture), corners, [255; 4]);
            }
            Figure::Tiles(tiles) => self.tiles(tiles, place),
            Figure::Sparks(sparks) => self.sparks(sparks, place),
        }
    }

    /// The line around an object that is selected or under the pointer.
    fn ring(&mut self, object: &Object2, place: Place, color: [u8; 4]) {
        let gap = (RING_GAP + RING / 2.0) / place.zoom;
        match &object.figure {
            Figure::Circle { radius } => {
                self.line(&place.circle(radius + gap), true, RING, color);
            }
            Figure::Box {
                width,
                height,
                corner,
            } => {
                let size = [width + 2.0 * gap, height + 2.0 * gap];
                let outline = place.rounded(size, corner + gap);
                self.line(&outline, true, RING, color);
            }
            Figure::Sprite { width, height, .. } => {
                let size = [width + 2.0 * gap, height + 2.0 * gap];
                self.line(&place.rounded(size, 0.0), true, RING, color);
            }
            Figure::Polygon(polygon) => {
                let corners = polygon.corners().iter();
                let outline: Vec<_> = corners.map(|p| place.at(*p)).collect();
                self.line(&outline, true, 2.0 * (RING + RING_GAP), color);
            }
            Figure::Line { points, width } => {
                let points: Vec<_> = points.iter().map(|p| place.at(*p)).collect();
                let width = width * place.zoom + 2.0 * (RING + RING_GAP);
                self.line(&points, false, width, color);
            }
            Figure::Tiles(tiles) => {
                let [right, bottom] = tiles.end();
                let outline = corners([-gap, -gap, right + gap, bottom + gap]);
                self.line(&outline.map(|p| place.at(p)), true, RING, color);
            }
            Figure::Sparks(_) => {}
        }
    }
}

impl Look2<'_> {
    /// Where an object is, also while it is moved.
    fn place(&self, object: &Object2) -> Place {
        let at = match self.moved {
            Some((id, at)) if *id == object.id => at,
            _ => object.at,
        };
        Place {
            middle: self.camera.to_view(at, self.size),
            turn: object.turn.sin_cos(),
            zoom: self.camera.zoom,
        }
    }
}

/// Where an object is in the view.
#[derive(Clone, Copy)]
struct Place {
    middle: [f32; 2],
    /// Sine and cosine of the turn.
    turn: (f32, f32),
    zoom: f32,
}

impl Place {
    fn at(self, [x, y]: [f32; 2]) -> [f32; 2] {
        let (sin, cos) = self.turn;
        [
            self.middle[0] + (x * cos - y * sin) * self.zoom,
            self.middle[1] + (x * sin + y * cos) * self.zoom,
        ]
    }

    /// The place of the object that is here in the view.
    fn back(self, [x, y]: [f32; 2]) -> [f32; 2] {
        let (sin, cos) = self.turn;
        let (x, y) = (x - self.middle[0], y - self.middle[1]);
        [
            (x * cos + y * sin) / self.zoom,
            (y * cos - x * sin) / self.zoom,
        ]
    }

    /// Enough parts that a circle of this radius looks round.
    fn parts(self, radius: f32) -> u32 {
        let points = radius * self.zoom;
        ((points.max(0.0).sqrt() * 5.0) as u32).clamp(8, 128)
    }

    fn circle(self, radius: f32) -> Vec<[f32; 2]> {
        let parts = self.parts(radius);
        (0..parts)
            .map(|part| {
                let (sin, cos) = (TAU * part as f32 / parts as f32).sin_cos();
                self.at([cos * radius, sin * radius])
            })
            .collect()
    }

    /// The outline of a rectangle with round corners.
    fn rounded(self, [width, height]: [f32; 2], corner: f32) -> Vec<[f32; 2]> {
        let corner = corner.clamp(0.0, width.min(height) / 2.0);
        let (x, y) = (width / 2.0 - corner, height / 2.0 - corner);
        let steps = if corner * self.zoom < 0.5 {
            0
        } else {
            self.parts(corner).div_ceil(4)
        };
        let quarter = |(turn, x, y): (f32, f32, f32)| {
            (0..=steps).map(move |step| {
                let angle = TAU / 4.0 * (turn + step as f32 / steps.max(1) as f32);
                let (sin, cos) = angle.sin_cos();
                self.at([x + cos * corner, y + sin * corner])
            })
        };
        [(0.0, x, y), (1.0, -x, y), (2.0, -x, -y), (3.0, x, -y)]
            .into_iter()
            .flat_map(quarter)
            .collect()
    }
}
