//! The ways of the lines of a Feynman diagram, and the waves and coils along them.

use std::f32::consts::{PI, TAU};

type At = [f32; 2];

/// The length of one wave and half its height.
const WAVE: f32 = 12.0;
pub(super) const WAVE_HIGH: f32 = 3.5;
/// The length of one turn of a coil, half its height and half its width.
const TURN: f32 = 8.0;
pub(super) const COIL_HIGH: f32 = 4.5;
const COIL_WIDE: f32 = 3.6;
/// The most waves or turns of one line; on a longer one they are longer.
const MOST: f32 = 250.0;
/// The points of one wave or turn.
const SMOOTH: usize = 14;

/// A way through points, which knows how long it is.
#[derive(Clone, Debug)]
pub(super) struct Way {
    points: Vec<At>,
    /// The length up to each point.
    far: Vec<f32>,
}

impl Way {
    fn of(points: Vec<At>) -> Way {
        let mut far = vec![0.0];
        let mut long = 0.0;
        for p in points.windows(2) {
            long += (p[1][0] - p[0][0]).hypot(p[1][1] - p[0][1]);
            far.push(long);
        }
        Way { points, far }
    }

    /// Part of a circle that begins in a direction and turns by an angle, clockwise for a positive
    /// one, because y grows downwards.
    fn turning(from: At, heading: f32, turn: f32, long: f32) -> Way {
        let count = ((long / 3.0).ceil() as usize).clamp(12, 200);
        let radius = long / turn;
        let point = |step: usize| {
            let now = heading + turn * step as f32 / count as f32;
            [
                from[0] + radius * (now.sin() - heading.sin()),
                from[1] - radius * (now.cos() - heading.cos()),
            ]
        };
        Way::of((0..=count).map(point).collect())
    }

    /// From one point to another, which leaves the straight way by so many degrees to its left.
    pub(super) fn between(from: At, to: At, degrees: f32) -> Way {
        let [dx, dy] = [to[0] - from[0], to[1] - from[1]];
        let turn = degrees.clamp(-150.0, 150.0).to_radians();
        if turn.abs() < 0.01 {
            return Way::of(vec![from, to]);
        }
        let long = dx.hypot(dy) * turn / turn.sin();
        Way::turning(from, dy.atan2(dx) - turn, 2.0 * turn, long)
    }

    /// A circle that begins and ends at a point and lies in a direction from it.
    pub(super) fn around(from: At, toward: f32, radius: f32) -> Way {
        Way::turning(from, toward - PI / 2.0, TAU, TAU * radius)
    }

    /// The same without so much at its start and its end.
    pub(super) fn cut(&self, start: f32, end: f32) -> Way {
        if start <= 0.0 && end <= 0.0 {
            return self.clone();
        }
        let last = self.long() - end;
        if last <= start {
            return self.clone();
        }
        let between = self.points.iter().zip(&self.far);
        let between = between.filter(|(_, far)| **far > start && **far < last);
        let mut points = vec![self.at(start).0];
        points.extend(between.map(|(p, _)| *p));
        points.push(self.at(last).0);
        Way::of(points)
    }

    pub(super) fn points(&self) -> &[At] {
        &self.points
    }

    pub(super) fn long(&self) -> f32 {
        self.far.last().copied().unwrap_or_default()
    }

    /// The point after a length, and the direction there.
    pub(super) fn at(&self, far: f32) -> (At, At) {
        let last = self.points.len().saturating_sub(2);
        let n = self.far.partition_point(|f| *f <= far);
        let n = n.saturating_sub(1).min(last);
        let (Some(a), Some(b)) = (self.points.get(n), self.points.get(n + 1)) else {
            return (self.points.first().copied().unwrap_or_default(), [1.0, 0.0]);
        };
        let long = self.far[n + 1] - self.far[n];
        if long <= f32::EPSILON {
            return (*a, [1.0, 0.0]);
        }
        let way = [(b[0] - a[0]) / long, (b[1] - a[1]) / long];
        let on = far - self.far[n];
        ([a[0] + way[0] * on, a[1] + way[1] * on], way)
    }

    /// The point beside the way, to its left for a positive distance.
    pub(super) fn beside(&self, far: f32, left: f32) -> At {
        let ([x, y], [dx, dy]) = self.at(far);
        [x + dy * left, y - dx * left]
    }

    /// The part from one share of its length to another, beside it.
    pub(super) fn along(&self, [from, to]: [f32; 2], left: f32) -> Vec<At> {
        const PIECES: usize = 24;
        let share = |step: usize| from + (to - from) * step as f32 / PIECES as f32;
        let at = |step| self.beside(share(step) * self.long(), left);
        (0..=PIECES).map(at).collect()
    }

    /// Whole waves along the way, `aside` of it. They run flat below an arrow in the middle that is
    /// this long.
    pub(super) fn wave(&self, aside: f32, arrow: f32) -> Vec<At> {
        let count = (self.long() / WAVE).round().clamp(1.0, MOST);
        let steps = count as usize * SMOOTH;
        let at = |step: usize| {
            let share = step as f32 / steps as f32;
            let from_middle = (share - 0.5).abs() * self.long() - arrow / 2.0;
            let flat = if arrow > 0.0 {
                (from_middle / (WAVE / 4.0)).clamp(0.0, 1.0)
            } else {
                1.0
            };
            let high = (share * count * TAU).sin() * WAVE_HIGH * flat;
            self.beside(share * self.long(), high + aside)
        };
        (0..=steps).map(at).collect()
    }

    /// A coil along the way that begins and ends on it.
    pub(super) fn coil(&self) -> Vec<At> {
        let long = self.long();
        let count = ((long - 2.0 * COIL_WIDE) / TURN).round();
        let count = count.clamp(1.0, MOST);
        let steps = count as usize * SMOOTH * 2;
        let at = |step: usize| {
            let share = step as f32 / steps as f32;
            let turned = share * count * TAU;
            // It starts at the lower side, where the pen runs forward. Within half a turn at each
            // end the coil moves from the way to around it.
            let end = (turned.min(count * TAU - turned) / PI).min(1.0);
            let ease = end * end * (3.0 - 2.0 * end);
            let wide = COIL_WIDE * turned.sin();
            let high = COIL_HIGH * (1.0 - ease - turned.cos());
            self.beside((share * long + wide).clamp(0.0, long), high)
        };
        (0..=steps).map(at).collect()
    }
}
