//! The section plane.

use glam::Vec3;

use super::Axis;

/// A plane that cuts the scene open: what lies beyond it does not show and nobody can choose it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Section {
    /// The axis on which the plane stands.
    pub axis: Axis,
    /// Where the plane crosses the axis.
    pub at: f32,
    /// Whether the side towards the start of the axis is cut away instead of the one towards its end.
    pub turned: bool,
}

impl Section {
    /// The plane at `at` on an axis, which cuts away everything beyond.
    pub fn new(axis: Axis, at: f32) -> Section {
        Section {
            axis,
            at,
            turned: false,
        }
    }

    /// Direction and distance; what gives a sum above 0 is cut away.
    pub(crate) fn plane(self) -> [f32; 4] {
        let side = if self.turned { -1.0 } else { 1.0 };
        let direction = self.axis.direction() * side;
        [direction.x, direction.y, direction.z, -self.at * side]
    }

    /// Whether a place still shows.
    pub fn keeps(self, place: [f32; 3]) -> bool {
        let [x, y, z, w] = self.plane();
        Vec3::new(x, y, z).dot(Vec3::from(place)) + w <= 0.0
    }
}
