//! Numbers that look like chance and are always the same for a seed.

/// Mixes three numbers into one that looks like chance.
pub(crate) fn hash(x: i32, y: i32, seed: u32) -> u32 {
    let mut n = (x as u32).wrapping_mul(0x9e37_79b1)
        ^ (y as u32).wrapping_mul(0x85eb_ca77)
        ^ seed.wrapping_mul(0xc2b2_ae3d);
    n = (n ^ (n >> 15)).wrapping_mul(0x2c1b_3c6d);
    n = (n ^ (n >> 12)).wrapping_mul(0x297a_2d39);
    n ^ (n >> 15)
}

/// A number from 0 up to 1.
pub(crate) fn unit(bits: u32) -> f32 {
    (bits >> 8) as f32 / 16_777_216.0
}

/// A row of numbers that look like chance.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Chance(u32);

impl Chance {
    pub(crate) fn new(seed: u32) -> Chance {
        Chance(hash(seed as i32, 77, 0x51ed))
    }

    /// From 0 up to 1.
    pub(crate) fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9e37_79b9);
        unit(hash(self.0 as i32, 0, 9))
    }

    /// From `low` up to `high`.
    pub(crate) fn within(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.next()
    }

    /// From `-far` to `far`.
    pub(crate) fn around(&mut self, far: f32) -> f32 {
        self.within(-far, far)
    }
}

/// From 0 at `low` to 1 at `high`, without corners.
pub(crate) fn smooth(low: f32, high: f32, at: f32) -> f32 {
    let t = ((at - low) / (high - low)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub(crate) fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Soft hills from -1 to 1 with one hill for each unit. With `wrap` they repeat after as many units.
pub(crate) fn hills(x: f32, y: f32, seed: u32, wrap: Option<i32>) -> f32 {
    let (fx, fy) = (x.floor(), y.floor());
    let (dx, dy) = (x - fx, y - fy);
    let (ix, iy) = (fx as i32, fy as i32);
    let slope = |ox: i32, oy: i32| {
        let (mut cx, mut cy) = (ix + ox, iy + oy);
        if let Some(wrap) = wrap {
            (cx, cy) = (cx.rem_euclid(wrap), cy.rem_euclid(wrap));
        }
        // Eight directions are enough and need no sine.
        let (gx, gy) = match hash(cx, cy, seed) >> 29 {
            0 => (1.0, 0.0),
            1 => (-1.0, 0.0),
            2 => (0.0, 1.0),
            3 => (0.0, -1.0),
            4 => (0.707, 0.707),
            5 => (-0.707, 0.707),
            6 => (0.707, -0.707),
            _ => (-0.707, -0.707),
        };
        gx * (dx - ox as f32) + gy * (dy - oy as f32)
    };
    let fade = |t: f32| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let (u, v) = (fade(dx), fade(dy));
    let top = mix(slope(0, 0), slope(1, 0), u);
    let low = mix(slope(0, 1), slope(1, 1), u);
    (mix(top, low, v) * 1.5).clamp(-1.0, 1.0)
}

/// Hills with smaller hills on them, from about -1 to 1.
pub(crate) fn rough(x: f32, y: f32, seed: u32, layers: u32, wrap: Option<i32>) -> f32 {
    let (mut sum, mut all, mut high, mut scale) = (0.0, 0.0, 1.0, 1);
    for layer in 0..layers {
        let fits = wrap.map(|wrap| wrap * scale);
        let by = scale as f32;
        // Shifted, so that the layers do not share their corners.
        let shift = if wrap.is_some() {
            0.0
        } else {
            layer as f32 * 17.37
        };
        sum += high * hills(x * by + shift, y * by - shift, seed + layer, fits);
        all += high;
        high *= 0.5;
        scale *= 2;
    }
    sum / all
}

/// The distance to the nearest and to the second nearest point of a loose grid that repeats after
/// `wrap` cells, and a number that belongs to the nearest.
pub(crate) fn cells(x: f32, y: f32, seed: u32, wrap: i32) -> (f32, f32, u32) {
    let (ix, iy) = (x.floor() as i32, y.floor() as i32);
    let (mut first, mut second, mut which) = (9.0_f32, 9.0_f32, 0);
    for step in 0..9 {
        let (cx, cy) = (ix + step % 3 - 1, iy + step / 3 - 1);
        let own = hash(cx.rem_euclid(wrap), cy.rem_euclid(wrap), seed);
        let px = cx as f32 + 0.1 + 0.8 * unit(own);
        let py = cy as f32 + 0.1 + 0.8 * unit(own.wrapping_mul(0x2545_f491));
        let far = (x - px).hypot(y - py);
        if far < first {
            (second, first, which) = (first, far, own);
        } else {
            second = second.min(far);
        }
    }
    (first, second, which)
}
