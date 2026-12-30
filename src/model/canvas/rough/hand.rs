//! Lines that waver as those of a hand do.

use super::path::{length, resampled};

/// The way in which the hand leaves its line once to each side, in points.
const WAVE: f32 = 110.0;
/// How far a line goes beyond its corner at most, as a multiple of how much it wavers.
const BEYOND: f32 = 1.6;
/// How far from a held end the hand wavers fully, in points.
const CALM: f32 = 24.0;
/// The room between two points of a wavering line, in points.
const STEP: f32 = 14.0;

/// What a line does where it begins and ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Ends {
    /// It misses its corner a little.
    Loose,
    /// It begins and ends exactly there.
    Held,
    /// It goes around and a little over its start.
    Around,
}

/// A hand. The same numbers give the same lines, and a line that grows keeps its waves.
#[derive(Clone, Copy, Debug)]
pub(super) struct Waver {
    pub(super) seed: u32,
    /// Which line of the element it is.
    pub(super) lane: u32,
    /// How far it leaves the way, in points.
    pub(super) far: f32,
    /// The most points that it adds to a line.
    pub(super) most: f32,
}

impl Waver {
    /// A number from -1 to 1 for each place.
    fn chance(&self, axis: u32, at: u32) -> f32 {
        // The last steps of SplitMix, which mix numbers that lie next to each other well.
        let mut mixed = u64::from(self.seed)
            ^ (u64::from(self.lane) << 34)
            ^ (u64::from(axis) << 32)
            ^ u64::from(at).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        (mixed >> 40) as f32 / 8_388_607.5 - 1.0
    }

    /// The same, but smooth between the places.
    fn wave(&self, axis: u32, at: f32) -> f32 {
        let whole = at.max(0.0) as u32;
        let share = at - whole as f32;
        let smooth = share * share * (3.0 - 2.0 * share);
        let (from, to) = (self.chance(axis, whole), self.chance(axis, whole + 1));
        from + (to - from) * smooth
    }

    /// The line that the hand draws along `points`.
    pub(super) fn along(&self, points: &[[f32; 2]], ends: Ends) -> Vec<[f32; 2]> {
        let long = length(points);
        if self.far == 0.0 || long == 0.0 {
            return points.to_vec();
        }
        let mut way = resampled(points, STEP.max(long / self.most));
        if ends == Ends::Around {
            over(&mut way, (0.04 * long).min(12.0));
        }
        let last = way.len() - 1;
        if ends == Ends::Loose {
            let far = self.far.min(long / 4.0);
            let beyond = |axis| self.chance(axis, u32::MAX) * BEYOND * 0.5 + BEYOND * 0.25;
            let start = stretched(way[0], way[1], beyond(2) * far);
            let end = stretched(way[last], way[last - 1], beyond(3) * far);
            (way[0], way[last]) = (start, end);
        }
        let mut at = 0.0;
        let mut before = way[0];
        for point in &mut way {
            at += (point[0] - before[0]).hypot(point[1] - before[1]);
            before = *point;
            let far = if ends == Ends::Held {
                self.far * (at.min(long - at) / CALM).clamp(0.0, 1.0)
            } else {
                self.far
            };
            point[0] += far * self.wave(0, at / WAVE);
            point[1] += far * self.wave(1, at / WAVE);
        }
        way
    }
}

/// `end` moved away from `from` by this much.
fn stretched(end: [f32; 2], from: [f32; 2], by: f32) -> [f32; 2] {
    let [dx, dy] = [end[0] - from[0], end[1] - from[1]];
    let share = by / dx.hypot(dy).max(f32::MIN_POSITIVE);
    // Towards the line, never past its next point.
    let share = share.max(-0.9);
    [end[0] + dx * share, end[1] + dy * share]
}

/// Goes on along a closed line for this long.
fn over(way: &mut Vec<[f32; 2]>, long: f32) {
    let mut rest = long;
    for at in 1..way.len() {
        let (a, b) = (way[at - 1], way[at]);
        let part = (b[0] - a[0]).hypot(b[1] - a[1]);
        if part >= rest {
            let share = rest / part;
            way.push([a[0] + (b[0] - a[0]) * share, a[1] + (b[1] - a[1]) * share]);
            return;
        }
        way.push(b);
        rest -= part;
    }
}
