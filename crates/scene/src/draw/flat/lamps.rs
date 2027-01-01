//! The places that lamps reach, as triangles.

use super::shadow::{Edge, reach};
use super::{Look2, Place, Sheet};
use crate::draw::bytes;
use crate::flat::{Camera2, Figure, Light2, Lighting, Object2, pick};

/// The most edges that stop the light of one lamp. Of more, those further away are left out.
const MAX_EDGES: usize = 4096;

impl Sheet {
    /// Adds what the lamps reach, for a camera over a view of this size.
    pub(super) fn lamps(
        &mut self,
        look: &Look2<'_>,
        view: (Camera2, [f32; 2]),
        lighting: &Lighting,
    ) {
        let (camera, size) = view;
        let casting: Vec<(&Object2, Place, f32)> = look
            .scene
            .objects()
            .iter()
            .filter(|object| object.casts)
            .map(|object| {
                let far = object.figure.reach() * camera.zoom;
                let moved = look.moved.filter(|(id, _)| **id == object.id);
                let place = camera.place(size, object, moved.map(|(_, at)| at));
                (object, place, far)
            })
            .collect();
        for lamp in &lighting.lights {
            self.lamp(view, lamp, &casting);
        }
    }

    fn lamp(
        &mut self,
        (camera, size): (Camera2, [f32; 2]),
        lamp: &Light2,
        casting: &[(&Object2, Place, f32)],
    ) {
        let [x, y] = camera.to_view(lamp.at, size);
        let far = lamp.radius * camera.zoom;
        if lamp.strength <= 0.0 || !self.reaches([x, y], far) {
            return;
        }
        let mut edges = Vec::new();
        for (object, place, reach) in casting {
            let [px, py] = [place.middle[0] - x, place.middle[1] - y];
            if px.hypot(py) <= far * std::f32::consts::SQRT_2 + reach {
                let middle = [px, py];
                blocks(object, Place { middle, ..*place }, far, &mut edges);
            }
        }
        if edges.len() > MAX_EDGES {
            let near = |edge: &Edge| {
                let [[ax, ay], [bx, by]] = *edge;
                (ax + bx).hypot(ay + by)
            };
            edges.sort_by(|a, b| near(a).total_cmp(&near(b)));
            edges.truncate(MAX_EDGES);
        }
        let [r, g, b] = lamp.color.map(|part| part * lamp.strength);
        let color = bytes([r, g, b, 1.0]);
        // They belong to no batch, because they are not painted into the picture itself.
        for triangle in reach(edges.into_iter(), far, lamp.cone) {
            let corners = triangle
                .map(|[dx, dy]| self.vertex_at([x + dx, y + dy], [dx / far, dy / far], color));
            self.corners.extend(corners);
        }
    }
}

/// The edges of an object that stop a lamp at the origin. Those that face the lamp do not count, so
/// that the object itself is lit.
fn blocks(object: &Object2, place: Place, far: f32, edges: &mut Vec<Edge>) {
    let outline = match &object.figure {
        Figure::Circle { radius } => place.circle(*radius),
        Figure::Box {
            width,
            height,
            corner,
        } => place.rounded([*width, *height], *corner),
        Figure::Sprite { width, height, .. } => place.rounded([*width, *height], 0.0),
        Figure::Polygon(polygon) => polygon.corners().iter().map(|p| place.at(*p)).collect(),
        Figure::Line { points, .. } => {
            let points: Vec<_> = points.iter().map(|p| place.at(*p)).collect();
            let pairs = points.iter().zip(points.iter().skip(1));
            edges.extend(pairs.map(|(a, b)| [*a, *b]));
            return;
        }
        Figure::Tiles(tiles) => {
            // The square around the light may be turned within the map.
            let far = far * std::f32::consts::SQRT_2 / place.zoom;
            let found = tiles.blocks(place.back([0.0; 2]), far);
            edges.extend(found.map(|edge| edge.map(|p| place.at(p))));
            return;
        }
        Figure::Sparks(_) => return,
    };
    if pick::contains(&outline, [0.0; 2]) {
        return;
    }
    let next = outline.iter().cycle().skip(1);
    let pairs = outline.iter().zip(next);
    let turn: f32 = pairs.clone().map(|(a, b)| a[0] * b[1] - b[0] * a[1]).sum();
    let behind = |(a, b): &(&[f32; 2], &[f32; 2])| (a[0] * b[1] - b[0] * a[1]) * turn > 0.0;
    edges.extend(pairs.filter(behind).map(|(a, b)| [*a, *b]));
}
