//! Moving an object along one axis with a handle.

use glam::Vec3;

use crate::solid::{Camera3, Ray};

/// An axis of the scene.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    /// To the right.
    X,
    /// Up.
    Y,
    /// To the viewer.
    Z,
}

impl Axis {
    /// All three.
    pub const ALL: [Axis; 3] = [Axis::X, Axis::Y, Axis::Z];

    pub(crate) fn direction(self) -> Vec3 {
        match self {
            Axis::X => Vec3::X,
            Axis::Y => Vec3::Y,
            Axis::Z => Vec3::Z,
        }
    }

    /// Where it is in an array of three numbers.
    pub fn index(self) -> usize {
        match self {
            Axis::X => 0,
            Axis::Y => 1,
            Axis::Z => 2,
        }
    }

    /// Its letter.
    pub fn letter(self) -> &'static str {
        match self {
            Axis::X => "x",
            Axis::Y => "y",
            Axis::Z => "z",
        }
    }

    /// The place on this axis through `origin` that is nearest to a ray; `None` when the ray runs
    /// almost along the axis.
    pub(crate) fn nearest(self, origin: [f32; 3], ray: Ray) -> Option<f32> {
        let (axis, along) = (self.direction(), Vec3::from(ray.along));
        let between = Vec3::from(ray.from) - Vec3::from(origin);
        let slant = axis.dot(along);
        let open = 1.0 - slant * slant;
        if open < 0.01 {
            return None;
        }
        Some((axis.dot(between) - slant * along.dot(between)) / open)
    }
}

/// The arrows at an object: where they start and end.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Handles {
    /// Where they start.
    pub(crate) from: [f32; 3],
    /// How long they are, in units of the scene.
    pub(crate) length: f32,
}

/// The arrows at `at`, `points` long on the screen at the distance of the target.
pub(crate) fn handles(at: [f32; 3], points: f32, camera: &Camera3, size: [f32; 2]) -> Handles {
    let far = Vec3::from(at).distance(Vec3::from(camera.place()));
    let near = match camera.lens {
        crate::solid::Lens::Perspective(_) => far / camera.distance,
        crate::solid::Lens::Parallel => 1.0,
    };
    Handles {
        from: at,
        length: camera.unit(size) * points * near,
    }
}

impl Handles {
    /// The end of the arrow along an axis.
    pub(crate) fn end(self, axis: Axis) -> [f32; 3] {
        (Vec3::from(self.from) + axis.direction() * self.length).to_array()
    }

    /// The arrow within `slack` points of a point of the view, whose outer two thirds count.
    pub(crate) fn pick(
        self,
        point: [f32; 2],
        slack: f32,
        camera: &Camera3,
        size: [f32; 2],
    ) -> Option<Axis> {
        let near = |axis: Axis| {
            let end = self.end(axis);
            let start = Vec3::from(self.from).lerp(Vec3::from(end), 0.33).to_array();
            let (a, b) = (camera.to_view(start, size)?, camera.to_view(end, size)?);
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let long = dx * dx + dy * dy;
            let t = ((point[0] - a[0]) * dx + (point[1] - a[1]) * dy) / long.max(1e-3);
            let t = t.clamp(0.0, 1.0);
            let away = (point[0] - a[0] - t * dx).hypot(point[1] - a[1] - t * dy);
            (away <= slack).then_some((away, axis))
        };
        let hits = Axis::ALL.into_iter().filter_map(near);
        hits.min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, axis)| axis)
    }
}

#[cfg(test)]
mod tests {
    use super::{Axis, handles};
    use crate::solid::{Camera3, Direction};

    const SIZE: [f32; 2] = [600.0, 400.0];

    #[test]
    fn scl001_a_handle_is_found_and_follows_the_pointer_along_its_axis() {
        let camera = Camera3::default();
        let at = [1.0, 0.5, 0.0];
        let handles = handles(at, 80.0, &camera, SIZE);
        for axis in Axis::ALL {
            let end = camera.to_view(handles.end(axis), SIZE).unwrap();
            assert_eq!(handles.pick(end, 10.0, &camera, SIZE), Some(axis));
            let place = axis.nearest(at, camera.ray(end, SIZE)).unwrap();
            assert!((place - handles.length).abs() < 0.02, "{axis:?} {place}");
        }
        assert_eq!(handles.pick([5.0, 5.0], 10.0, &camera, SIZE), None);
    }

    #[test]
    fn scl001_an_axis_that_points_at_the_viewer_does_not_move() {
        let mut camera = Camera3::default();
        camera.look(Direction::Front);
        let ray = camera.ray([300.0, 200.0], SIZE);
        assert_eq!(Axis::Z.nearest([0.0; 3], ray), None);
        assert!(Axis::X.nearest([0.0; 3], ray).is_some());
    }
}
