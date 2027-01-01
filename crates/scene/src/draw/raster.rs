//! Triangles on the CPU, for a 2D scene without a GPU.

use super::flat::{Drawing2, Lit, Look, Sheet, Shift, Vertex2};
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
    let light = drawing
        .lit
        .as_ref()
        .map(|lit| light(drawing, lit, [width, height], scale));
    let [r, g, b, a] = drawing.background;
    let mut fine = vec![[r * a, g * a, b * a, a]; wide * high];
    let grow = scale * FINE as f32;
    for step in &drawing.steps {
        let picture = step.picture.as_deref();
        let sheet = match step.sheet {
            Some(number) => drawing.sheets.get(number as usize),
            None => drawing.fresh.as_ref(),
        };
        let Some(sheet) = sheet else {
            continue;
        };
        for (corners, color, look) in triangles(sheet, step.corners.clone(), drawing.shift, grow) {
            fill([wide, high], corners, |[x, y], uv| {
                let light = light.as_ref().filter(|_| look.own == 0);
                let light = light.and_then(|l| l.get(y / FINE * width + x / FINE));
                let above = shade(color, look, uv, picture, light);
                if let Some(below) = fine.get_mut(y * wide + x) {
                    let covers = 1.0 - above.1;
                    *below = std::array::from_fn(|i| part(above.0, i) + part(*below, i) * covers);
                }
            });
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

/// A place in samples and one in the picture.
type Corner = ([f32; 2], [f32; 2]);

/// The triangles of these corners, each with its color and look, which its corners share.
fn triangles(
    sheet: &Sheet,
    corners: std::ops::Range<u32>,
    shift: Shift,
    grow: f32,
) -> impl Iterator<Item = ([Corner; 3], [f32; 4], Look)> {
    let corners = sheet
        .corners
        .get(corners.start as usize..corners.end as usize);
    let (triangles, _) = corners.unwrap_or_default().as_chunks::<3>();
    triangles.iter().filter_map(move |[a, b, c]| {
        let vertex = |i: &u32| sheet.vertices.get(*i as usize);
        let corner = |v: &Vertex2| (shift.to_view(v.at).map(|n| n * grow), v.uv);
        let first = vertex(a)?;
        let corners = [corner(first), corner(vertex(b)?), corner(vertex(c)?)];
        let color = first.color.map(|part| f32::from(part) / 255.0);
        Some((corners, color, first.look))
    })
}

fn all_of(sheet: &Sheet) -> u32 {
    sheet.corners.len() as u32
}

/// The light at each pixel.
fn light(drawing: &Drawing2, lit: &Lit, size: [usize; 2], scale: f32) -> Vec<[f32; 3]> {
    let mut all = vec![lit.everywhere; size[0] * size[1]];
    for (corners, [r, g, b, _], _) in
        triangles(&lit.lamps, 0..all_of(&lit.lamps), drawing.shift, scale)
    {
        fill(size, corners, |[x, y], [u, v]| {
            let near = (1.0 - u * u - v * v).max(0.0);
            let strong = near * near;
            if let Some([red, green, blue]) = all.get_mut(y * size[0] + x) {
                *red += r * strong;
                *green += g * strong;
                *blue += b * strong;
            }
        });
    }
    // Lamps that add up to more than white keep their color.
    for own in &mut all {
        let most = own.iter().copied().fold(1.0, f32::max);
        *own = own.map(|part| part / most);
    }
    all
}

/// The color of a sample, multiplied by its opacity, and how much it covers.
fn shade(
    color: [f32; 4],
    look: Look,
    [u, v]: [f32; 2],
    picture: Option<&Picture>,
    light: Option<&[f32; 3]>,
) -> ([f32; 4], f32) {
    let mut color = color;
    if let Some(picture) = picture {
        let own = picture.at(u.max(0.0) as u32, v.max(0.0) as u32);
        color = std::array::from_fn(|i| part(color, i) * part(own, i));
    }
    let [r, g, b, mut a] = color;
    if look.round > 0 {
        let soft = (f32::from(look.round - 1) / 254.0).max(1.0e-3);
        let near = ((1.0 - u.hypot(v)) / soft).clamp(0.0, 1.0);
        a *= near * near * (3.0 - 2.0 * near);
    }
    if look.disc > 0 && u.hypot(v) > 1.0 {
        a = 0.0;
    }
    let [lr, lg, lb] = light.copied().unwrap_or([1.0; 3]);
    let covers = if look.adds > 0 { 0.0 } else { a };
    ([r * lr * a, g * lg * a, b * lb * a, covers], covers)
}

/// Visits the samples whose middle lies within a triangle, each with its place in the picture.
fn fill(
    [wide, high]: [usize; 2],
    [a, b, c]: [Corner; 3],
    mut visit: impl FnMut([usize; 2], [f32; 2]),
) {
    // From the same end for both triangles that share the side, so that rounding leaves no gap.
    let side = |p: [f32; 2], q: [f32; 2], x: f32, y: f32| {
        let (from, to, sign) = if p <= q { (p, q, 1.0) } else { (q, p, -1.0) };
        sign * ((to[0] - from[0]) * (y - from[1]) - (to[1] - from[1]) * (x - from[0]))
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
            let uv = |i: usize| {
                let of = |corner: Corner| corner.1.get(i).copied().unwrap_or(0.0);
                of(a) * wa + of(b) * wb + of(c) * wc
            };
            visit([x, y], [uv(0), uv(1)]);
        }
    }
}
