//! Triangles of the objects of a 2D scene, for a camera and everything around what it shows.

use std::f32::consts::TAU;
use std::ops::Range;
use std::sync::Arc;

use super::{RING, RING_GAP};
use crate::flat::{Figure, Object2, Picture, corners};
use crate::solid::next_revision;

/// A corner of a triangle.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct Vertex2 {
    /// In points of the view for which its sheet was made.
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
    /// 255 for a disc in its square, whose edge the painter finds itself, else 0.
    pub(crate) disc: u8,
}

/// Triangles that share a picture or have none.
#[derive(Clone, Debug)]
pub(crate) struct Batch {
    pub(crate) picture: Option<Arc<Picture>>,
    pub(crate) corners: Range<u32>,
}

/// A box that holds nothing.
const EMPTY: [f32; 4] = [
    f32::INFINITY,
    f32::INFINITY,
    f32::NEG_INFINITY,
    f32::NEG_INFINITY,
];

/// Whether two boxes of left, top, right and bottom touch.
pub(super) fn meets(a: [f32; 4], b: [f32; 4]) -> bool {
    a[0] <= b[2] && a[1] <= b[3] && b[0] <= a[2] && b[1] <= a[3]
}

/// Whether the first box holds the second one.
fn holds(a: [f32; 4], b: [f32; 4]) -> bool {
    a[0] <= b[0] && a[1] <= b[1] && a[2] >= b[2] && a[3] >= b[3]
}

/// Triangles that stay as they are until an object in them changes, or the camera goes too far.
#[derive(Clone, Debug)]
pub(crate) struct Sheet {
    /// Unique, so that the GPU knows what it has.
    pub(crate) number: u64,
    pub(crate) vertices: Vec<Vertex2>,
    pub(crate) corners: Vec<u32>,
    pub(crate) batches: Vec<Batch>,
    /// Where the corners of each object begin, and where the last one ends.
    pub(super) starts: Vec<u32>,
    /// The box around all triangles.
    pub(super) hull: [f32; 4],
    /// The part of the view for which it was made, in points: left, top, right and bottom.
    pub(super) room: [f32; 4],
    /// Whether nothing was left out because it lies outside of this part.
    pub(super) whole: bool,
    /// The look of the corners that come next.
    pub(super) look: Look,
}

impl Sheet {
    pub(super) fn new(room: [f32; 4]) -> Sheet {
        Sheet {
            number: 0,
            vertices: Vec::new(),
            corners: Vec::new(),
            batches: Vec::new(),
            starts: Vec::new(),
            hull: EMPTY,
            room,
            whole: true,
            look: Look::default(),
        }
    }

    /// Ends the changes.
    pub(super) fn done(mut self) -> Sheet {
        self.number = next_revision();
        let grow = |b: [f32; 4], v: &Vertex2| {
            let [x, y] = v.at;
            [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)]
        };
        self.hull = self.vertices.iter().fold(EMPTY, grow);
        self
    }

    /// Whether it has all that this part of the view shows.
    pub(super) fn shows(&self, seen: [f32; 4]) -> bool {
        self.whole || holds(self.room, seen)
    }

    /// The number of corners so far.
    pub(super) fn end(&self) -> u32 {
        self.corners.len() as u32
    }

    /// Whether something at a place may show. What does not is left out.
    pub(super) fn reaches(&mut self, [x, y]: [f32; 2], far: f32) -> bool {
        let shows = meets(self.room, [x - far, y - far, x + far, y + far]);
        self.whole &= shows;
        shows
    }

    /// The batches of a part of the corners, each with what of it lies within.
    pub(super) fn parts(
        &self,
        part: Range<u32>,
    ) -> impl Iterator<Item = (Option<&Arc<Picture>>, Range<u32>)> {
        let first = self
            .batches
            .partition_point(|b| b.corners.end <= part.start);
        let batches = self.batches.iter().skip(first);
        batches
            .take_while(move |b| b.corners.start < part.end)
            .map(move |b| {
                let (from, to) = (b.corners.start.max(part.start), b.corners.end.min(part.end));
                (b.picture.as_ref(), from..to)
            })
    }

    /// An object as it is in the scene, with a line around it if it has a color for that.
    pub(super) fn object(
        &mut self,
        object: &Object2,
        place: Place,
        color: [u8; 4],
        ring: Option<[u8; 4]>,
    ) {
        if let Some(ring) = ring {
            self.look.own = 255;
            self.ring(object, place, ring);
        }
        self.look.own = if object.glows { 255 } else { 0 };
        self.figure(object, place, color);
        self.look = Look::default();
    }

    /// A disc as a square that is a little larger. The painter rounds it, so that it takes four
    /// vertices at each size.
    fn disc(&mut self, place: Place, radius: f32, color: [u8; 4]) {
        let radius = radius * place.zoom;
        let far = radius + 1.0;
        let uv = far / radius.max(1.0e-6);
        let [x, y] = place.middle;
        let around = corners([x - far, y - far, x + far, y + far]);
        let [a, b, c, d] = around;
        let [ua, ub, uc, ud] = corners([-uv, -uv, uv, uv]);
        self.look.disc = 255;
        self.quad(None, [(a, ua), (b, ub), (c, uc), (d, ud)], color);
        self.look.disc = 0;
    }

    fn vertex(&mut self, at: [f32; 2], color: [u8; 4]) -> u32 {
        self.vertex_at(at, [0.0; 2], color)
    }

    pub(super) fn vertex_at(&mut self, at: [f32; 2], uv: [f32; 2], color: [u8; 4]) -> u32 {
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
    pub(super) fn quad(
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
    pub(super) fn fan(&mut self, outline: &[[f32; 2]], color: [u8; 4]) {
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
    pub(super) fn line(&mut self, points: &[[f32; 2]], closed: bool, width: f32, color: [u8; 4]) {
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

    pub(super) fn figure(&mut self, object: &Object2, place: Place, color: [u8; 4]) {
        match &object.figure {
            Figure::Circle { radius } => self.disc(place, *radius, color),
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
    pub(super) fn ring(&mut self, object: &Object2, place: Place, color: [u8; 4]) {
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

/// Where an object is in the view.
#[derive(Clone, Copy)]
pub(super) struct Place {
    pub(super) middle: [f32; 2],
    /// Sine and cosine of the turn.
    pub(super) turn: (f32, f32),
    pub(super) zoom: f32,
}

impl Place {
    pub(super) fn at(self, [x, y]: [f32; 2]) -> [f32; 2] {
        let (sin, cos) = self.turn;
        [
            self.middle[0] + (x * cos - y * sin) * self.zoom,
            self.middle[1] + (x * sin + y * cos) * self.zoom,
        ]
    }

    /// The place of the object that is here in the view.
    pub(super) fn back(self, [x, y]: [f32; 2]) -> [f32; 2] {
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

    pub(super) fn circle(self, radius: f32) -> Vec<[f32; 2]> {
        let parts = self.parts(radius);
        (0..parts)
            .map(|part| {
                let (sin, cos) = (TAU * part as f32 / parts as f32).sin_cos();
                self.at([cos * radius, sin * radius])
            })
            .collect()
    }

    /// The outline of a rectangle with round corners.
    pub(super) fn rounded(self, [width, height]: [f32; 2], corner: f32) -> Vec<[f32; 2]> {
        let corner = corner.clamp(0.0, width.min(height) / 2.0);
        let (x, y) = (width / 2.0 - corner, height / 2.0 - corner);
        let steps = if corner * self.zoom < 0.5 {
            0
        } else {
            self.parts(corner).div_ceil(4)
        };
        // One quarter of the round is turned three times.
        let way = |step: u32| {
            let (sin, cos) = (TAU / 4.0 * step as f32 / steps.max(1) as f32).sin_cos();
            [cos * corner, sin * corner]
        };
        let count = steps as usize + 1;
        let mut outline = Vec::with_capacity(4 * count);
        outline.extend((0..=steps).map(way));
        for _ in 1..4 {
            let before = outline.len() - count;
            outline.extend_from_within(before..);
            for at in outline.iter_mut().skip(before + count) {
                *at = [-at[1], at[0]];
            }
        }
        let middles = [[x, y], [-x, y], [-x, -y], [x, -y]];
        for (part, [x, y]) in outline.chunks_mut(count).zip(middles) {
            for at in part {
                *at = self.at([x + at[0], y + at[1]]);
            }
        }
        outline
    }
}
