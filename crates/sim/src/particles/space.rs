//! What two and three dimensions have in common.

use crate::Random;

mod sealed {
    /// Only the two of this crate.
    pub trait Sealed {}
    impl Sealed for [f32; 2] {}
    impl Sealed for [f32; 3] {}
}

/// A place or a direction: `[f32; 2]` or `[f32; 3]`.
pub trait Space: sealed::Sealed + Copy + std::fmt::Debug + PartialEq + AsRef<[f32]> {
    /// Each number from that of two others.
    #[must_use]
    fn with(self, other: Self, both: impl FnMut(f32, f32) -> f32) -> Self;
    /// A direction of length 1 that differs from this one by at most the angle `spread`, all equally likely.
    #[must_use]
    fn near(self, spread: f32, random: &mut Random) -> Self;
    /// A place in the disc or ball of radius 1, all equally likely.
    fn within(random: &mut Random) -> Self;
}

/// A chance from -1 to 1.
fn both(random: &mut Random) -> f32 {
    random.range(-1.0, 1.0) as f32
}

impl Space for [f32; 2] {
    fn with(self, other: Self, mut both: impl FnMut(f32, f32) -> f32) -> Self {
        [both(self[0], other[0]), both(self[1], other[1])]
    }

    fn near(self, spread: f32, random: &mut Random) -> Self {
        let (sin, cos) = (spread * both(random)).sin_cos();
        [self[0] * cos - self[1] * sin, self[0] * sin + self[1] * cos]
    }

    fn within(random: &mut Random) -> Self {
        let (sin, cos) = (std::f32::consts::PI * both(random)).sin_cos();
        let far = random.unit().sqrt() as f32;
        [cos * far, sin * far]
    }
}

impl Space for [f32; 3] {
    fn with(self, other: Self, mut both: impl FnMut(f32, f32) -> f32) -> Self {
        [
            both(self[0], other[0]),
            both(self[1], other[1]),
            both(self[2], other[2]),
        ]
    }

    fn near(self, spread: f32, random: &mut Random) -> Self {
        // The height on a ball is equally likely everywhere.
        let high = 1.0 - random.unit() as f32 * (1.0 - spread.cos());
        let (sin, cos) = (std::f32::consts::PI * both(random)).sin_cos();
        let wide = (1.0 - high * high).max(0.0).sqrt();
        let [x, y, z] = self;
        // Two directions across this one, without a case in which they vanish (Duff and others, 2017).
        let sign = 1.0_f32.copysign(z);
        let a = -1.0 / (sign + z);
        let b = x * y * a;
        let first = [1.0 + sign * x * x * a, sign * b, -sign * x];
        let second = [b, sign + y * y * a, -y];
        let along = first.with(second, |p, q| (p * cos + q * sin) * wide);
        self.with(along, |own, side| own * high + side)
    }

    fn within(random: &mut Random) -> Self {
        let far = random.unit().cbrt() as f32;
        [0.0, 0.0, 1.0]
            .near(std::f32::consts::PI, random)
            .map(|n| n * far)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spk002_directions_stay_within_their_cone_and_fill_it() {
        let mut random = Random::new(4);
        for own in [[0.0, 0.0, 1.0], [0.0, 0.0, -1.0], [0.6, -0.8, 0.0]] {
            let mut widest = 0.0_f32;
            for _ in 0..2_000 {
                let near = own.near(0.5, &mut random);
                let long = near.iter().map(|n| n * n).sum::<f32>().sqrt();
                assert!((long - 1.0).abs() < 1.0e-4);
                let dot: f32 = near.iter().zip(own).map(|(a, b)| a * b).sum();
                widest = widest.max(dot.clamp(-1.0, 1.0).acos());
            }
            assert!((0.45..0.501).contains(&widest), "{widest}");
        }
        let flat = [1.0, 0.0];
        for _ in 0..500 {
            let [x, y] = flat.near(0.3, &mut random);
            assert!(y.atan2(x).abs() < 0.301);
            let [x, y, z] = <[f32; 3]>::within(&mut random);
            assert!(x * x + y * y + z * z < 1.001);
        }
    }
}
