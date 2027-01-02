//! A small painter for the pictures of leaves, bark and soil, which are made and not loaded.

use std::f32::consts::TAU;

use glam::{Vec2, Vec3};

use super::noise::{Chance, cells, mix, rough, smooth};
use super::scan::{Grounds, LandPart, LandScan, LandScans};
use crate::error::SceneError;

/// Pixels along each side of a picture.
pub(crate) const SIDE: usize = 512;

/// Which picture is which. Bark and stone are among the pictures of the ground, see
/// [`super::scan::LandPart`], two layers before the number here.
pub(crate) mod layer {
    pub(crate) const SPRUCE: u8 = 0;
    pub(crate) const PINE: u8 = 1;
    pub(crate) const BIRCH: u8 = 2;
    pub(crate) const BEECH: u8 = 3;
    pub(crate) const FERN: u8 = 4;
    pub(crate) const BUSH: u8 = 5;
    pub(crate) const FLOWER: u8 = 6;
    pub(crate) const HERB: u8 = 7;
    pub(crate) const SPRUCE_BARK: u8 = 8;
    pub(crate) const PINE_BARK: u8 = 9;
    pub(crate) const BIRCH_BARK: u8 = 10;
    pub(crate) const BEECH_BARK: u8 = 11;
    pub(crate) const STONE: u8 = 12;
}

/// A picture with all its smaller ones: colors with an opacity, and the surface: its direction, how
/// much light goes through it or how rough it is, and how open it is.
#[derive(Clone, Debug)]
pub(crate) struct Sheet {
    pub(crate) color: Vec<Vec<u8>>,
    pub(crate) surface: Vec<Vec<u8>>,
}

#[derive(Clone, Copy, Debug)]
struct Pixel {
    color: Vec3,
    cover: f32,
    high: f32,
    through: f32,
    open: f32,
}

/// A picture on the way. Colors are as people see them, from 0 to 1.
struct Canvas {
    side: usize,
    all: Vec<Pixel>,
}

/// The outline of a leaf: half of its width, from 0 to 1, along its length from 0 to 1.
type Outline = fn(f32) -> f32;

fn egg(t: f32) -> f32 {
    (t.powf(0.62) * (1.0 - t).powf(0.8) * 1.75).min(1.0)
}

fn needle(t: f32) -> f32 {
    (1.0 - (2.0 * t - 1.0).powi(4)).max(0.0)
}

fn toothed(t: f32) -> f32 {
    egg(t) * (0.9 + 0.1 * (1.0 - (t * 15.0).fract()))
}

fn lobe(t: f32) -> f32 {
    (1.0 - (2.0 * t - 1.0).powi(2)).max(0.0).sqrt()
}

/// One leaf.
#[derive(Clone, Copy)]
struct Leaf {
    /// Where its stem is, in parts of the picture.
    at: Vec2,
    /// To its tip, with its length.
    along: Vec2,
    /// Half of its width.
    wide: f32,
    color: Vec3,
    /// How much light goes through it.
    through: f32,
    outline: Outline,
    /// How many veins leave its middle on each side.
    veins: f32,
}

impl Canvas {
    fn new(side: usize, color: Vec3) -> Canvas {
        let pixel = Pixel {
            color,
            cover: 0.0,
            high: 0.0,
            through: 0.0,
            open: 1.0,
        };
        Canvas {
            side,
            all: vec![pixel; side * side],
        }
    }

    /// Calls `f` for each pixel within a box, in parts of the picture.
    fn each(&mut self, low: Vec2, high: Vec2, mut f: impl FnMut(Vec2, &mut Pixel)) {
        let side = self.side as f32;
        let from = (low * side).floor().max(Vec2::ZERO);
        let to = (high * side).ceil().min(Vec2::splat(side - 1.0));
        for y in from.y as usize..=to.y.max(0.0) as usize {
            for x in from.x as usize..=to.x.max(0.0) as usize {
                let at = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) / side;
                if let Some(pixel) = self.all.get_mut(y * self.side + x) {
                    f(at, pixel);
                }
            }
        }
    }

    fn leaf(&mut self, leaf: Leaf) {
        let long = leaf.along.length().max(1e-4);
        let way = leaf.along / long;
        let (tip, room) = (leaf.at + leaf.along, Vec2::splat(leaf.wide + 0.012));
        let soft = 0.9 / self.side as f32;
        self.each(
            leaf.at.min(tip) - room,
            leaf.at.max(tip) + room,
            |at, pixel| {
                let from = at - leaf.at;
                let (t, across) = (from.dot(way) / long, way.perp_dot(from));
                // The shade that it throws on what lies below it.
                if (-0.02..1.02).contains(&t) && across.abs() < leaf.wide * 1.3 + 0.006 {
                    pixel.open *= 0.93;
                }
                if !(0.0..1.0).contains(&t) {
                    return;
                }
                let wide = (leaf.outline)(t) * leaf.wide;
                let inside = ((wide - across.abs()) / soft + 0.5).clamp(0.0, 1.0);
                if inside <= 0.0 {
                    return;
                }
                let side = (across.abs() / wide.max(1e-4)).min(1.0);
                let middle = 1.0 - smooth(0.0, 0.09, side);
                let vein = if leaf.veins > 0.0 {
                    let wave = ((t - side * 0.22) * leaf.veins).fract();
                    1.0 - smooth(0.0, 0.16, (wave - 0.5).abs())
                } else {
                    0.0
                };
                let light =
                    1.0 + 0.28 * middle + 0.12 * vein - 0.16 * side * side - 0.1 * (1.0 - t);
                let color = leaf.color * light;
                pixel.color = pixel.color.lerp(color, inside);
                pixel.cover = pixel.cover.max(inside);
                pixel.high = mix(pixel.high, 1.0 - side * side * 0.7 - middle * 0.35, inside);
                pixel.through = mix(pixel.through, leaf.through * (1.0 - 0.4 * middle), inside);
                pixel.open = mix(pixel.open, 1.0 - 0.3 * (1.0 - t), inside);
            },
        );
    }

    /// A twig that gets thinner.
    fn twig(&mut self, from: Vec2, to: Vec2, wide: [f32; 2], color: Vec3) {
        let (way, soft) = (to - from, 0.9 / self.side as f32);
        let room = Vec2::splat(wide[0].max(wide[1]) + 2.0 * soft);
        self.each(from.min(to) - room, from.max(to) + room, |at, pixel| {
            let t = ((at - from).dot(way) / way.length_squared().max(1e-8)).clamp(0.0, 1.0);
            let (far, own) = ((at - from - way * t).length(), mix(wide[0], wide[1], t));
            let inside = ((own - far) / soft + 0.5).clamp(0.0, 1.0);
            let round = 1.0 - (far / own.max(1e-5)).min(1.0).powi(2);
            pixel.color = pixel.color.lerp(color * (0.6 + 0.5 * round), inside);
            pixel.cover = pixel.cover.max(inside);
            pixel.high = mix(pixel.high, round, inside);
            pixel.through = mix(pixel.through, 0.0, inside);
            pixel.open = mix(pixel.open, 0.85, inside);
        });
    }

    /// Covers everything.
    fn fill(&mut self, mut f: impl FnMut(Vec2) -> (Vec3, f32, f32)) {
        self.each(Vec2::ZERO, Vec2::ONE, |at, pixel| {
            let (color, high, rough) = f(at);
            *pixel = Pixel {
                color,
                cover: 1.0,
                high,
                through: rough,
                open: 1.0,
            };
        });
    }

    /// The colors, the surface and all smaller pictures. `steep` says how much heights count; with
    /// `heights` the opacity holds the height instead of what is covered.
    fn sheet(&self, steep: f32, heights: bool) -> Sheet {
        let side = self.side;
        let high = |x: usize, y: usize| {
            self.all
                .get(y % side * side + x % side)
                .map_or(0.0, |pixel| pixel.high * pixel.cover)
        };
        let byte = |part: f32| (part.clamp(0.0, 1.0) * 255.0).round() as u8;
        let (mut color, mut surface) = (Vec::new(), Vec::new());
        for (at, pixel) in self.all.iter().enumerate() {
            let (x, y) = (at % side, at / side);
            let right = high(x + side - 1, y) - high(x + 1, y);
            let down = high(x, y + side - 1) - high(x, y + 1);
            let way = Vec3::new(right * steep, down * steep, 1.0).normalize();
            let [r, g, b] = pixel.color.to_array().map(byte);
            let last = if heights { pixel.high } else { pixel.cover };
            color.extend([r, g, b, byte(last)]);
            let parts = [
                way.x * 0.5 + 0.5,
                way.y * 0.5 + 0.5,
                pixel.through,
                pixel.open,
            ];
            surface.extend(parts.map(byte));
        }
        let share = |all: &[u8]| {
            let solid = all.iter().skip(3).step_by(4).filter(|a| **a > 127).count();
            solid as f32 / (all.len() / 4) as f32
        };
        let wanted = (!heights).then(|| share(&color));
        let mut sheet = Sheet {
            color: smaller(color, side),
            surface: smaller(surface, side),
        };
        if let Some(wanted) = wanted.filter(|wanted| *wanted < 0.999) {
            // Smaller pictures lose thin leaves unless what is left of them counts more.
            for level in sheet.color.iter_mut().skip(1) {
                let (mut low, mut most) = (0.5_f32, 6.0_f32);
                for _ in 0..8 {
                    let by = f32::midpoint(low, most);
                    let more = level
                        .iter()
                        .skip(3)
                        .step_by(4)
                        .filter(|a| f32::from(**a) * by > 127.0)
                        .count();
                    if more as f32 / (level.len() / 4) as f32 > wanted {
                        most = by;
                    } else {
                        low = by;
                    }
                }
                for a in level.iter_mut().skip(3).step_by(4) {
                    *a = (f32::from(*a) * most).min(255.0) as u8;
                }
            }
        }
        sheet
    }
}

/// A picture and all smaller ones, each half as wide, down to one pixel.
pub(crate) fn smaller(first: Vec<u8>, mut side: usize) -> Vec<Vec<u8>> {
    let mut all = vec![first];
    while side > 1 {
        let half = side / 2;
        let mut next = Vec::with_capacity(half * half * 4);
        if let Some(last) = all.last() {
            for at in 0..half * half * 4 {
                let (x, y, part) = (at / 4 % half * 2, at / 4 / half * 2, at % 4);
                let from = |x: usize, y: usize| {
                    last.get((y * side + x) * 4 + part)
                        .copied()
                        .map_or(0, u32::from)
                };
                let sum = from(x, y) + from(x + 1, y) + from(x, y + 1) + from(x + 1, y + 1);
                next.push(((sum + 2) / 4) as u8);
            }
        }
        all.push(next);
        side = half;
    }
    all
}

fn turned(angle: f32) -> Vec2 {
    Vec2::new(angle.sin(), -angle.cos())
}

/// Needles on both sides of a twig.
fn needles(c: &mut Canvas, chance: &mut Chance, from: Vec2, to: Vec2, long: f32, dark: Vec3) {
    let way = to - from;
    let count = (way.length() / 0.0052) as usize;
    c.twig(from, to, [0.0045, 0.002], Vec3::new(0.27, 0.19, 0.11));
    for at in 0..count {
        let t = at as f32 / count as f32;
        for side in [-1.0_f32, 1.0] {
            let angle = way.x.atan2(-way.y) + side * chance.within(0.55, 1.15);
            let size = long * chance.within(0.75, 1.1) * (1.0 - 0.45 * t * t);
            let new = smooth(0.72, 1.0, t) * 0.5;
            let own = dark.lerp(Vec3::new(0.37, 0.45, 0.24), new) * chance.within(0.72, 1.25);
            c.leaf(Leaf {
                at: from + way * t,
                along: turned(angle) * size,
                wide: 0.0026,
                color: own,
                through: 0.25,
                outline: needle,
                veins: 0.0,
            });
        }
    }
}

fn spruce(chance: &mut Chance) -> Canvas {
    let dark = Vec3::new(0.165, 0.225, 0.145);
    let mut c = Canvas::new(SIDE, dark * 0.9);
    let (from, to) = (Vec2::new(0.5, 1.0), Vec2::new(0.5, 0.05));
    for at in (0..13).rev() {
        let t = at as f32 / 13.0;
        for side in [-1.0_f32, 1.0] {
            let start = from.lerp(to, t * 0.9 + 0.02 + chance.around(0.02));
            let long = (0.43 * (1.0 - t).powf(0.75) + 0.07) * chance.within(0.8, 1.08);
            let end = start + turned(side * chance.within(0.8, 1.05)) * long;
            let end = end.clamp(Vec2::splat(0.03), Vec2::splat(0.97));
            needles(&mut c, chance, start, end, 0.034, dark);
        }
    }
    needles(&mut c, chance, from, to, 0.036, dark);
    c
}

fn pine(chance: &mut Chance) -> Canvas {
    let green = Vec3::new(0.225, 0.285, 0.185);
    let mut c = Canvas::new(SIDE, green * 0.85);
    let middle = Vec2::new(0.5, 0.56);
    c.twig(
        Vec2::new(0.5, 1.0),
        middle,
        [0.014, 0.008],
        Vec3::new(0.33, 0.22, 0.13),
    );
    for tuft in 0..7 {
        let way = turned((tuft as f32 - 3.0) * 0.62 + chance.around(0.12));
        let end = middle + way * chance.within(0.1, 0.19);
        c.twig(middle, end, [0.008, 0.005], Vec3::new(0.35, 0.24, 0.13));
        for _ in 0..150 {
            let start = middle.lerp(end, chance.within(0.35, 1.0));
            let out = turned(way.x.atan2(-way.y) + chance.around(1.35));
            c.leaf(Leaf {
                at: start,
                along: out * chance.within(0.16, 0.27),
                wide: 0.0027,
                color: green * chance.within(0.65, 1.3),
                through: 0.25,
                outline: needle,
                veins: 0.0,
            });
        }
    }
    c
}

/// How the leaves of a broad tree look.
struct Foliage {
    color: Vec3,
    other: Vec3,
    outline: Outline,
    long: [f32; 2],
    slim: f32,
    veins: f32,
    twigs: usize,
    each: usize,
}

fn broad(chance: &mut Chance, own: &Foliage) -> Canvas {
    let mut c = Canvas::new(SIDE, own.color * 0.9);
    let bark = Vec3::new(0.3, 0.22, 0.15);
    let (from, to) = (Vec2::new(0.5, 1.0), Vec2::new(0.5, 0.2));
    let mut leaves = Vec::new();
    for twig in 0..own.twigs {
        let t = twig as f32 / own.twigs as f32;
        let side = if twig % 2 == 0 { 1.0 } else { -1.0 };
        let start = from.lerp(to, t * 0.9);
        let way = turned(side * chance.within(0.5, 1.15) * (1.0 - t * 0.6));
        let end = start + way * (0.42 * (1.0 - t * 0.45)) * chance.within(0.75, 1.0);
        c.twig(start, end, [0.006, 0.0025], bark);
        for leaf in 0..own.each {
            let t = (leaf as f32 + 0.7) / own.each as f32;
            let side = if leaf % 2 == 0 { 1.0 } else { -1.0 };
            let long = chance.within(own.long[0], own.long[1]);
            let angle = way.x.atan2(-way.y) + side * chance.within(0.25, 1.2) * (1.15 - t);
            let at = (start.lerp(end, t)).clamp(Vec2::splat(0.05), Vec2::splat(0.95));
            let along = turned(angle) * long;
            let tip = (at + along).clamp(Vec2::splat(0.01), Vec2::splat(0.99));
            leaves.push(Leaf {
                at,
                along: tip - at,
                wide: long * own.slim * chance.within(0.7, 1.05),
                color: own.color.lerp(own.other, chance.next()) * chance.within(0.78, 1.16),
                through: 0.75,
                outline: own.outline,
                veins: own.veins,
            });
        }
    }
    c.twig(from, to, [0.009, 0.004], bark);
    // In no order, so that no twig lies above all others.
    for at in (1..leaves.len()).rev() {
        leaves.swap(at, (chance.next() * at as f32) as usize);
    }
    for leaf in leaves {
        c.leaf(leaf);
    }
    c
}

fn fern(chance: &mut Chance) -> Canvas {
    let green = Vec3::new(0.29, 0.385, 0.165);
    let mut c = Canvas::new(SIDE, green * 0.9);
    c.twig(
        Vec2::new(0.5, 1.0),
        Vec2::new(0.5, 0.02),
        [0.008, 0.002],
        green * 0.8,
    );
    let pairs = 34;
    for pair in 0..pairs {
        let t = pair as f32 / pairs as f32;
        let at = Vec2::new(0.5, 0.94 - 0.92 * t);
        let long = 0.48 * (smooth(-0.15, 0.3, t) * (1.0 - t).powf(0.85)).max(0.02);
        for side in [-1.0_f32, 1.0] {
            let way = turned(side * (1.35 - 0.3 * t));
            let tone = green * chance.within(0.82, 1.15);
            c.twig(at, at + way * long, [0.0025, 0.001], green * 0.75);
            let count = ((long / 0.0165) as usize).max(3);
            for part in 0..count {
                let u = part as f32 / count as f32;
                for half in [-1.0_f32, 1.0] {
                    let out = turned(way.x.atan2(-way.y) + half * 1.15);
                    c.leaf(Leaf {
                        at: at + way * long * u,
                        along: out * (0.034 * (1.0 - u * 0.85)),
                        wide: 0.0085 * (1.0 - u * 0.5),
                        color: tone * (1.0 + 0.1 * u),
                        through: 0.8,
                        outline: lobe,
                        veins: 0.0,
                    });
                }
            }
        }
    }
    c
}

fn flowers(chance: &mut Chance) -> Canvas {
    let green = Vec3::new(0.3, 0.42, 0.16);
    let mut c = Canvas::new(SIDE, green * 0.9);
    for stem in 0..9 {
        let foot = Vec2::new(0.5 + chance.around(0.12), 1.0);
        let head = Vec2::new(0.5 + chance.around(0.38), chance.within(0.12, 0.55));
        c.twig(foot, head, [0.0045, 0.003], green * chance.within(0.8, 1.1));
        for _ in 0..4 {
            let t = chance.within(0.1, 0.7);
            c.leaf(Leaf {
                at: foot.lerp(head, t),
                along: turned(chance.around(1.2)) * chance.within(0.08, 0.17),
                wide: 0.012,
                color: green * chance.within(0.8, 1.2),
                through: 0.7,
                outline: egg,
                veins: 0.0,
            });
        }
        let (petal, heart) = if stem % 3 == 0 {
            (Vec3::new(0.93, 0.79, 0.12), Vec3::new(0.8, 0.55, 0.05))
        } else {
            (Vec3::new(0.93, 0.93, 0.9), Vec3::new(0.92, 0.72, 0.1))
        };
        let size = chance.within(0.036, 0.055);
        for at in 0..13 {
            let way = turned(at as f32 / 13.0 * std::f32::consts::TAU + 0.1);
            c.leaf(Leaf {
                at: head,
                along: Vec2::new(way.x, way.y * 0.72) * size,
                wide: size * 0.19,
                color: petal * chance.within(0.9, 1.0),
                through: 0.5,
                outline: lobe,
                veins: 0.0,
            });
        }
        let flat = Vec2::new(size * 0.24, 0.0);
        c.twig(
            head - flat * 0.4,
            head + flat * 0.4,
            [size * 0.24; 2],
            heart,
        );
    }
    c
}

/// Three-part leaves on thin stems, as of wood sorrel.
fn herbs(chance: &mut Chance) -> Canvas {
    let green = Vec3::new(0.3, 0.415, 0.2);
    let mut c = Canvas::new(SIDE, green * 0.9);
    for _ in 0..34 {
        let foot = Vec2::new(0.5 + chance.around(0.2), 1.0);
        let head = Vec2::new(0.5 + chance.around(0.38), chance.within(0.2, 0.85));
        c.twig(foot, head, [0.0035, 0.002], green * 0.75);
        let (turn, tone) = (chance.around(0.9), green * chance.within(0.75, 1.15));
        for part in 0..3 {
            let angle = turn + part as f32 * 2.09;
            c.leaf(Leaf {
                at: head,
                along: turned(angle) * Vec2::new(0.09, 0.065),
                wide: 0.036,
                color: tone * chance.within(0.92, 1.06),
                through: 0.85,
                outline: |t| (t.powf(0.8) * (1.0 - t.powi(5))).clamp(0.0, 1.0),
                veins: 5.0,
            });
        }
    }
    c
}

/// Bark with plates that are `long` times as high as wide.
fn bark(seed: u32, light: Vec3, dark: Vec3, wide: i32, high: i32, moss: f32) -> Canvas {
    let mut c = Canvas::new(SIDE, light);
    c.fill(|at| {
        let bend = rough(at.x * 4.0, at.y * 4.0, seed, 3, Some(4)) * 0.3;
        let (near, second, which) = cells(
            (at.x + bend * 0.14) * wide as f32,
            (at.y + bend * 0.1) * high as f32,
            seed,
            // The grid repeats in both directions when both counts divide it.
            wide * high,
        );
        let plate = smooth(0.02, 0.3, second - near);
        let fine = rough(at.x * 24.0, at.y * 8.0, seed + 5, 4, Some(8 * 3)) * 0.5 + 0.5;
        let tone = 0.78 + 0.3 * super::noise::unit(which) + 0.35 * (fine - 0.5);
        let own = dark.lerp(light * tone, plate * (0.55 + 0.45 * fine));
        let green = smooth(
            0.1,
            0.6,
            rough(at.x * 3.0, at.y * 3.0, seed + 9, 4, Some(3)),
        ) * moss;
        let own = own.lerp(Vec3::new(0.25, 0.32, 0.13) * (0.7 + 0.6 * fine), green);
        (own, plate * 0.75 + fine * 0.25, 0.95)
    });
    c
}

fn birch_bark(seed: u32) -> Canvas {
    let mut c = Canvas::new(SIDE, Vec3::ONE);
    c.fill(|at| {
        let fine = rough(at.x * 8.0, at.y * 32.0, seed, 3, Some(32)) * 0.5 + 0.5;
        let dash = rough(at.x * 5.0, at.y * 40.0, seed + 3, 2, Some(40));
        let band = smooth(0.24, 0.42, dash);
        let scar = smooth(
            0.32,
            0.55,
            rough(at.x * 3.0, at.y * 4.0, seed + 7, 4, Some(12)),
        );
        let white = Vec3::new(0.86, 0.84, 0.79) * (0.84 + 0.2 * fine);
        let own = white.lerp(Vec3::new(0.34, 0.27, 0.22), band * 0.75);
        let own = own.lerp(Vec3::new(0.13, 0.11, 0.1) * (0.6 + fine), scar);
        (own, 0.7 + 0.2 * fine - 0.3 * band - 0.4 * scar, 0.75)
    });
    c
}

fn beech_bark(seed: u32) -> Canvas {
    let mut c = Canvas::new(SIDE, Vec3::ONE);
    c.fill(|at| {
        let fine = rough(at.x * 12.0, at.y * 12.0, seed, 4, Some(12)) * 0.5 + 0.5;
        let spot = smooth(
            0.05,
            0.4,
            rough(at.x * 5.0, at.y * 4.0, seed + 3, 4, Some(20)),
        );
        let line = smooth(
            0.3,
            0.5,
            rough(at.x * 4.0, at.y * 28.0, seed + 6, 2, Some(28)),
        );
        let own = Vec3::new(0.43, 0.42, 0.38) * (0.75 + 0.4 * fine);
        let own = own.lerp(Vec3::new(0.56, 0.57, 0.52), spot * 0.55);
        let own = own.lerp(Vec3::new(0.27, 0.3, 0.18), smooth(0.55, 0.9, fine) * 0.5);
        (
            own * (1.0 - 0.1 * line),
            0.6 + 0.3 * fine - 0.06 * line,
            0.85,
        )
    });
    c
}

fn stone(seed: u32) -> Canvas {
    let mut c = Canvas::new(SIDE, Vec3::ONE);
    c.fill(|at| rock(at, seed));
    c
}

fn rock(at: Vec2, seed: u32) -> (Vec3, f32, f32) {
    let large = rough(at.x * 4.0, at.y * 4.0, seed, 6, Some(4)) * 0.5 + 0.5;
    let (near, second, _) = cells(at.x * 6.0 + large * 1.6, at.y * 6.0 + large, seed + 3, 6);
    let crack = smooth(0.0, 0.07, second - near);
    let fine = rough(at.x * 40.0, at.y * 40.0, seed + 8, 3, Some(40)) * 0.5 + 0.5;
    let own = Vec3::new(0.43, 0.42, 0.39) * (0.55 + 0.6 * large + 0.25 * (fine - 0.5));
    let moss = smooth(
        0.52,
        0.72,
        rough(at.x * 5.0, at.y * 5.0, seed + 13, 5, Some(5)) * 0.5 + 0.5,
    );
    let lichen = smooth(
        0.62,
        0.7,
        rough(at.x * 9.0, at.y * 9.0, seed + 17, 4, Some(9)) * 0.5 + 0.5,
    );
    let own = own.lerp(Vec3::new(0.62, 0.62, 0.54), lichen * 0.6);
    let own = own.lerp(
        Vec3::new(0.24, 0.31, 0.12) * (0.6 + 0.8 * fine),
        moss * 0.85,
    );
    let high = large * 0.75 + 0.15 * fine + 0.1 * moss;
    (own * (0.55 + 0.45 * crack), high * (0.7 + 0.3 * crack), 0.9)
}

/// All pictures of leaves, in the order of [`layer`].
pub(crate) fn flora(seed: u32) -> Vec<Sheet> {
    let birch = Foliage {
        color: Vec3::new(0.32, 0.4, 0.185),
        other: Vec3::new(0.42, 0.46, 0.22),
        outline: toothed,
        long: [0.05, 0.075],
        slim: 0.42,
        veins: 7.0,
        twigs: 17,
        each: 18,
    };
    let beech = Foliage {
        color: Vec3::new(0.245, 0.335, 0.155),
        other: Vec3::new(0.335, 0.41, 0.195),
        outline: egg,
        long: [0.06, 0.095],
        slim: 0.36,
        veins: 9.0,
        twigs: 16,
        each: 17,
    };
    let bush = Foliage {
        color: Vec3::new(0.24, 0.325, 0.165),
        other: Vec3::new(0.34, 0.385, 0.19),
        outline: egg,
        long: [0.036, 0.06],
        slim: 0.37,
        veins: 6.0,
        twigs: 18,
        each: 21,
    };
    let chance = &mut Chance::new(seed + 400);
    vec![
        spruce(chance).sheet(1.2, false),
        pine(chance).sheet(1.2, false),
        broad(chance, &birch).sheet(2.0, false),
        broad(chance, &beech).sheet(2.0, false),
        fern(chance).sheet(1.6, false),
        broad(chance, &bush).sheet(2.0, false),
        flowers(chance).sheet(1.4, false),
        herbs(chance).sheet(1.8, false),
    ]
}

/// Needles, leaves and twigs that fell on dark earth.
fn forest_floor(chance: &mut Chance, seed: u32) -> Canvas {
    let mut c = Canvas::new(SIDE, Vec3::ZERO);
    c.fill(|at| {
        let fine = rough(at.x * 16.0, at.y * 16.0, seed, 5, Some(16)) * 0.5 + 0.5;
        let moss = smooth(
            0.5,
            0.7,
            rough(at.x * 3.0, at.y * 3.0, seed + 5, 5, Some(3)) * 0.5 + 0.5,
        );
        let earth = Vec3::new(0.25, 0.18, 0.12) * (0.5 + 0.8 * fine);
        let green = Vec3::new(0.22, 0.3, 0.09) * (0.5 + 0.9 * fine);
        (
            earth.lerp(green, moss * 0.8),
            fine * 0.35 + moss * 0.25,
            0.95,
        )
    });
    // On all sides of the edge, so that the picture fits to itself.
    let mut drop = |at: Vec2, along: Vec2, wide: f32, color: Vec3, outline: Outline, veins: f32| {
        for shift in 0..9 {
            let by = Vec2::new((shift % 3) as f32 - 1.0, (shift / 3) as f32 - 1.0);
            let near = at + by;
            if near.cmpgt(Vec2::splat(-0.2)).all() && near.cmplt(Vec2::splat(1.2)).all() {
                c.leaf(Leaf {
                    at: near,
                    along,
                    wide,
                    color,
                    through: 0.95,
                    outline,
                    veins,
                });
            }
        }
    };
    for at in 0..5200 {
        let place = Vec2::new(chance.next(), chance.next());
        let way = turned(chance.within(0.0, TAU));
        let tone = chance.within(0.5, 1.25);
        if at % 26 == 0 {
            let warm = Vec3::new(0.43, 0.27, 0.13).lerp(Vec3::new(0.52, 0.4, 0.22), chance.next());
            let long = chance.within(0.045, 0.085);
            drop(place, way * long, long * 0.34, warm * tone, egg, 8.0);
        } else if at % 130 == 7 {
            let gray = Vec3::new(0.3, 0.24, 0.18);
            drop(
                place,
                way * chance.within(0.1, 0.3),
                0.006,
                gray * tone,
                needle,
                0.0,
            );
        } else {
            let brown = Vec3::new(0.4, 0.27, 0.15);
            drop(
                place,
                way * chance.within(0.018, 0.034),
                0.0017,
                brown * tone,
                needle,
                0.0,
            );
        }
    }
    c
}

/// Short grass and moss, seen from above.
fn turf(chance: &mut Chance, seed: u32) -> Canvas {
    let mut c = Canvas::new(SIDE, Vec3::ZERO);
    c.fill(|at| {
        let fine = rough(at.x * 12.0, at.y * 12.0, seed, 5, Some(12)) * 0.5 + 0.5;
        (
            Vec3::new(0.17, 0.2, 0.08) * (0.5 + 0.8 * fine),
            fine * 0.3,
            0.95,
        )
    });
    for _ in 0..7000 {
        let at = Vec2::new(chance.next(), chance.next());
        let dry = smooth(0.7, 1.0, chance.next());
        let green = Vec3::new(0.27, 0.36, 0.11).lerp(Vec3::new(0.5, 0.45, 0.22), dry);
        c.leaf(Leaf {
            at,
            along: turned(chance.within(0.0, TAU)) * chance.within(0.02, 0.06),
            wide: 0.0028,
            color: green * chance.within(0.55, 1.2),
            through: 0.95,
            outline: needle,
            veins: 0.0,
        });
    }
    c
}

/// Trodden earth with small stones.
fn track(seed: u32) -> Canvas {
    let mut c = Canvas::new(SIDE, Vec3::ZERO);
    c.fill(|at| {
        let fine = rough(at.x * 10.0, at.y * 10.0, seed, 6, Some(10)) * 0.5 + 0.5;
        let mut own = Vec3::new(0.37, 0.29, 0.205) * (0.65 + 0.6 * fine);
        let mut high = fine * 0.4;
        for (count, part) in [(14, 0.28), (34, 0.45)] {
            let by = count as f32;
            let (near, _, which) = cells(at.x * by, at.y * by, seed + count as u32, count);
            let size = super::noise::unit(which.wrapping_mul(77)) * 0.46;
            if super::noise::unit(which) < part && near < size {
                let round = (1.0 - (near / size).powi(2)).sqrt();
                let tone = 0.75 + 0.5 * super::noise::unit(which.wrapping_mul(13));
                own = Vec3::new(0.46, 0.43, 0.38) * tone * (0.6 + 0.4 * round);
                high = 0.35 + 0.6 * round * size / 0.46;
            }
        }
        (own, high, 0.9)
    });
    c
}

/// A picture with heights as a scan: how many metres it shows, and how deep it is.
fn scan(canvas: &Canvas, steep: f32, metres: f32, depth: f32) -> Result<LandScan, SceneError> {
    let sheet = canvas.sheet(steep, true);
    let first = |all: &[Vec<u8>]| -> Vec<[u8; 4]> {
        let first = all.first().map_or(&[][..], Vec::as_slice);
        first.as_chunks().0.to_vec()
    };
    let (mut color, mut surface) = (first(&sheet.color), first(&sheet.surface));
    for (color, surface) in color.iter_mut().zip(&mut surface) {
        let [x, y, rough, open] = *surface;
        *surface = [x, y, color[3], rough];
        color[3] = open;
    }
    LandScan::new(canvas.side as u32, metres, depth, color, surface)
}

/// The picture of a part of the ground, of bark or of stone.
fn part(part: LandPart, seed: u32) -> Result<LandScan, SceneError> {
    let chance = &mut Chance::new(seed + 500 + part as u32);
    let brown = Vec3::new(0.34, 0.25, 0.19);
    let red = Vec3::new(0.5, 0.33, 0.2);
    let spruce = || bark(seed + 1, brown, brown * 0.3, 12, 18, 0.45);
    let pine = || bark(seed + 2, red, red * 0.25, 6, 6, 0.1);
    match part {
        LandPart::Needles => scan(&forest_floor(chance, seed + 21), 2.5, 1.9, 0.02),
        LandPart::Leaves => scan(&forest_floor(chance, seed + 25), 2.5, 1.9, 0.02),
        LandPart::Turf => scan(&turf(chance, seed + 22), 2.5, 1.5, 0.02),
        LandPart::Path => scan(&track(seed + 23), 3.5, 2.3, 0.03),
        LandPart::Rock => scan(&stone(seed + 24), 7.0, 7.0, 0.15),
        LandPart::Shore => scan(&track(seed + 26), 3.5, 2.3, 0.03),
        LandPart::SpruceBark => scan(&spruce(), 3.0, 1.1, 0.03),
        LandPart::PineBark => scan(&pine(), 4.0, 1.1, 0.04),
        LandPart::BirchBark => scan(&birch_bark(seed + 3), 2.0, 1.2, 0.01),
        LandPart::BeechBark => scan(&beech_bark(seed + 4), 1.5, 1.2, 0.01),
        LandPart::Stone => scan(&stone(seed + 5), 5.0, 1.5, 0.04),
    }
}

/// Pixels along each side of the picture of chance.
pub(crate) const GRAIN: usize = 256;

/// Four kinds of chance that repeat: clouds, crowns of trees, fine hills and single grains.
pub(crate) fn grain(seed: u32) -> Vec<Vec<u8>> {
    let mut all = Vec::with_capacity(GRAIN * GRAIN * 4);
    let byte = |part: f32| (part.clamp(0.0, 1.0) * 255.0).round() as u8;
    for at in 0..GRAIN * GRAIN {
        let x = (at % GRAIN) as f32 / GRAIN as f32;
        let y = (at / GRAIN) as f32 / GRAIN as f32;
        let cloud = rough(x * 4.0, y * 4.0, seed + 31, 6, Some(4)) * 0.75 + 0.5;
        let (near, _, _) = cells(x * 16.0, y * 16.0, seed + 32, 16);
        let fine = rough(x * 16.0, y * 16.0, seed + 33, 4, Some(16)) * 0.75 + 0.5;
        let single = super::noise::unit(super::noise::hash(at as i32, 5, seed));
        all.extend([cloud, 1.0 - near * near, fine, single].map(byte));
    }
    smaller(all, GRAIN)
}

/// Everything that is painted once for a landscape.
#[derive(Debug)]
pub(crate) struct Pictures {
    pub(crate) flora: Vec<Sheet>,
    pub(crate) grounds: Grounds,
    pub(crate) grain: Vec<Vec<u8>>,
}

impl Pictures {
    pub(crate) fn new(seed: u32, scans: LandScans) -> Result<Pictures, SceneError> {
        Ok(Pictures {
            flora: flora(seed),
            grounds: Grounds::new(scans, |own| part(own, seed))?,
            grain: grain(seed),
        })
    }
}
