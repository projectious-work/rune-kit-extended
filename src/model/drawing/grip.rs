//! How a part of a drawing goes when the user drags it (`edit-beside`, `drag-parts`).

use std::ops::Range;
use std::sync::Arc;

use crate::model::base::Id;

/// How a part goes when the user drags it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Grip {
    /// Steps of the same size everywhere.
    Even {
        /// How many points one unit of its place has across and down.
        unit: [f32; 2],
        /// The part of a unit in which it moves to the side, and up and down.
        step: [f32; 2],
    },
    /// Columns and rows that stand at these places.
    Lines {
        /// Its own column and row.
        from: [f32; 2],
        lines: Arc<[Lane; 2]>,
    },
    /// Onto one of these parts, without those that these ranges hold.
    Onto(Arc<[Id]>, Vec<Range<usize>>),
}

/// Where the columns or the rows of a drawing stand, for [`Sketch::movable_between`].
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Lane {
    /// The place of the line with the number `first`, and of each one after it; at least one.
    pub(crate) at: Vec<f32>,
    pub(crate) first: f32,
    /// How far the lines beyond those stand apart; above 0.
    pub(crate) gap: f32,
    /// The part of the way between two lines in which a part moves; above 0.
    pub(crate) step: f32,
    /// The lowest and the highest number that a part can have.
    pub(crate) range: [f32; 2],
}

impl Lane {
    /// The place of a number, also of one between two lines or beyond them.
    fn place(&self, number: f32) -> f32 {
        let (Some(begin), Some(end)) = (self.at.first(), self.at.last()) else {
            return 0.0;
        };
        let n = number - self.first;
        let last = self.at.len() as f32 - 1.0;
        if n <= 0.0 {
            return begin + n * self.gap;
        }
        if n >= last {
            return end + (n - last) * self.gap;
        }
        let (low, share) = (n.floor(), n.fract());
        let [a, b] = [low as usize, low as usize + 1].map(|at| self.at[at]);
        a + (b - a) * share
    }

    /// The number of a place, in steps and within the range.
    fn number(&self, place: f32) -> f32 {
        let (Some(begin), Some(end)) = (self.at.first(), self.at.last()) else {
            return self.first;
        };
        let last = self.at.len() as f32 - 1.0;
        let n = if place <= *begin {
            (place - begin) / self.gap
        } else if place >= *end {
            last + (place - end) / self.gap
        } else {
            let after = self.at.partition_point(|at| *at <= place);
            let [a, b] = [after - 1, after].map(|at| self.at[at]);
            (after - 1) as f32 + (place - a) / (b - a)
        };
        let steps = ((n + self.first) / self.step).round() * self.step;
        steps.clamp(self.range[0], self.range[1])
    }
}

impl Grip {
    /// How far it goes in units of its place for a way in points of the drawing.
    pub(crate) fn units(&self, way: [f32; 2]) -> [f32; 2] {
        match self {
            Grip::Even { unit, step } => {
                [0, 1].map(|i| (way[i] / unit[i] / step[i]).round() * step[i])
            }
            Grip::Lines { from, lines } => [0, 1].map(|i| {
                let lane = &lines[i];
                // Nothing of a step for a way of less than half of one, wherever it stands.
                let to = lane.number(lane.place(from[i]) + way[i]);
                let least = lane.place(from[i] + lane.step) - lane.place(from[i]);
                let most = lane.place(from[i]) - lane.place(from[i] - lane.step);
                let little = -most / 2.0 < way[i] && way[i] < least / 2.0;
                if little { 0.0 } else { to - from[i] }
            }),
            // Every place is good until it lands.
            Grip::Onto(..) => way,
        }
    }

    /// The way in points for one in units.
    pub(crate) fn points(&self, by: [f32; 2]) -> [f32; 2] {
        match self {
            Grip::Even { unit, .. } => [0, 1].map(|i| by[i] * unit[i]),
            Grip::Lines { from, lines } => {
                [0, 1].map(|i| lines[i].place(from[i] + by[i]) - lines[i].place(from[i]))
            }
            Grip::Onto(..) => by,
        }
    }

    /// The parts that it can go onto.
    pub(crate) fn targets(&self) -> impl Iterator<Item = &Id> {
        let (all, but) = match self {
            Grip::Onto(all, but) => (all.as_ref(), but.as_slice()),
            _ => (&[][..], &[][..]),
        };
        let left = move |at: &usize| !but.iter().any(|range| range.contains(at));
        (0..all.len()).filter(left).map(|at| &all[at])
    }

    /// The parts that it can go onto, with those that are left out, such as the one to which it belongs.
    pub(crate) fn around(&self) -> &[Id] {
        match self {
            Grip::Onto(all, _) => all,
            _ => &[],
        }
    }

    /// One step in a direction, in units. The edge of what is allowed holds it.
    pub(crate) fn step(&self, way: [f32; 2]) -> [f32; 2] {
        match self {
            Grip::Even { step, .. } => [0, 1].map(|i| way[i] * step[i]),
            Grip::Lines { from, lines } => [0, 1].map(|i| {
                let [low, high] = lines[i].range;
                let to = from[i] + way[i] * lines[i].step;
                if way[i] == 0.0 {
                    0.0
                } else {
                    to.clamp(low, high) - from[i]
                }
            }),
            Grip::Onto(..) => [0.0; 2],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines() -> Grip {
        let lane = |at: &[f32], step| Lane {
            at: at.to_vec(),
            first: 0.0,
            gap: 50.0,
            step,
            range: [0.0, 9.0],
        };
        let lines = Arc::new([lane(&[0.0, 100.0, 140.0], 0.5), lane(&[7.0], 1.0)]);
        let from = [1.0, 0.0];
        Grip::Lines { from, lines }
    }

    #[test]
    fn a_part_goes_to_the_nearest_column() {
        let grip = lines();
        for (way, by) in [
            ([0.0, 0.0], [0.0, 0.0]),
            ([9.0, 24.0], [0.0, 0.0]),
            ([22.0, 26.0], [0.5, 1.0]),
            ([41.0, 0.0], [1.0, 0.0]),
            ([88.0, 0.0], [2.0, 0.0]),
            ([-60.0, 0.0], [-0.5, 0.0]),
            // Not beyond the first one.
            ([-500.0, -500.0], [-1.0, 0.0]),
        ] {
            assert_eq!(grip.units(way), by, "{way:?}");
        }
        assert_eq!(grip.points([2.0, 1.0]), [90.0, 50.0]);
        assert_eq!(grip.points([-0.5, 0.0]), [-50.0, 0.0]);
        assert_eq!(grip.step([-1.0, 0.0]), [-0.5, 0.0]);
        assert_eq!(grip.step([0.0, -1.0]), [0.0, 0.0]);
    }

    #[test]
    fn even_steps_go_everywhere() {
        let grip = Grip::Even {
            unit: [100.0, 50.0],
            step: [0.25; 2],
        };
        assert_eq!(grip.units([60.0, -26.0]), [0.5, -0.5]);
        assert_eq!(grip.points([0.5, -0.5]), [50.0, -25.0]);
        assert_eq!(grip.step([0.0, 1.0]), [0.0, 0.25]);
    }

    #[test]
    fn a_part_lands_on_all_but_some() {
        let all: Arc<[Id]> = ["a", "b", "c", "d"].map(Id::new).into();
        let grip = Grip::Onto(all, vec![0..1, 2..3]);
        let names: Vec<_> = grip.targets().map(Id::as_str).collect();
        assert_eq!(names, ["b", "d"]);
        assert_eq!(lines().targets().count(), 0);
    }
}
