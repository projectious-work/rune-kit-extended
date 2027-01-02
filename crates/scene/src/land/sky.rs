//! The light of the sun and the sky, from how air scatters it.

use std::f32::consts::PI;

use glam::Vec3;

/// Places of the picture of the sky: around from the sun to the other side, and from below the
/// horizon up to above.
pub(crate) const WIDE: usize = 96;
pub(crate) const HIGH: usize = 64;

/// Metres.
const EARTH: f32 = 6_360_000.0;
const TOP: f32 = 6_420_000.0;
/// How much light a metre of air at the ground scatters, for red, green and blue.
const AIR: Vec3 = Vec3::new(5.8e-6, 13.5e-6, 33.1e-6);
/// What ozone takes away.
const OZONE: Vec3 = Vec3::new(0.65e-6, 1.88e-6, 0.085e-6);

/// What the sky looks like with the sun at one place.
#[derive(Clone, Debug)]
pub(crate) struct Sky {
    /// Light from each direction, as red, green, blue and nothing.
    pub(crate) picture: Vec<[f32; 4]>,
    /// The light of the sun on the ground.
    pub(crate) sun: Vec3,
    /// The light from all sides onto something that looks up.
    pub(crate) above: Vec3,
    /// The same for something that looks to the side.
    pub(crate) beside: Vec3,
}

/// How far a way goes until it leaves a ball around the middle of the earth.
fn leave(from: Vec3, way: Vec3, radius: f32) -> Option<f32> {
    let b = from.dot(way);
    let c = from.length_squared() - radius * radius;
    let inside = b * b - c;
    (inside > 0.0).then(|| -b + inside.sqrt())
}

/// How much air, dust and ozone is at a height, in parts of what is at the ground.
fn air(high: f32) -> Vec3 {
    Vec3::new(
        (-high / 8_000.0).exp(),
        (-high / 1_200.0).exp(),
        (1.0 - (high - 25_000.0).abs() / 15_000.0).max(0.0),
    )
}

fn taken(amount: Vec3, dust: f32) -> Vec3 {
    let all = AIR * amount.x + Vec3::splat(dust * 1.1) * amount.y + OZONE * amount.z;
    (-all).exp()
}

/// What of the sun gets to a place.
fn sunlight(at: Vec3, sun: Vec3, dust: f32) -> Vec3 {
    // The earth is in the way, softly.
    let level = at.length();
    let dip = at.dot(sun) / level + (1.0 - (EARTH / level).powi(2)).max(0.0).sqrt();
    let shows = super::noise::smooth(-0.02, 0.02, dip);
    if shows <= 0.0 {
        return Vec3::ZERO;
    }
    let far = leave(at, sun, TOP).unwrap_or(0.0);
    let steps = 10;
    let mut sum = Vec3::ZERO;
    for step in 0..steps {
        let t = ((step as f32 + 0.5) / steps as f32).powi(2);
        let part = (((step + 1) as f32).powi(2) - (step as f32).powi(2)) / (steps * steps) as f32;
        let high = (at + sun * far * t).length() - EARTH;
        sum += air(high.max(0.0)) * far * part;
    }
    taken(sum, dust) * shows
}

/// The light from a direction. `dust` is how much the haze scatters in each metre.
fn look(way: Vec3, sun: Vec3, dust: f32) -> Vec3 {
    let from = Vec3::new(0.0, EARTH + 200.0, 0.0);
    let ground = {
        let b = from.dot(way);
        let inside = b * b - (from.length_squared() - EARTH * EARTH);
        (inside > 0.0 && b < 0.0).then(|| -b - inside.sqrt())
    };
    let far = ground.or_else(|| leave(from, way, TOP)).unwrap_or(0.0);
    let steps = 24;
    let cosine = way.dot(sun);
    let air_phase = 3.0 / (16.0 * PI) * (1.0 + cosine * cosine);
    let g = 0.78_f32;
    let dust_phase = (1.0 - g * g) / (4.0 * PI * (1.0 + g * g - 2.0 * g * cosine).powf(1.5));
    let (mut sum, mut passed) = (Vec3::ZERO, Vec3::ZERO);
    for step in 0..steps {
        let edge = |step: usize| far * (step as f32 / steps as f32).powi(2);
        let (start, end) = (edge(step), edge(step + 1));
        let at = from + way * f32::midpoint(start, end);
        let here = air((at.length() - EARTH).max(0.0)) * (end - start);
        let left = taken(passed + here * 0.5, dust);
        let light = sunlight(at, sun, dust);
        let once = AIR * here.x * air_phase + Vec3::splat(dust * here.y * dust_phase);
        // Light that was scattered before comes from everywhere.
        let twice = (AIR * here.x + Vec3::splat(dust * here.y)) * 0.055;
        sum += left * (light * once + (light * 0.7 + light.length() * 0.14) * twice);
        passed += here;
    }
    if ground.is_some() {
        let light = sunlight(from, sun, dust) * sun.y.max(0.0) * 0.06;
        sum += taken(passed, dust) * light;
    }
    sum
}

/// The height of a row of the picture, as the sine: more rows are near the horizon.
fn row(at: usize) -> f32 {
    let v = (at as f32 + 0.5) / HIGH as f32 * 2.0 - 1.0;
    v * v.abs()
}

impl Sky {
    /// `haze` is 1 for usual air.
    pub(crate) fn new(sun: Vec3, haze: f32) -> Sky {
        let dust = 4.0e-6 * haze;
        let flat = Vec3::new(sun.x, 0.0, sun.z).normalize_or(Vec3::X);
        let side = flat.cross(Vec3::Y);
        const SUN: f32 = 20.0;
        let mut picture = Vec::with_capacity(WIDE * HIGH);
        let (mut above, mut beside, mut weight, mut level) = (Vec3::ZERO, Vec3::ZERO, 0.0, 0.0);
        for y in 0..HIGH {
            let up = row(y);
            let out = (1.0 - up * up).max(0.0).sqrt();
            for x in 0..WIDE {
                let angle = (x as f32 + 0.5) / WIDE as f32 * PI;
                let way = (flat * angle.cos() + side * angle.sin()) * out + Vec3::Y * up;
                let light = look(way, sun, dust) * SUN;
                picture.push([light.x, light.y, light.z, 0.0]);
                if up > 0.0 {
                    // The rows do not cover the same part of the sky.
                    let part = ((y as f32 + 1.0) / HIGH as f32 * 2.0 - 1.0).powi(2)
                        - (y as f32 / HIGH as f32 * 2.0 - 1.0).powi(2);
                    above += light * up * part;
                    beside += light * out * part;
                    weight += up * part;
                    level += out * part;
                }
            }
        }
        let place = Vec3::new(0.0, EARTH + 100.0, 0.0);
        Sky {
            picture,
            sun: sunlight(place, sun, dust) * SUN,
            above: above / weight.max(1e-6) * PI,
            beside: beside / level.max(1e-6) * PI * 0.5,
        }
    }
}

/// A number with 16 bits, as the graphics card wants it.
pub(crate) fn half(n: f32) -> u16 {
    let bits = n.clamp(0.0, 65000.0).to_bits();
    let power = (bits >> 23) as i32 - 127 + 15;
    if power <= 0 {
        return 0;
    }
    ((power as u32) << 10 | (bits >> 13 & 0x3ff)) as u16
}
