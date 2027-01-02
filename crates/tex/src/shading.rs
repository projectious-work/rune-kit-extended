//! Areas whose colour changes from place to place.

use crate::canvas::{Objects, matrix};
use crate::drawing::{Path, Point, Segment, Shading, Transform};
use crate::filter::whole;
use crate::function::{BitReader, Function};
use crate::pdf_file::{Dict, Value};
use crate::space::{Color, Space};
use std::sync::Arc;

/// The most small areas of one colour that stand for a shading.
const MOST_CELLS: usize = 40_000;
/// How far a small area reaches over its neighbours, in points, so that no gap shows.
const OVER: f64 = 0.3;
/// Into how many steps each side of a surface with four curves is divided.
const PATCH_STEPS: usize = 10;

/// A small area on the page with its colour.
pub(crate) type Cell = (Path, Color);

#[derive(Clone, Debug)]
pub(crate) enum Blend {
    /// Along a line or between two circles.
    Smooth(Arc<Shading>),
    Cells(Arc<Vec<Cell>>),
}

/// How numbers become a colour: by a function or directly.
struct Colors {
    functions: Vec<Function>,
    space: Space,
}

impl Colors {
    fn read(dict: &Dict, resources: &Dict, objects: &dyn Objects) -> Option<Colors> {
        let functions = match dict.get("Function") {
            None => Vec::new(),
            Some(f) => match objects.followed(f)? {
                Value::Array(list) => list
                    .iter()
                    .take(32)
                    .map(|f| Function::read(f, objects))
                    .collect::<Option<Vec<_>>>()?,
                _ => vec![Function::read(f, objects)?],
            },
        };
        let space = dict
            .get("ColorSpace")
            .and_then(|s| Space::read(s, resources, objects));
        Some(Colors {
            functions,
            space: space.unwrap_or(Space::Plain(0)),
        })
    }

    fn at(&self, parts: &[f64]) -> Option<Color> {
        let own: Vec<f64>;
        let parts = if self.functions.is_empty() {
            parts
        } else {
            own = self.functions.iter().flat_map(|f| f.at(parts)).collect();
            &own
        };
        // Without a system of its own the count of the numbers decides.
        let color = self.space.color(parts);
        color.or_else(|| crate::space::rgb(parts))
    }

    /// How many numbers each corner of a surface has.
    fn parts(&self) -> usize {
        if self.functions.is_empty() {
            self.space.parts()
        } else {
            1
        }
    }
}

/// Reads a shading whose places `at` puts on the page.
pub(crate) fn shading(
    value: &Value,
    at: Transform,
    resources: &Dict,
    objects: &dyn Objects,
) -> Option<Blend> {
    let number = if let Value::Ref(n) = value { *n } else { 0 };
    let value = objects.followed(value)?;
    let dict = value.dict()?;
    let colors = Colors::read(dict, resources, objects)?;
    let kind = objects.entry(dict, "ShadingType")?.number()?;
    if kind == 2.0 || kind == 3.0 {
        let smooth = smooth(dict, kind == 3.0, at, &colors, objects)?;
        return Some(Blend::Smooth(Arc::new(smooth)));
    }
    let mut cells = Vec::new();
    if kind == 1.0 {
        by_place(dict, at, &colors, objects, &mut cells)?;
    } else {
        let mut mesh = Mesh {
            at,
            colors: &colors,
            cells: &mut cells,
        };
        let data = objects.data(number)?;
        let mut corners = Corners::read(dict, &data, colors.parts(), objects)?;
        if kind == 4.0 {
            mesh.free(&mut corners);
        } else if kind == 5.0 {
            mesh.rows(&mut corners, whole(dict, "VerticesPerRow")?);
        } else if kind == 6.0 || kind == 7.0 {
            mesh.patches(&mut corners, kind == 7.0);
        } else {
            return None;
        }
    }
    (!cells.is_empty()).then(|| Blend::Cells(Arc::new(cells)))
}

fn smooth(
    dict: &Dict,
    round: bool,
    at: Transform,
    colors: &Colors,
    objects: &dyn Objects,
) -> Option<Shading> {
    let coords = objects.entry(dict, "Coords")?.numbers()?;
    let (from, to, circles) = match (&coords[..], round) {
        ([a, b, c, d], false) => ([*a, *b], [*c, *d], None),
        ([a, b, r, c, d, s], true) => ([*a, *b], [*c, *d], Some([*r, *s])),
        _ => return None,
    };
    let domain = objects.entry(dict, "Domain").and_then(|v| v.numbers());
    let domain = match domain.as_deref() {
        Some([a, b]) if b > a => [*a, *b],
        _ => [0.0, 1.0],
    };
    let extend = match objects.entry(dict, "Extend") {
        Some(Value::Array(list)) => {
            let is_true = |i: usize| list.get(i) == Some(&Value::Word("true".to_string()));
            [is_true(0), is_true(1)]
        }
        _ => [false; 2],
    };
    if colors.functions.is_empty() {
        return None;
    }
    let mut places = vec![domain[0], domain[1]];
    for f in &colors.functions {
        f.stops(domain, &mut places);
    }
    places.retain(|p| (domain[0]..=domain[1]).contains(p));
    places.sort_by(f64::total_cmp);
    places.dedup();
    let mut stops = Vec::new();
    for x in places {
        // Just before and at the place, for colours that change at once.
        let t = (x - domain[0]) / (domain[1] - domain[0]);
        for x in [x - 1e-7, x] {
            if let Some(color) = colors.at(&[x.max(domain[0])])
                && stops.last() != Some(&(t, color))
            {
                stops.push((t, color));
            }
        }
    }
    (!stops.is_empty()).then_some(Shading {
        from,
        to,
        circles,
        stops,
        extend,
        at,
    })
}

/// Colours by a function of both directions.
fn by_place(
    dict: &Dict,
    at: Transform,
    colors: &Colors,
    objects: &dyn Objects,
    cells: &mut Vec<Cell>,
) -> Option<()> {
    let domain = objects.entry(dict, "Domain").and_then(|v| v.numbers());
    let [left, right, low, high] = domain
        .and_then(|d| <[f64; 4]>::try_from(d).ok())
        .unwrap_or([0.0, 1.0, 0.0, 1.0]);
    let at = matrix(objects.entry(dict, "Matrix")).then(&at);
    let long = |a: Point, b: Point| {
        let (a, b) = (at.apply(a), at.apply(b));
        (b[0] - a[0]).hypot(b[1] - a[1])
    };
    let steps = |length: f64| {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "it is cut first"
        )]
        let n = (length / 1.5).clamp(1.0, 128.0) as usize;
        n
    };
    let columns = steps(long([left, low], [right, low]));
    let rows = steps(long([left, low], [left, high]));
    for j in 0..rows {
        for i in 0..columns {
            let x = |i: f64| left + i / columns as f64 * (right - left);
            let y = |j: f64| low + j / rows as f64 * (high - low);
            let (a, b) = (i as f64, j as f64);
            if let Some(color) = colors.at(&[x(a + 0.5), y(b + 0.5)]) {
                let corners = [
                    [x(a), y(b)],
                    [x(a + 1.0), y(b)],
                    [x(a + 1.0), y(b + 1.0)],
                    [x(a), y(b + 1.0)],
                ];
                cells.push((polygon(&corners.map(|p| at.apply(p))), color));
            }
        }
    }
    Some(())
}

/// How far two colours are from each other.
fn apart(a: &Color, b: &Color) -> f32 {
    (0..3).map(|i| (a[i] - b[i]).abs()).fold(0.0, f32::max)
}

/// An area with straight edges that reaches a little over them.
fn polygon(corners: &[Point]) -> Path {
    let count = corners.len() as f64;
    let middle = [0, 1].map(|i| corners.iter().map(|p| p[i]).sum::<f64>() / count);
    let (mut size, mut around) = (0.0, 0.0);
    for (i, p) in corners.iter().enumerate() {
        let q = corners[(i + 1) % corners.len()];
        size += p[0] * q[1] - q[0] * p[1];
        around += (q[0] - p[0]).hypot(q[1] - p[1]);
    }
    // All edges move outwards alike if the area grows from the middle of a circle within it.
    let inner = size.abs() / around.max(1e-9);
    let grow = (1.0 + OVER / inner.max(1e-9)).min(3.0);
    let mut path = Path::with_capacity(corners.len() + 1);
    for p in corners {
        let p = [0, 1].map(|i| middle[i] + grow * (p[i] - middle[i]));
        path.push(if path.is_empty() {
            Segment::Move(p)
        } else {
            Segment::Line(p)
        });
    }
    path.push(Segment::Close);
    path
}

#[derive(Clone)]
struct Corner {
    at: Point,
    parts: Vec<f64>,
}

/// The packed corners of a surface.
struct Corners<'a> {
    bits: BitReader<'a>,
    place_bits: usize,
    part_bits: usize,
    flag_bits: usize,
    decode: Vec<f64>,
    parts: usize,
}

impl<'a> Corners<'a> {
    fn read(
        dict: &Dict,
        data: &'a [u8],
        parts: usize,
        objects: &dyn Objects,
    ) -> Option<Corners<'a>> {
        let decode = objects.entry(dict, "Decode")?.numbers()?;
        let given = (decode.len() / 2).checked_sub(2)?;
        let parts = if parts == 0 { given } else { parts };
        if parts == 0 || given < parts {
            return None;
        }
        Some(Corners {
            bits: BitReader::new(data),
            place_bits: whole(dict, "BitsPerCoordinate")?.clamp(1, 32),
            part_bits: whole(dict, "BitsPerComponent")?.clamp(1, 16),
            flag_bits: whole(dict, "BitsPerFlag").unwrap_or(8).clamp(1, 8),
            decode,
            parts,
        })
    }

    fn flag(&mut self) -> Option<u32> {
        Some(self.bits.take(self.flag_bits)? & 3)
    }

    fn number(&mut self, bits: usize, which: usize) -> Option<f64> {
        let (low, high) = (self.decode[2 * which], self.decode[2 * which + 1]);
        let n = f64::from(self.bits.take(bits)?) / ((1_u64 << bits) as f64 - 1.0);
        Some(low + n * (high - low))
    }

    fn place(&mut self) -> Option<Point> {
        let bits = self.place_bits;
        Some([self.number(bits, 0)?, self.number(bits, 1)?])
    }

    fn color(&mut self) -> Option<Vec<f64>> {
        let bits = self.part_bits;
        (0..self.parts).map(|i| self.number(bits, i + 2)).collect()
    }

    fn corner(&mut self) -> Option<Corner> {
        let corner = Corner {
            at: self.place()?,
            parts: self.color()?,
        };
        self.bits.align();
        Some(corner)
    }
}

/// Divides surfaces into small areas of one colour.
struct Mesh<'a> {
    at: Transform,
    colors: &'a Colors,
    cells: &'a mut Vec<Cell>,
}

impl Mesh<'_> {
    fn is_full(&self) -> bool {
        self.cells.len() >= MOST_CELLS
    }

    fn free(&mut self, corners: &mut Corners) {
        let mut now: Vec<Corner> = Vec::new();
        while !self.is_full()
            && let (Some(flag), Some(corner)) = (corners.flag(), corners.corner())
        {
            if now.len() == 3 {
                match flag {
                    0 => now.clear(),
                    1 => {
                        now.remove(0);
                    }
                    _ => {
                        now.remove(1);
                    }
                }
            }
            now.push(corner);
            if now.len() == 3 {
                self.triangle(&now[0], &now[1], &now[2]);
            }
        }
    }

    fn rows(&mut self, corners: &mut Corners, count: usize) {
        if !(2..=65_536).contains(&count) {
            return;
        }
        let mut above: Vec<Corner> = Vec::new();
        while !self.is_full() {
            let row: Vec<Corner> = (0..count).map_while(|_| corners.corner()).collect();
            if row.len() < count {
                return;
            }
            for (a, b) in above.windows(2).zip(row.windows(2)) {
                self.triangle(&a[0], &a[1], &b[0]);
                self.triangle(&a[1], &b[1], &b[0]);
            }
            above = row;
        }
    }

    fn triangle(&mut self, a: &Corner, b: &Corner, c: &Corner) {
        let [pa, pb, pc] = [a, b, c].map(|p| self.at.apply(p.at));
        let long = |p: Point, q: Point| (p[0] - q[0]).hypot(p[1] - q[1]);
        let size = long(pa, pb).max(long(pb, pc)).max(long(pc, pa));
        // As many steps as the eye can tell apart on the way along the edges, where a function may
        // pass through other colours.
        let parts: u8 = if self.colors.functions.is_empty() {
            1
        } else {
            8
        };
        let way = |p: &Corner, q: &Corner| {
            let color = |i: usize| {
                let t = i as f64 / f64::from(parts);
                let mixed = p.parts.iter().zip(&q.parts).map(|(p, q)| p + t * (q - p));
                let mixed: Vec<f64> = mixed.collect();
                self.colors.at(&mixed).unwrap_or_default()
            };
            let list: Vec<Color> = (0..=usize::from(parts)).map(color).collect();
            let steps = list.windows(2).map(|w| apart(&w[0], &w[1]));
            steps.sum::<f32>()
        };
        let wanted = f64::from(way(a, b).max(way(b, c)).max(way(c, a))) * 24.0;
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "it is cut first"
        )]
        let steps = wanted.min(size / 1.5).clamp(1.0, 32.0).ceil() as usize;
        let mix = |i: usize, j: usize| {
            let (u, v) = (i as f64 / steps as f64, j as f64 / steps as f64);
            [0, 1].map(|k| pa[k] + u * (pb[k] - pa[k]) + v * (pc[k] - pa[k]))
        };
        let mut put = |corners: [Point; 3], u: f64, v: f64| {
            let (u, v) = (u / steps as f64, v / steps as f64);
            let parts = a.parts.iter().zip(&b.parts).zip(&c.parts);
            let parts: Vec<f64> = parts
                .map(|((a, b), c)| a + u * (b - a) + v * (c - a))
                .collect();
            if let Some(color) = self.colors.at(&parts) {
                self.cells.push((polygon(&corners), color));
            }
        };
        let third = 1.0 / 3.0;
        for i in 0..steps {
            for j in 0..steps - i {
                let (u, v) = (i as f64, j as f64);
                put(
                    [mix(i, j), mix(i + 1, j), mix(i, j + 1)],
                    u + third,
                    v + third,
                );
                if i + j + 1 < steps {
                    let corners = [mix(i + 1, j), mix(i + 1, j + 1), mix(i, j + 1)];
                    put(corners, u + 2.0 * third, v + 2.0 * third);
                }
            }
        }
    }

    /// Surfaces between four curves, each joined to the one before or alone.
    fn patches(&mut self, corners: &mut Corners, full: bool) {
        // The twelve points around and the four colours at the corners.
        let mut before: Option<(Vec<Point>, Vec<Vec<f64>>)> = None;
        while !self.is_full()
            && let Some(flag) = corners.flag()
        {
            let (mut points, mut colors) = (Vec::new(), Vec::new());
            if flag > 0 {
                let Some((p, c)) = &before else { return };
                let first = 3 * flag as usize;
                points.extend((0..4).map(|i| p[(first + i) % 12]));
                colors.push(c[flag as usize].clone());
                colors.push(c[(flag as usize + 1) % 4].clone());
            }
            let count = if full { 16 } else { 12 };
            while points.len() < count {
                let Some(p) = corners.place() else { return };
                points.push(p);
            }
            while colors.len() < 4 {
                let Some(c) = corners.color() else { return };
                colors.push(c);
            }
            corners.bits.align();
            self.patch(&points, &colors);
            points.truncate(12);
            before = Some((points, colors));
        }
    }

    fn patch(&mut self, p: &[Point], colors: &[Vec<f64>]) {
        let net = net(p);
        let weights = |t: f64| {
            let s = 1.0 - t;
            [s * s * s, 3.0 * s * s * t, 3.0 * s * t * t, t * t * t]
        };
        let place = |u: f64, v: f64| {
            let (a, b) = (weights(u), weights(v));
            let sum = |k: usize| {
                let one = |i: usize, j: usize| a[i] * b[j] * net[i][j][k];
                (0..4).map(|i| (0..4).map(|j| one(i, j)).sum::<f64>()).sum()
            };
            self.at.apply([sum(0), sum(1)])
        };
        let n = PATCH_STEPS;
        let grid: Vec<Point> = (0..(n + 1) * (n + 1))
            .map(|k| {
                place(
                    (k / (n + 1)) as f64 / n as f64,
                    (k % (n + 1)) as f64 / n as f64,
                )
            })
            .collect();
        for i in 0..n {
            for j in 0..n {
                let (u, v) = ((i as f64 + 0.5) / n as f64, (j as f64 + 0.5) / n as f64);
                // The colours go round: at (0, 0), (0, 1), (1, 1) and (1, 0).
                let parts: Vec<f64> = (0..colors[0].len())
                    .map(|k| {
                        let c = |i: usize| colors[i].get(k).copied().unwrap_or(0.0);
                        let (left, right) = (c(0) + v * (c(1) - c(0)), c(3) + v * (c(2) - c(3)));
                        left + u * (right - left)
                    })
                    .collect();
                let at = |i: usize, j: usize| grid[i * (n + 1) + j];
                let corners = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
                if let Some(color) = self.colors.at(&parts) {
                    self.cells.push((polygon(&corners), color));
                }
            }
        }
    }
}

/// The sixteen points that pull a surface: the twelve around it in the order of PDF, and the four
/// inner ones as given or so that the surface follows its edges.
fn net(p: &[Point]) -> [[Point; 4]; 4] {
    const ROUND: [(usize, usize); 16] = [
        (0, 0),
        (0, 1),
        (0, 2),
        (0, 3),
        (1, 3),
        (2, 3),
        (3, 3),
        (3, 2),
        (3, 1),
        (3, 0),
        (2, 0),
        (1, 0),
        (1, 1),
        (1, 2),
        (2, 2),
        (2, 1),
    ];
    let mut net = [[[0.0; 2]; 4]; 4];
    for ((i, j), p) in ROUND.iter().zip(p) {
        net[*i][*j] = *p;
    }
    if p.len() < 16 {
        for (i, j) in [(1, 1), (1, 2), (2, 2), (2, 1)] {
            // The corner next to the point, and the far one.
            let (a, b) = (if i == 1 { 0 } else { 3 }, if j == 1 { 0 } else { 3 });
            let (c, d) = (3 - a, 3 - b);
            net[i][j] = [0, 1].map(|k| {
                let n = |i: usize, j: usize| net[i][j][k];
                (-4.0 * n(a, b) + 6.0 * (n(a, j) + n(i, b)) - 2.0 * (n(a, d) + n(c, b))
                    + 3.0 * (n(c, j) + n(i, d))
                    - n(c, d))
                    / 9.0
            });
        }
    }
    net
}
