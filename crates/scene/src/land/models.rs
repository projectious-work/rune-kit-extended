//! Trees and smaller plants, grown from rules.

use std::f32::consts::{PI, TAU};

use glam::{Quat, Vec3};

use super::noise::{Chance, mix, rough, smooth};
use super::paint::layer;

/// One corner of a plant.
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct Corner {
    pub(crate) at: [f32; 3],
    /// Its direction, and how open it is to the light.
    pub(crate) up: [i8; 4],
    /// Its place in the picture, in parts of 8 pictures.
    pub(crate) uv: [u16; 2],
    /// Which picture, how far wind moves it, when, and how much light goes through it.
    pub(crate) look: [u8; 4],
}

/// Corners and triangles.
#[derive(Clone, Debug, Default)]
pub(crate) struct Shape {
    pub(crate) corners: Vec<Corner>,
    pub(crate) triangles: Vec<[u32; 3]>,
}

/// A plant in several grades of detail, the finest first.
#[derive(Clone, Debug)]
pub(crate) struct Model {
    pub(crate) grades: Vec<Shape>,
    pub(crate) high: f32,
    /// The distance from its middle line to its farthest leaf.
    pub(crate) wide: f32,
}

/// How many kinds of trees there are; each has a picture from all sides.
pub(crate) const TREES: usize = 8;
/// Grades of trees, without their pictures.
pub(crate) const GRADES: usize = 3;

/// The smaller plants, after the trees in the list of all models.
pub(crate) mod small {
    pub(crate) const FERN: u8 = 0;
    pub(crate) const FERN_WIDE: u8 = 1;
    pub(crate) const BUSH: u8 = 2;
    pub(crate) const HERB: u8 = 3;
    pub(crate) const FLOWER: u8 = 4;
    pub(crate) const SPRUCE: u8 = 5;
    pub(crate) const BEECH: u8 = 6;
    pub(crate) const STONE: u8 = 7;
    pub(crate) const STONE_FLAT: u8 = 8;
    pub(crate) const LOG: u8 = 9;
    pub(crate) const BRANCH: u8 = 10;
    /// What lies around the eye only: pebbles, twigs and cones.
    pub(crate) const PEBBLE: u8 = 11;
    pub(crate) const PEBBLE_FLAT: u8 = 12;
    pub(crate) const PEBBLE_SHARP: u8 = 13;
    pub(crate) const TWIG: u8 = 14;
    pub(crate) const CONE: u8 = 15;
    /// Fallen leaves that lie close together.
    pub(crate) const LEAVES: u8 = 16;
    pub(crate) const COUNT: usize = 17;
}

/// What a leaf picture is fixed to.
#[derive(Clone, Copy)]
struct Card {
    at: Vec3,
    /// From its stem to its tip, with its length.
    along: Vec3,
    /// To its side, with half of its width.
    side: Vec3,
    /// How far its tip hangs down.
    droop: f32,
    layer: u8,
    sway: f32,
    through: f32,
    open: f32,
    /// The middle of the bunch of leaves that it belongs to.
    bunch: Option<Vec3>,
}

/// A part of a trunk or a branch: a place and how thick it is there.
type Knot = (Vec3, f32);

/// How much is left of a plant in one grade.
#[derive(Clone, Copy)]
struct Grade {
    /// One of how many leaf pictures, and how much larger it is for the others.
    every: usize,
    grow: f32,
    /// The thinnest branches: 0 is only the trunk.
    order: u32,
    /// How many times fewer sides and knots branches have.
    less: u32,
    /// The pieces of a leaf picture along its length.
    pieces: u32,
}

const fn grade(every: usize, grow: f32, order: u32, less: u32, pieces: u32) -> Grade {
    Grade {
        every,
        grow,
        order,
        less,
        pieces,
    }
}

/// What grows, before it is made of triangles.
#[derive(Default)]
struct Growth {
    /// Knots, picture, sides, how often the picture repeats along it, and the order of the branch.
    limbs: Vec<(Vec<Knot>, u8, u32, f32, u32)>,
    cards: Vec<Card>,
    /// The middle from which leaves point away.
    heart: Vec3,
    /// How much they do.
    round: f32,
    /// Whether its trunk spreads into roots at the ground.
    roots: bool,
}

fn byte(part: f32) -> u8 {
    (part.clamp(0.0, 1.0) * 255.0).round() as u8
}

fn sign(part: f32) -> i8 {
    (part.clamp(-1.0, 1.0) * 127.0).round() as i8
}

fn corner(at: Vec3, up: Vec3, open: f32, uv: [f32; 2], look: [u8; 4]) -> Corner {
    let up = up.normalize_or(Vec3::Y);
    Corner {
        at: at.to_array(),
        up: [sign(up.x), sign(up.y), sign(up.z), sign(open)],
        uv: uv.map(|n| ((n / 8.0).rem_euclid(1.001) * 65535.0) as u16),
        look,
    }
}

impl Shape {
    fn tube(&mut self, knots: &[Knot], layer: u8, sides: u32, repeat: f32, sway: f32, roots: bool) {
        let first = self.corners.len() as u32;
        let mut long = 0.0;
        let thick = knots.first().map_or(0.1, |own| own.1);
        let count = knots.len();
        for (at, (place, wide)) in knots.iter().enumerate() {
            let before = knots.get(at.saturating_sub(1)).map_or(*place, |own| own.0);
            let after = knots.get(at + 1).map_or(*place, |own| own.0);
            long += place.distance(before);
            let way = (after - before).normalize_or(Vec3::Y);
            let right = way.cross(Vec3::new(0.31, 0.2, 0.93)).normalize_or(Vec3::X);
            let front = right.cross(way);
            let part = at as f32 / (count - 1).max(1) as f32;
            for side in 0..=sides {
                let angle = side as f32 / sides as f32 * TAU;
                let out = right * angle.cos() + front * angle.sin();
                let wide = *wide * if roots { root(angle, place.y) } else { 1.0 };
                // Around it a whole number of pictures, so that no seam shows.
                let around = (thick * TAU / repeat * 1.6).round().max(1.0);
                let uv = [side as f32 / sides as f32 * around, long / repeat];
                let look = [layer, byte(sway * part), 0, 0];
                let open = mix(0.75, 0.95, part);
                self.corners
                    .push(corner(*place + out * wide, out, open, uv, look));
            }
        }
        for ring in 0..count.saturating_sub(1) as u32 {
            for side in 0..sides {
                let at = |ring: u32, side: u32| first + ring * (sides + 1) + side;
                let (a, b) = (at(ring, side), at(ring, side + 1));
                let (c, d) = (at(ring + 1, side + 1), at(ring + 1, side));
                self.triangles.extend([[a, c, b], [a, d, c]]);
            }
        }
    }

    fn card(&mut self, card: &Card, grade: &Grade, heart: Vec3, round: f32) {
        let (grow, pieces) = (grade.grow, grade.pieces);
        // A larger picture shows the same twig several times, so that leaves keep their size.
        let times = grow.round().max(1.0);
        let first = self.corners.len() as u32;
        let (along, side) = (card.along * grow, card.side * grow);
        let flat = side.cross(along).normalize_or(Vec3::Y);
        let phase = byte((card.at.x * 1.7 + card.at.z * 2.3 + card.at.y * 0.9).rem_euclid(1.0));
        for step in 0..=pieces {
            let t = step as f32 / pieces as f32;
            let middle = card.at + along * t - Vec3::Y * (card.droop * grow * t * t);
            for way in [-1.0_f32, 1.0] {
                let at = middle + side * way;
                let whole = (at - heart).normalize_or(Vec3::Y);
                // Each bunch is round by itself, so that it has a light and a dark side.
                let own = card.bunch.map(|middle| (at - middle).normalize_or(Vec3::Y));
                let out = own.map_or(whole, |own| (whole * 0.45 + own).normalize_or(Vec3::Y));
                let own = if flat.dot(out) < 0.0 { -flat } else { flat };
                let up = own.lerp(out, round);
                let sway = byte(card.sway * (0.55 + 0.45 * t));
                let look = [card.layer, sway, phase, byte(card.through)];
                // Half a pixel away from the edge.
                let uv = [(way * 0.498 + 0.5) * times, (0.999 - 0.998 * t) * times];
                self.corners.push(corner(at, up, card.open, uv, look));
            }
            if step < pieces {
                let at = first + step * 2;
                self.triangles
                    .extend([[at, at + 1, at + 3], [at, at + 3, at + 2]]);
            }
        }
    }
}

impl Growth {
    /// The shape in one grade.
    fn shape(&self, grade: &Grade) -> Shape {
        let mut shape = Shape::default();
        let less = grade.less;
        for (knots, layer, sides, repeat, own) in &self.limbs {
            if *own <= grade.order {
                let sides = (sides / less).max(3);
                let some: Vec<Knot> = if less > 1 && knots.len() > 4 {
                    let last = knots.len() - 1;
                    let keep = |at: &usize| at.is_multiple_of(less as usize) || *at == last;
                    let own = knots.iter().enumerate();
                    own.filter(|(at, _)| keep(at))
                        .map(|(_, own)| *own)
                        .collect()
                } else {
                    knots.clone()
                };
                let sway = if *own == 0 { 0.0 } else { 0.12 * *own as f32 };
                shape.tube(&some, *layer, sides, *repeat, sway, self.roots && *own == 0);
            }
        }
        for card in self.cards.iter().step_by(grade.every) {
            shape.card(card, grade, self.heart, self.round);
        }
        shape
    }

    fn model(&self, grades: &[Grade]) -> Model {
        let grades: Vec<Shape> = grades.iter().map(|grade| self.shape(grade)).collect();
        let (mut high, mut wide) = (0.1_f32, 0.1_f32);
        for corner in grades.iter().flat_map(|own| &own.corners) {
            high = high.max(corner.at[1]);
            wide = wide.max(corner.at[0].hypot(corner.at[2]));
        }
        Model { grades, high, wide }
    }
}

/// How much thicker a trunk is on one side near the ground, where its roots start.
fn root(angle: f32, high: f32) -> f32 {
    let near = (-high.max(0.0) / 0.32).exp();
    let lobes = (angle * 5.0 + (angle * 2.0).sin() * 0.9).sin() * 0.5 + 0.5;
    1.0 + near * (0.1 + 0.95 * lobes * lobes)
}

/// A trunk that goes up with small bends, thicker at its foot.
fn trunk(chance: &mut Chance, high: f32, wide: f32, bend: f32, knots: usize) -> Vec<Knot> {
    let seed = (chance.next() * 1e6) as u32;
    // More of them near the ground, where the roots start.
    let feet = [0.0, 0.12, 0.3, 0.6, 1.1].map(|y: f32| y / high);
    let feet = feet.into_iter().filter(|_| high > 6.0);
    let parts = (0..=knots).map(|at| at as f32 / knots as f32);
    let parts = parts.filter(|t| *t == 0.0 || high <= 6.0 || t * high > 1.3);
    let mut parts: Vec<f32> = std::iter::once(-1.0)
        .chain(feet)
        .chain(parts.skip(1))
        .collect();
    if high <= 6.0 {
        parts.insert(1, 0.0);
    }
    parts
        .into_iter()
        .map(|t| {
            let (first, t) = (t < 0.0, t.max(0.0));
            let sway = |own: u32| rough(t * 2.3, 0.5, seed + own, 2, None) * bend * t.sqrt();
            let foot = 1.0 + 0.55 * (-t * high / 0.5).exp();
            // It starts below the ground, which may be steep.
            let y = if first { -0.6 } else { t * high };
            (
                Vec3::new(sway(1), y, sway(2)),
                wide * foot * (1.0 - t).powf(0.85) + 0.012,
            )
        })
        .collect()
}

/// Where a trunk is at a height.
fn on(knots: &[Knot], high: f32) -> Knot {
    for pair in knots.windows(2) {
        if let [(a, wide), (b, thin)] = pair
            && high <= b.y
        {
            let t = ((high - a.y) / (b.y - a.y).max(1e-4)).clamp(0.0, 1.0);
            return (a.lerp(*b, t), mix(*wide, *thin, t));
        }
    }
    knots.last().copied().unwrap_or((Vec3::ZERO, 0.1))
}

/// How a conifer grows.
struct Conifer {
    high: f32,
    wide: f32,
    /// The reach of its longest branches.
    reach: f32,
    /// Where its crown starts, in parts of its height.
    from: f32,
    whorls: usize,
    each: usize,
    /// How far its branches hang at the foot of the crown.
    hang: f32,
    /// Length of the pictures of twigs.
    card: f32,
    leaf: u8,
    bark: u8,
    /// Dead branches below the crown.
    bare: usize,
}

fn conifer(seed: u32, own: &Conifer) -> Growth {
    let chance = &mut Chance::new(seed);
    let stem = trunk(chance, own.high, own.wide, own.high * 0.012, 14);
    let mut growth = Growth {
        heart: Vec3::new(0.0, own.high * 0.42, 0.0),
        round: 0.45,
        roots: own.high > 6.0,
        ..Growth::default()
    };
    for bare in 0..own.bare {
        let t = bare as f32 / own.bare as f32;
        let (foot, wide) = on(&stem, mix(0.08, own.from, t) * own.high);
        let angle = chance.within(0.0, TAU);
        let out = Vec3::new(angle.sin(), chance.within(-0.35, 0.1), angle.cos());
        let long = own.reach * chance.within(0.12, 0.42);
        let knots = vec![
            (foot, wide * 0.16),
            (foot + out * long * 0.5, wide * 0.1),
            (foot + out * long - Vec3::Y * long * 0.12, 0.004),
        ];
        growth.limbs.push((knots, own.bark, 3, 1.0, 2));
    }
    for whorl in 0..own.whorls {
        let t = (whorl as f32 + chance.around(0.3)) / own.whorls as f32;
        let t = t.clamp(0.0, 0.995);
        let high = mix(own.from, 0.985, t) * own.high;
        let (foot, wide) = on(&stem, high);
        let shape = (1.0 - t).powf(0.8) * smooth(-0.1, 0.14, t);
        for branch in 0..own.each {
            let turn = whorl as f32 * 2.4 + branch as f32 / own.each as f32 * TAU;
            let angle = turn + chance.around(0.35);
            let long = own.reach * shape * chance.within(0.72, 1.12) + own.card * 0.45;
            let rise = mix(-own.hang, 0.75, t.powf(1.3)) + chance.around(0.12);
            let out = Vec3::new(angle.sin(), rise, angle.cos()).normalize();
            let level = Vec3::new(angle.cos(), 0.0, -angle.sin());
            // Branches sink in the middle and rise at their tips.
            let along = |u: f32| {
                let sink = long * 0.13 * (4.0 * u * (1.0 - u)) * (1.0 - t);
                foot + out * (long * u) - Vec3::Y * sink
            };
            if long > own.card * 0.9 {
                let thick = (wide * 0.22).min(0.07);
                let knots = (0..4).map(|at| {
                    let u = at as f32 / 3.0;
                    (along(u * 0.92), mix(thick, 0.006, u))
                });
                growth.limbs.push((knots.collect(), own.bark, 4, 1.0, 1));
            }
            let count = ((long / own.card) * 2.3).ceil().max(1.0) as usize;
            for at in 0..count {
                let u = (at as f32 + 0.35) / count as f32;
                let u = mix(0.12, 1.0, u);
                let tip = at + 1 == count;
                let deep = (u * long / (own.reach * 0.8)).clamp(0.0, 1.0);
                let open = mix(0.28, 1.0, deep.powf(0.8).max(t * t));
                for half in [-1.0_f32, 1.0] {
                    if tip && half > 0.0 {
                        continue;
                    }
                    let fan = if tip {
                        0.0
                    } else {
                        half * chance.within(0.55, 0.95)
                    };
                    let way = Quat::from_axis_angle(Vec3::Y, -fan) * out;
                    let way = (way + Vec3::Y * chance.around(0.12)).normalize();
                    let size = own.card * chance.within(0.78, 1.15) * mix(1.0, 0.75, t);
                    let side = way.cross(Vec3::Y).normalize_or(level);
                    let side = Quat::from_axis_angle(way, chance.around(0.5)) * side;
                    growth.cards.push(Card {
                        at: along((u - 0.25).max(0.02)),
                        along: way * size,
                        side: side * size * 0.5,
                        droop: size * chance.within(0.1, 0.32) * (1.0 - t * 0.7),
                        layer: own.leaf,
                        sway: mix(0.25, 1.0, u * (1.0 - 0.3 * t)),
                        through: 0.35,
                        open,
                        bunch: None,
                    });
                }
            }
        }
    }
    growth.limbs.push((stem, own.bark, 20, 1.1, 0));
    growth
}

/// How a broad tree grows.
struct Broad {
    high: f32,
    wide: f32,
    /// The height of the first branch, in parts of the height.
    from: f32,
    /// Half of the width of the crown.
    reach: f32,
    boughs: usize,
    /// How steep branches rise.
    rise: f32,
    card: f32,
    /// Pictures of leaves at each twig.
    each: usize,
    leaf: u8,
    bark: u8,
    hang: f32,
}

/// Grows one branch and those that leave it.
fn bough(growth: &mut Growth, chance: &mut Chance, own: &Broad, from: Knot, way: Vec3, order: u32) {
    let crown = Vec3::new(0.0, own.high * mix(own.from, 1.0, 0.55), 0.0);
    let size = Vec3::new(own.reach, own.high * (1.0 - own.from) * 0.55, own.reach);
    let long = match order {
        1 => own.reach * 0.95,
        2 => own.reach * 0.55,
        _ => own.reach * 0.33,
    } * chance.within(0.75, 1.15);
    let mut knots = vec![from];
    let (mut at, mut way) = (from.0, way);
    for step in 1..=4 {
        let bend = Vec3::new(
            chance.around(0.3),
            chance.around(0.2) + 0.1,
            chance.around(0.3),
        );
        way = (way + bend).normalize();
        at += way * (long / 4.0);
        knots.push((at, mix(from.1, from.1 * 0.3, step as f32 / 4.0)));
    }
    let sides = if order == 1 { 6 } else { 3 };
    growth
        .limbs
        .push((knots.clone(), own.bark, sides, 1.2, order));
    if order < 3 {
        let count = if order == 1 { 5 } else { 4 };
        for child in 0..count {
            let t = mix(0.3, 1.0, child as f32 / (count - 1) as f32);
            let index = ((t * 4.0).round() as usize).min(4);
            let Some((place, thick)) = knots.get(index).copied() else {
                continue;
            };
            let turn = child as f32 * 2.4 + chance.around(0.5);
            let side = way.cross(Vec3::new(0.2, 0.9, 0.3)).normalize_or(Vec3::X);
            let out = Quat::from_axis_angle(way, turn) * side;
            let next = (way * 0.75 + out * 0.85 + Vec3::Y * 0.12).normalize();
            bough(growth, chance, own, (place, thick * 0.68), next, order + 1);
        }
        return;
    }
    let bunch = (from.0 + at) / 2.0 - Vec3::Y * own.card * 0.35;
    for leaf in 0..own.each {
        let t = mix(0.15, 1.0, (leaf as f32 + chance.next()) / own.each as f32);
        let index = ((t * 4.0) as usize).min(3);
        let place = match (knots.get(index), knots.get(index + 1)) {
            (Some(a), Some(b)) => a.0.lerp(b.0, t * 4.0 - index as f32),
            _ => at,
        };
        let out = (place - crown).normalize_or(Vec3::Y);
        let wish = Vec3::new(chance.around(1.0), chance.around(0.6), chance.around(1.0));
        let along = (out * 0.5 + way * 0.5 + wish * 0.8 - Vec3::Y * own.hang).normalize();
        let up = (out * 0.4 + Vec3::Y * 0.7 + wish.cross(out) * 0.6).normalize_or(Vec3::Y);
        let side = along.cross(up).normalize_or(Vec3::X);
        let length = own.card * chance.within(0.75, 1.2);
        let deep = ((place - crown) / size).length().clamp(0.0, 1.0);
        // The lower side of a bunch gets little light.
        let over = smooth(
            -0.6,
            0.7,
            (place + along * length * 0.5 - bunch).y / own.card,
        );
        growth.cards.push(Card {
            at: place,
            along: along * length,
            side: side * length * 0.5,
            droop: length * (0.12 + own.hang * 0.4),
            layer: own.leaf,
            sway: 0.95,
            through: 0.55,
            open: mix(0.2, 1.0, deep.powf(1.6) * mix(0.72, 1.0, out.y * 0.5 + 0.5))
                * mix(0.35, 1.0, over),
            bunch: Some(bunch),
        });
    }
}

fn broad(seed: u32, own: &Broad) -> Growth {
    let chance = &mut Chance::new(seed);
    let stem = trunk(chance, own.high * 0.9, own.wide, own.high * 0.05, 12);
    let mut growth = Growth {
        heart: Vec3::new(0.0, own.high * mix(own.from, 1.0, 0.4), 0.0),
        round: 0.62,
        roots: own.high > 6.0,
        ..Growth::default()
    };
    for at in 0..own.boughs {
        let t = at as f32 / own.boughs as f32;
        let (foot, wide) = on(&stem, mix(own.from, 0.88, t) * own.high);
        let angle = at as f32 * 2.4 + chance.around(0.4);
        let rise = own.rise * mix(0.55, 1.7, t) + chance.around(0.15);
        let way = Vec3::new(angle.sin(), rise, angle.cos()).normalize();
        let order = if t > 0.72 { 2 } else { 1 };
        bough(&mut growth, chance, own, (foot, wide * 0.5), way, order);
    }
    growth.limbs.push((stem, own.bark, 20, 1.3, 0));
    growth
}

/// The grades of a tree.
const TREE_GRADES: [Grade; GRADES] = [
    grade(1, 1.0, 3, 1, 2),
    grade(5, 1.9, 1, 2, 1),
    grade(19, 3.3, 0, 3, 1),
];

/// The kinds of trees: two spruces, two pines, two birches and two beeches.
pub(crate) fn trees(seed: u32) -> Vec<Model> {
    let spruce = |high: f32, reach: f32, from: f32, whorls: usize| Conifer {
        high,
        wide: high * 0.0105,
        reach,
        from,
        whorls,
        each: 7,
        hang: 0.42,
        card: 1.05,
        leaf: layer::SPRUCE,
        bark: layer::SPRUCE_BARK,
        bare: 16,
    };
    let pine = |high: f32, reach: f32, from: f32| Conifer {
        high,
        wide: high * 0.0112,
        reach,
        from,
        whorls: 15,
        each: 5,
        hang: -0.15,
        card: 1.05,
        leaf: layer::PINE,
        bark: layer::PINE_BARK,
        bare: 9,
    };
    let birch = |high: f32, reach: f32| Broad {
        high,
        wide: high * 0.0085,
        from: 0.34,
        reach,
        boughs: 11,
        rise: 1.1,
        card: 0.85,
        each: 8,
        leaf: layer::BIRCH,
        bark: layer::BIRCH_BARK,
        hang: 0.55,
    };
    let beech = |high: f32, reach: f32, from: f32| Broad {
        high,
        wide: high * 0.0122,
        from,
        reach,
        boughs: 12,
        rise: 0.62,
        card: 1.05,
        each: 8,
        leaf: layer::BEECH,
        bark: layer::BEECH_BARK,
        hang: 0.1,
    };
    vec![
        conifer(seed + 1, &spruce(27.0, 3.7, 0.16, 44)).model(&TREE_GRADES),
        conifer(seed + 2, &spruce(22.0, 3.3, 0.07, 38)).model(&TREE_GRADES),
        conifer(seed + 3, &pine(24.0, 3.6, 0.56)).model(&TREE_GRADES),
        conifer(seed + 4, &pine(21.0, 3.4, 0.48)).model(&TREE_GRADES),
        broad(seed + 5, &birch(19.0, 3.0)).model(&TREE_GRADES),
        broad(seed + 6, &birch(16.5, 2.8)).model(&TREE_GRADES),
        broad(seed + 7, &beech(23.0, 5.4, 0.3)).model(&TREE_GRADES),
        broad(seed + 8, &beech(17.0, 5.6, 0.06)).model(&TREE_GRADES),
    ]
}

/// Cards in a ring that rise from one place.
struct Ring {
    count: usize,
    long: f32,
    wide: f32,
    rise: f32,
    droop: f32,
    layer: u8,
    through: f32,
    /// How far from the middle they start.
    from: f32,
}

fn ring(growth: &mut Growth, chance: &mut Chance, own: &Ring) {
    for at in 0..own.count {
        let angle = (at as f32 + chance.around(0.35)) / own.count as f32 * TAU;
        let out = Vec3::new(angle.sin(), 0.0, angle.cos());
        let rise = own.rise * chance.within(0.75, 1.25);
        let along = (out + Vec3::Y * rise).normalize() * own.long * chance.within(0.75, 1.15);
        let side = Vec3::Y.cross(out);
        growth.cards.push(Card {
            at: out * own.from - Vec3::Y * 0.03,
            along,
            side: side * own.wide / 2.0,
            droop: own.droop * own.long,
            layer: own.layer,
            sway: 0.7,
            through: own.through,
            open: 0.85,
            bunch: None,
        });
    }
}

/// A plant without wood.
fn leaves(seed: u32, rings: &[Ring], pieces: [u32; 2], every: usize) -> Model {
    let mut growth = Growth {
        heart: Vec3::new(0.0, -0.6, 0.0),
        round: 0.5,
        ..Growth::default()
    };
    let chance = &mut Chance::new(seed);
    for own in rings {
        ring(&mut growth, chance, own);
    }
    let [fine, coarse] = pieces;
    let grow = (every as f32).sqrt();
    growth.model(&[grade(1, 1.0, 9, 1, fine), grade(every, grow, 9, 1, coarse)])
}

/// A stone: a ball cut by planes, with dents. `rings` are those of its two grades, and `sharp` says
/// how hard its edges are.
fn boulder(seed: u32, size: Vec3, rings: [u32; 2], sharp: f32) -> Model {
    let chance = &mut Chance::new(seed);
    let cuts: Vec<(Vec3, f32)> = (0..15)
        .map(|at| {
            // Spread over the ball, so that no side stays round.
            let (up, around) = (1.0 - (at as f32 + 0.5) / 7.5, at as f32 * 2.4);
            let flat = (1.0 - up * up).sqrt();
            let way = Vec3::new(flat * around.sin(), up, flat * around.cos());
            let wish = [0.4; 3].map(|far| chance.around(far));
            (
                (way + Vec3::from(wish)).normalize(),
                chance.within(0.62, 0.95),
            )
        })
        .collect();
    let far = |way: Vec3| {
        let sum: f32 = cuts
            .iter()
            .map(|(cut, far)| (way.dot(*cut).max(0.0) / far).powf(sharp))
            .sum();
        sum.powf(-1.0 / sharp).min(1.3)
    };
    let ball = |rings: u32| {
        let mut shape = Shape::default();
        let sides = rings * 2;
        let place = |ring: u32, side: u32| {
            let (up, around) = (
                ring as f32 / rings as f32 * PI,
                (side % sides) as f32 / sides as f32 * TAU,
            );
            let way = Vec3::new(up.sin() * around.sin(), up.cos(), up.sin() * around.cos());
            let (x, y) = (way.x * 2.0 + way.y * 3.1, way.z * 2.0 - way.y * 1.7);
            let dent = rough(x, y, seed, 4, None);
            way * size * far(way) * (1.0 + 0.1 * dent)
        };
        for ring in 0..=rings {
            for side in 0..=sides {
                let at = place(ring, side);
                let before = (side + sides - 1) % sides;
                let across = place(ring, side + 1) - place(ring, before);
                let down = place((ring + 1).min(rings), side) - place(ring.saturating_sub(1), side);
                let up = down.cross(across).normalize_or(at.normalize_or(Vec3::Y));
                let up = if up.dot(at) < 0.0 { -up } else { up };
                let uv = [
                    side as f32 / sides as f32 * 2.0,
                    ring as f32 / rings as f32 * 1.5,
                ];
                let open = smooth(-0.5, 0.35, at.y / size.y) * 0.75 + 0.25;
                shape
                    .corners
                    .push(corner(at, up, open, uv, [layer::STONE, 0, 0, 0]));
                if ring < rings && side < sides {
                    let a = ring * (sides + 1) + side;
                    let c = a + sides + 1;
                    shape.triangles.extend([[a, c, c + 1], [a, c + 1, a + 1]]);
                }
            }
        }
        shape
    };
    Model {
        grades: rings.map(ball).into(),
        high: size.y * 1.3,
        wide: size.x.max(size.z) * 1.3,
    }
}

/// A cone of a spruce that lies on the ground.
fn cone() -> Model {
    let make = |rings: u32, sides: u32| {
        let mut shape = Shape::default();
        let knots: Vec<Knot> = (0..=rings)
            .map(|at| {
                let t = at as f32 / rings as f32;
                let scale = if at % 2 == 0 { 1.0 } else { 0.72 };
                let wide = 0.021 * (1.0 - (t * 1.9 - 0.8).powi(2)).max(0.03).sqrt() * scale;
                (Vec3::new((t - 0.5) * 0.11, 0.016, 0.0), wide)
            })
            .collect();
        shape.tube(&knots, layer::PINE_BARK, sides, 0.5, 0.0, false);
        shape
    };
    Model {
        grades: vec![make(14, 8), make(3, 4)],
        high: 0.04,
        wide: 0.06,
    }
}

/// Curled leaves that fell from a beech.
fn fallen(seed: u32) -> Model {
    let chance = &mut Chance::new(seed);
    let mut shape = Shape::default();
    for _ in 0..14 {
        let angle = chance.within(0.0, TAU);
        let far = 0.3 * chance.next().sqrt();
        let way = chance.within(0.0, TAU);
        let at = Vec3::new(
            angle.sin() * far,
            chance.within(0.004, 0.02),
            angle.cos() * far,
        );
        let along =
            Vec3::new(way.sin(), chance.around(0.35), way.cos()) * chance.within(0.032, 0.05);
        let side = along.cross(Vec3::Y) * 0.58;
        let curl = Vec3::Y * chance.within(0.004, 0.017);
        let first = shape.corners.len() as u32;
        let up = side.cross(along).normalize_or(Vec3::Y);
        let up = if up.y < 0.0 { -up } else { up };
        let shade = chance.next();
        for (step, wide, high) in [
            (-1.0, 0.0, 0.4),
            (-0.25, 1.0, 1.0),
            (-0.1, 0.0, 0.0),
            (1.0, 0.0, 0.9),
        ] {
            let middle = at + along * step + curl * high;
            let sides: &[f32] = if wide > 0.0 { &[-1.0, 1.0] } else { &[0.0] };
            for own in sides {
                let uv = [shade + own * 0.02, step * 0.03 + shade];
                let bow = up + side * (own * -6.0);
                let look = [layer::PINE_BARK, 0, 0, 0];
                shape
                    .corners
                    .push(corner(middle + side * *own, bow, 0.95, uv, look));
            }
        }
        // The stem, both sides, the rib and the tip.
        let [stem, left, right, rib, tip] = std::array::from_fn(|own| first + own as u32);
        shape.triangles.extend([
            [stem, left, rib],
            [stem, rib, right],
            [left, tip, rib],
            [rib, tip, right],
        ]);
    }
    let few = Shape {
        corners: shape.corners.clone(),
        triangles: shape.triangles.iter().copied().skip(28).collect(),
    };
    Model {
        grades: vec![shape, few],
        high: 0.05,
        wide: 0.36,
    }
}

/// A trunk that fell.
fn log(seed: u32, long: f32, wide: f32, bark: u8) -> Model {
    let chance = &mut Chance::new(seed);
    let mut growth = Growth::default();
    let knots = (0..=8).map(|at| {
        let t = at as f32 / 8.0;
        let at = Vec3::new(
            (t - 0.5) * long,
            wide * 0.55 + chance.around(wide * 0.2),
            (t * 2.0).sin() * long * 0.06,
        );
        (at, wide * mix(1.0, 0.55, t))
    });
    let knots: Vec<Knot> = knots.collect();
    for at in 0..5 {
        let (foot, thick) = on_side(&knots, 0.3 + at as f32 * 0.14);
        let way = Vec3::new(0.6, chance.within(0.1, 1.0), chance.around(1.0)).normalize();
        let end = foot + way * long * chance.within(0.06, 0.16);
        let twig = vec![(foot, thick * 0.25), (end, thick * 0.08)];
        growth.limbs.push((twig, bark, 4, 1.0, 1));
    }
    growth.limbs.push((knots, bark, 10, 1.1, 0));
    growth.model(&[grade(1, 1.0, 9, 1, 1), grade(1, 1.0, 0, 2, 1)])
}

fn on_side(knots: &[Knot], t: f32) -> Knot {
    let at = (t * (knots.len() - 1) as f32) as usize;
    knots.get(at).copied().unwrap_or((Vec3::ZERO, 0.1))
}

/// A young tree.
fn sapling(growth: &Growth) -> Model {
    growth.model(&[grade(1, 1.0, 1, 2, 2), grade(4, 1.9, 0, 4, 1)])
}

/// The smaller plants in the order of [`small`].
pub(crate) fn plants(seed: u32) -> Vec<Model> {
    let fern = |count: usize, long: f32, rise: f32| Ring {
        count,
        long,
        wide: long * 0.42,
        rise,
        droop: 0.42,
        layer: layer::FERN,
        through: 0.8,
        from: 0.03,
    };
    let bunch = |count: usize, long: f32, rise: f32, layer: u8, from: f32| Ring {
        count,
        long,
        wide: long,
        rise,
        droop: 0.1,
        layer,
        through: 0.75,
        from,
    };
    let young = Conifer {
        high: 2.3,
        wide: 0.028,
        reach: 0.8,
        from: 0.05,
        whorls: 12,
        each: 5,
        hang: 0.15,
        card: 0.5,
        leaf: layer::SPRUCE,
        bark: layer::SPRUCE_BARK,
        bare: 0,
    };
    let slim = Broad {
        high: 2.8,
        wide: 0.022,
        from: 0.25,
        reach: 0.95,
        boughs: 7,
        rise: 0.5,
        card: 0.42,
        each: 2,
        leaf: layer::BEECH,
        bark: layer::BEECH_BARK,
        hang: 0.1,
    };
    let bush = [
        bunch(5, 0.62, 2.2, layer::BUSH, 0.05),
        bunch(6, 0.58, 0.9, layer::BUSH, 0.12),
        bunch(6, 0.5, 0.35, layer::BUSH, 0.2),
    ];
    let herbs = [
        bunch(4, 0.3, 2.4, layer::HERB, 0.03),
        bunch(4, 0.28, 0.9, layer::HERB, 0.1),
    ];
    let all = [
        leaves(
            seed + 30,
            &[fern(9, 0.95, 0.95), fern(5, 0.7, 2.0)],
            [5, 2],
            2,
        ),
        leaves(
            seed + 31,
            &[fern(11, 1.25, 0.75), fern(5, 0.9, 1.7)],
            [5, 2],
            2,
        ),
        leaves(seed + 32, &bush, [2, 1], 3),
        leaves(seed + 33, &herbs, [1, 1], 2),
        leaves(
            seed + 34,
            &[bunch(3, 0.62, 5.0, layer::FLOWER, 0.02)],
            [2, 1],
            1,
        ),
        sapling(&conifer(seed + 35, &young)),
        sapling(&broad(seed + 36, &slim)),
        boulder(seed + 37, Vec3::new(0.8, 0.56, 0.68), [22, 8], 14.0),
        boulder(seed + 38, Vec3::new(1.05, 0.34, 0.8), [22, 8], 18.0),
        log(seed + 39, 7.5, 0.24, layer::SPRUCE_BARK),
        log(seed + 40, 1.9, 0.045, layer::BEECH_BARK),
        boulder(seed + 41, Vec3::new(0.075, 0.052, 0.062), [6, 3], 9.0),
        boulder(seed + 42, Vec3::new(0.085, 0.032, 0.066), [6, 3], 8.0),
        boulder(seed + 43, Vec3::new(0.07, 0.056, 0.06), [7, 3], 20.0),
        log(seed + 44, 0.42, 0.0075, layer::SPRUCE_BARK),
        cone(),
        fallen(seed + 45),
    ];
    debug_assert_eq!(all.len(), small::COUNT);
    all.into()
}
