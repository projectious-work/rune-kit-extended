//! The ground: how high it is, and what grows where.

use glam::{Vec2, Vec3};

use super::noise::{mix, rough, smooth};

/// Points of the fine map along each side.
pub(crate) const FINE: usize = 2048;
/// Metres between the points of the fine map.
pub(crate) const STEP: f32 = 2.0;
/// Points of the map of the far country along each side.
pub(crate) const COARSE: usize = 512;
/// Metres between the points of the map of the far country.
pub(crate) const COARSE_STEP: f32 = 32.0;
/// The height of the water.
pub(crate) const WATER: f32 = 0.0;

/// What is at one place of the ground, each from 0 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Cover {
    /// How dense the wood is.
    pub(crate) wood: f32,
    /// How near water is.
    pub(crate) wet: f32,
    /// How much of a path it is.
    pub(crate) path: f32,
    /// How much bare rock shows.
    pub(crate) rock: f32,
    /// How many of the trees have needles.
    pub(crate) needles: f32,
    /// How high and dense a meadow would grow.
    pub(crate) lush: f32,
}

/// A square map of the ground around the middle.
#[derive(Clone, Debug)]
pub(crate) struct Map {
    pub(crate) side: usize,
    pub(crate) step: f32,
    pub(crate) heights: Vec<f32>,
    /// Slope to x and to z, wood and wetness.
    pub(crate) first: Vec<[u8; 4]>,
    /// Path, rock, needles and lushness.
    pub(crate) second: Vec<[u8; 4]>,
}

/// Where the river is at `x`, and half of its width there.
pub(crate) fn river(x: f32) -> (f32, f32) {
    let z = 260.0 * (x / 620.0).sin() + 90.0 * (x / 231.0 + 1.0).sin() + 22.0 * (x / 67.0).sin();
    let lake =
        (-((x - 420.0) / 210.0).powi(2)).exp() + 0.7 * (-((x + 1150.0) / 260.0).powi(2)).exp();
    (z, 7.0 + 2.5 * (x / 97.0).sin() + 75.0 * lake)
}

/// Where the path is at `x`.
pub(crate) fn path(x: f32) -> f32 {
    let (z, wide) = river(x);
    z + wide
        + 88.0
        + 34.0 * (x / 118.0).sin()
        + 11.0 * (x / 41.0 + 2.0).sin()
        + 3.0 * (x / 13.0).sin()
}

/// The distance from a curve `z(x)`, good near it.
fn beside(x: f32, z: f32, curve: impl Fn(f32) -> f32) -> f32 {
    let own = curve(x);
    let slope = (curve(x + 1.0) - curve(x - 1.0)) / 2.0;
    (z - own).abs() / (1.0 + slope * slope).sqrt()
}

/// How high the ground is, without the map.
fn height(x: f32, z: f32, seed: u32) -> f32 {
    let warp = Vec2::new(
        rough(x / 700.0, z / 700.0, seed + 11, 2, None),
        rough(x / 700.0, z / 700.0, seed + 23, 2, None),
    ) * 120.0;
    let (wx, wz) = (x + warp.x, z + warp.y);
    let hill = rough(wx / 1100.0, wz / 1100.0, seed, 5, None) * 0.5 + 0.5;
    let ridge = 1.0 - rough(wx / 1500.0, wz / 1500.0, seed + 41, 5, None).abs() * 1.6;
    let small = rough(x / 46.0, z / 46.0, seed + 61, 3, None) * 1.7
        + rough(x / 9.0, z / 9.0, seed + 71, 2, None) * 0.22;
    let (middle, wide) = river(x);
    let far = (z - middle).abs();
    let banks = beside(x, z, |x| river(x).0);
    let open = smooth(wide + 20.0, wide + 950.0, far + warp.x * 0.4);
    let low = 2.6 + 5.0 * smooth(0.0, 260.0, far - wide) + small * 0.8;
    let high = 24.0 + 190.0 * hill * hill + 40.0 * ridge.max(0.0) * hill + small * 1.5;
    let away = x.hypot(z);
    let peaks = smooth(2300.0, 7500.0, away) * (ridge.max(0.0).powf(1.3) * 340.0 + 40.0);
    let dry = mix(low, high, open) + peaks;
    let bed = -2.8 - 2.5 * smooth(20.0, 80.0, wide);
    mix(bed, dry, smooth(wide * 0.55, wide + 16.0, banks.min(far)))
}

/// What is at a place of a height and a slope, the rise for each metre.
fn cover(x: f32, z: f32, high: f32, slope: f32, seed: u32) -> Cover {
    let (middle, wide) = river(x);
    let bank = beside(x, z, |x| river(x).0).min((z - middle).abs()) - wide;
    let clearing = rough(x / 260.0, z / 260.0, seed + 101, 3, None);
    let track = beside(x, z, path);
    let edge = rough(x / 6.0, z / 6.0, seed + 131, 2, None) * 0.6;
    let on_path = 1.0 - smooth(0.9, 2.3, track + edge);
    // The valley stays open around the water, and the wood is dense around the path.
    let near_path = 1.0 - smooth(30.0, 110.0, track);
    let dense = smooth(-0.22, -0.02, clearing + near_path * 0.16);
    let grows = smooth(0.9, 2.2, high - WATER)
        * smooth(6.0, 34.0, bank + edge * 20.0)
        * (1.0 - smooth(0.75, 1.15, slope))
        * (1.0 - smooth(430.0, 640.0, high + clearing * 90.0));
    // Old trees fell here and there, and the sun reaches the ground.
    let gap = smooth(0.12, 0.34, rough(x / 27.0, z / 27.0, seed + 191, 2, None)) * 0.8;
    // Ledges of stone run through steep slopes, along lines of about the same height.
    let ledge = rough(x / 34.0, high / 7.0 + z / 160.0, seed + 211, 3, None).abs();
    let ledge = (1.0 - smooth(0.02, 0.09, ledge)) * smooth(0.3, 0.5, slope) * 0.9;
    let rock = smooth(0.62, 1.0, slope + edge * 0.12)
        .max(ledge)
        .max(smooth(520.0, 760.0, high + edge * 60.0));
    let kind = rough(x / 420.0, z / 420.0, seed + 151, 2, None);
    Cover {
        wood: dense * grows * (1.0 - gap) * smooth(1.6, 3.6, track),
        wet: 1.0 - smooth(0.15, 1.5, high - WATER),
        path: on_path * smooth(0.4, 1.2, high),
        rock,
        needles: smooth(-0.34, 0.36, kind + (high - 70.0) / 260.0),
        lush: smooth(-0.5, 0.5, rough(x / 38.0, z / 38.0, seed + 171, 3, None)),
    }
}

impl Map {
    pub(crate) fn new(side: usize, step: f32, seed: u32) -> Map {
        let place = |at: usize| (at as f32 - side as f32 / 2.0) * step;
        let mut heights = Vec::with_capacity(side * side);
        for z in 0..side {
            heights.extend((0..side).map(|x| height(place(x), place(z), seed)));
        }
        let mut map = Map {
            side,
            step,
            heights,
            first: Vec::with_capacity(side * side),
            second: Vec::with_capacity(side * side),
        };
        let byte = |part: f32| (part.clamp(0.0, 1.0) * 255.0).round() as u8;
        for z in 0..side {
            for x in 0..side {
                let [sx, sz] = map.slope(x as i32, z as i32);
                let high = map.texel(x as i32, z as i32);
                let own = cover(place(x), place(z), high, sx.hypot(sz), seed);
                let (nx, nz) = normal([sx, sz]);
                map.first.push([nx, nz, own.wood, own.wet].map(byte));
                let second = [own.path, own.rock, own.needles, own.lush];
                map.second.push(second.map(byte));
            }
        }
        map
    }

    /// The height at a point of the map; beyond the edge that of the edge.
    fn texel(&self, x: i32, z: i32) -> f32 {
        let last = self.side as i32 - 1;
        let at = z.clamp(0, last) as usize * self.side + x.clamp(0, last) as usize;
        self.heights.get(at).copied().unwrap_or(0.0)
    }

    fn slope(&self, x: i32, z: i32) -> [f32; 2] {
        [
            (self.texel(x + 1, z) - self.texel(x - 1, z)) / (2.0 * self.step),
            (self.texel(x, z + 1) - self.texel(x, z - 1)) / (2.0 * self.step),
        ]
    }

    /// The point of the map below and before a place, and how far the place is from it.
    fn split(&self, x: f32, z: f32) -> (i32, i32, f32, f32) {
        let side = self.side as f32;
        // Far beyond the edge everything is as at the edge.
        let at = |n: f32| (n / self.step + side / 2.0).clamp(-2.0, side + 2.0);
        let (x, z) = (at(x), at(z));
        (x.floor() as i32, z.floor() as i32, x.fract(), z.fract())
    }

    /// How high the ground is, as the graphics card sees it.
    pub(crate) fn height(&self, x: f32, z: f32) -> f32 {
        let (ix, iz, fx, fz) = self.split(x, z);
        let top = mix(self.texel(ix, iz), self.texel(ix + 1, iz), fx);
        let low = mix(self.texel(ix, iz + 1), self.texel(ix + 1, iz + 1), fx);
        mix(top, low, fz)
    }

    /// What is at the nearest point of the map.
    pub(crate) fn cover(&self, x: f32, z: f32) -> Cover {
        let (ix, iz, fx, fz) = self.split(x, z);
        let last = self.side as i32 - 1;
        let near = |at: i32, part: f32| (at + i32::from(part > 0.5)).clamp(0, last) as usize;
        let at = near(iz, fz) * self.side + near(ix, fx);
        let part = |byte: u8| f32::from(byte) / 255.0;
        let [_, _, wood, wet] = self.first.get(at).copied().unwrap_or_default();
        let [path, rock, needles, lush] = self.second.get(at).copied().unwrap_or_default();
        Cover {
            wood: part(wood),
            wet: part(wet),
            path: part(path),
            rock: part(rock),
            needles: part(needles),
            lush: part(lush),
        }
    }
}

/// x and z of the direction that stands on a slope, moved from -1 to 1 to 0 to 1.
fn normal([sx, sz]: [f32; 2]) -> (f32, f32) {
    let up = Vec3::new(-sx, 1.0, -sz).normalize();
    (up.x * 0.5 + 0.5, up.z * 0.5 + 0.5)
}
