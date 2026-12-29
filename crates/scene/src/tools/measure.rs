//! Measuring between two places.

use glam::Vec3;

/// Two places and what lies between them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measurement {
    /// The first place.
    pub from: [f32; 3],
    /// The second place.
    pub to: [f32; 3],
}

impl Measurement {
    /// The straight distance.
    pub fn distance(self) -> f32 {
        Vec3::from(self.from).distance(Vec3::from(self.to))
    }

    /// The distances along x, y and z.
    pub fn along(self) -> [f32; 3] {
        (Vec3::from(self.to) - Vec3::from(self.from))
            .abs()
            .to_array()
    }
}

/// The places that people chose so far. A third place starts again.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Measuring {
    /// None yet.
    #[default]
    Empty,
    /// The first place.
    Started([f32; 3]),
    /// Both places.
    Done(Measurement),
}

impl Measuring {
    /// Takes one more place; gives the measurement when it is the second one.
    pub fn take(&mut self, place: [f32; 3]) -> Option<Measurement> {
        if let Measuring::Started(from) = *self {
            let done = Measurement { from, to: place };
            *self = Measuring::Done(done);
            return Some(done);
        }
        *self = Measuring::Started(place);
        None
    }

    /// The measurement, when both places are there.
    pub fn done(self) -> Option<Measurement> {
        match self {
            Measuring::Done(done) => Some(done),
            _ => None,
        }
    }

    /// The first place.
    pub(crate) fn from(self) -> Option<[f32; 3]> {
        match self {
            Measuring::Empty => None,
            Measuring::Started(from) => Some(from),
            Measuring::Done(done) => Some(done.from),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Measurement, Measuring};

    #[test]
    fn scl020_two_places_give_a_distance_and_a_third_starts_again() {
        let mut measuring = Measuring::default();
        assert_eq!(measuring.take([1.0, 0.0, 0.0]), None);
        let done = measuring.take([4.0, 4.0, 0.0]).unwrap();
        assert_eq!(done.distance(), 5.0);
        assert_eq!(done.along(), [3.0, 4.0, 0.0]);
        assert_eq!(measuring.done(), Some(done));
        assert_eq!(measuring.take([0.0; 3]), None);
        assert_eq!(measuring, Measuring::Started([0.0; 3]));
        let there = Measurement {
            from: [0.0; 3],
            to: [0.0; 3],
        };
        assert_eq!(there.distance(), 0.0);
    }
}
