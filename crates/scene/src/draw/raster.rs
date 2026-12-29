//! Triangles on the CPU, for a 2D scene without a GPU.

use super::flat::Drawing2;
use crate::flat::Picture;

/// Samples along each side of a pixel.
const FINE: usize = 2;
/// The most pixels of a picture that is painted here.
const MAX_PIXELS: usize = 16 << 20;

/// A picture in sRGB, multiplied by its opacity.
#[derive(Default)]
pub(super) struct Pixels {
    pub(super) width: usize,
    pub(super) height: usize,
    data: Vec<[f32; 4]>,
}

impl Pixels {
    pub(super) fn at(&self, x: usize, y: usize) -> [f32; 4] {
        if x >= self.width {
            return [0.0; 4];
        }
        let at = y * self.width + x;
        self.data.get(at).copied().unwrap_or_default()
    }
}

/// Paints `drawing` on `width` x `height` pixels, `scale` for each point.
pub(super) fn paint(drawing: &Drawing2, width: usize, height: usize, scale: f32) -> Pixels {
    if width.saturating_mul(height) > MAX_PIXELS || width == 0 || height == 0 {
        return Pixels::default();
    }
    let (wide, high) = (width * FINE, height * FINE);
    let [r, g, b, a] = drawing.background;
    let mut fine = vec![[r * a, g * a, b * a, a]; wide * high];
    let grow = scale * FINE as f32;
    for batch in &drawing.batches {
        let range = batch.corners.start as usize..batch.corners.end as usize;
        let corners = drawing.corners.get(range).unwrap_or_default();
        let (triangles, _) = corners.as_chunks::<3>();
        for triangle in triangles {
            let mut own = Vec::with_capacity(3);
            own.extend(triangle.iter().filter_map(|i| {
                let v = drawing.vertices.get(*i as usize)?;
                let color = v.color.map(|part| f32::from(part) / 255.0);
                Some((v.at.map(|n| n * grow), v.uv, color))
            }));
            if let [a, b, c] = own[..] {
                fill(&mut fine, [wide, high], [a, b, c], batch.picture.as_deref());
            }
        }
    }
    let data = (0..width * height).map(|at| {
        let (x, y) = (at % width * FINE, at / width * FINE);
        let mut sum = [0.0; 4];
        for sample in 0..FINE * FINE {
            let from = (y + sample / FINE) * wide + x + sample % FINE;
            let color = fine.get(from).copied().unwrap_or_default();
            sum = std::array::from_fn(|i| part(sum, i) + part(color, i));
        }
        sum.map(|n: f32| n / (FINE * FINE) as f32)
    });
    Pixels {
        width,
        height,
        data: data.collect(),
    }
}

fn part(color: [f32; 4], at: usize) -> f32 {
    color.get(at).copied().unwrap_or(0.0)
}

type Corner = ([f32; 2], [f32; 2], [f32; 4]);

/// Fills one triangle whose middle samples lie within it.
fn fill(
    fine: &mut [[f32; 4]],
    [wide, high]: [usize; 2],
    [a, b, c]: [Corner; 3],
    picture: Option<&Picture>,
) {
    let side = |p: [f32; 2], q: [f32; 2], x: f32, y: f32| {
        (q[0] - p[0]) * (y - p[1]) - (q[1] - p[1]) * (x - p[0])
    };
    let area = side(a.0, b.0, c.0[0], c.0[1]);
    if area == 0.0 || !area.is_finite() {
        return;
    }
    let range = |axis: usize, end: usize| {
        let of = |corner: Corner| corner.0.get(axis).copied().unwrap_or(0.0);
        let low = of(a).min(of(b)).min(of(c)).floor().max(0.0) as usize;
        let high = of(a).max(of(b)).max(of(c)).ceil().max(0.0) as usize;
        low..high.min(end)
    };
    // A sample on an edge between two triangles belongs to one of them.
    let owns = |p: [f32; 2], q: [f32; 2]| {
        let (dx, dy) = ((q[0] - p[0]) * area.signum(), (q[1] - p[1]) * area.signum());
        dy < 0.0 || (dy == 0.0 && dx > 0.0)
    };
    let edges = [(b.0, c.0), (c.0, a.0), (a.0, b.0)].map(|(p, q)| (p, q, owns(p, q)));
    for y in range(1, high) {
        for x in range(0, wide) {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let weights = edges.map(|(p, q, own)| (side(p, q, px, py) / area, own));
            if !weights
                .iter()
                .all(|(w, own)| *w > 0.0 || (*w == 0.0 && *own))
            {
                continue;
            }
            let [(wa, _), (wb, _), (wc, _)] = weights;
            let mut color = a.2;
            if let Some(picture) = picture {
                let uv = |i: usize| {
                    let of = |corner: Corner| corner.1.get(i).copied().unwrap_or(0.0);
                    (of(a) * wa + of(b) * wb + of(c) * wc).max(0.0) as u32
                };
                let own = picture.at(uv(0), uv(1));
                color = std::array::from_fn(|i| part(color, i) * part(own, i));
            }
            let Some(below) = fine.get_mut(y * wide + x) else {
                continue;
            };
            let [r, g, b, a] = color;
            let above = [r * a, g * a, b * a, a];
            *below = std::array::from_fn(|i| part(above, i) + part(*below, i) * (1.0 - a));
        }
    }
}
