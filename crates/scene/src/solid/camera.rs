//! The camera around a 3D scene.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use glam::camera::rh::proj::directx::{orthographic, perspective_infinite_reverse};
use glam::{Mat4, Vec3, Vec4Swizzles};

/// How the camera draws distance.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Lens {
    /// What is farther away is smaller. The angle in radians is what the view shows from its lower
    /// to its upper edge.
    Perspective(f32),
    /// Sizes stay the same at every distance, as in a technical drawing.
    Parallel,
}

/// A side from which to look.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    /// From the front, against z.
    Front,
    /// From the right, against x.
    Right,
    /// From above.
    Top,
    /// From a corner above.
    Corner,
}

/// A straight way through the scene.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ray {
    /// Where it starts.
    pub from: [f32; 3],
    /// Its direction with the length 1.
    pub along: [f32; 3],
}

/// A camera that turns around a place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera3 {
    /// The place that it looks at.
    pub target: [f32; 3],
    /// Its turn around y in radians; 0 looks from the front.
    pub around: f32,
    /// Its height as an angle in radians; 0 is level with the target, a quarter turn above it.
    pub up: f32,
    /// How far it is from the target.
    pub distance: f32,
    /// How it draws distance.
    pub lens: Lens,
    /// How far it leans to the right, in radians; 0 is upright.
    pub lean: f32,
}

impl Default for Camera3 {
    fn default() -> Camera3 {
        Camera3 {
            target: [0.0; 3],
            around: PI / 5.0,
            up: PI / 6.0,
            distance: 10.0,
            lens: Lens::Perspective(0.7),
            lean: 0.0,
        }
    }
}

impl Camera3 {
    /// The smallest distance.
    pub const MIN: f32 = 1e-3;
    /// The largest distance.
    pub const MAX: f32 = 1e6;

    /// The angle that decides how much a view shows at the distance of the target.
    fn angle(&self) -> f32 {
        match self.lens {
            Lens::Perspective(angle) if angle.is_finite() => angle.clamp(0.05, 2.5),
            _ => 0.7,
        }
    }

    /// From the target to the camera with the length 1.
    fn back(&self) -> Vec3 {
        let (up_sin, up_cos) = self.up.sin_cos();
        let (sin, cos) = self.around.sin_cos();
        Vec3::new(up_cos * sin, up_sin, up_cos * cos)
    }

    /// Right, up and back of the view in the scene.
    pub(crate) fn axes(&self) -> [Vec3; 3] {
        let back = self.back();
        let (sin, cos) = self.around.sin_cos();
        let right = Vec3::new(cos, 0.0, -sin);
        let up = back.cross(right);
        if self.lean == 0.0 || !self.lean.is_finite() {
            return [right, up, back];
        }
        let (sin, cos) = self.lean.sin_cos();
        [right * cos - up * sin, up * cos + right * sin, back]
    }

    /// A camera at a place that looks at another one. The distance between both counts for
    /// turning around it. Nothing if the two are the same.
    pub fn between(place: [f32; 3], target: [f32; 3]) -> Option<Camera3> {
        let back = Vec3::from(place) - Vec3::from(target);
        let distance = back.length();
        let back = back / distance;
        let camera = Camera3 {
            target,
            around: if back.x.hypot(back.z) > 1e-6 {
                back.x.atan2(back.z).rem_euclid(TAU)
            } else {
                0.0
            },
            up: back.y.clamp(-1.0, 1.0).asin(),
            distance,
            ..Camera3::default()
        };
        (distance >= Camera3::MIN && camera.is_usable()).then_some(camera)
    }

    /// Where the camera looks, with the length 1.
    pub fn ahead(&self) -> [f32; 3] {
        (-self.back()).to_array()
    }

    /// Whether its numbers are finite and not too large.
    pub(crate) fn is_usable(&self) -> bool {
        let numbers = [self.around, self.up, self.distance, self.lean];
        let place = self.place();
        let all = self.target.iter().chain(&numbers).chain(&place);
        let mut all = all.map(|n| n.abs());
        all.all(|n| n <= crate::MAX_NUMBER)
    }

    /// Takes a change if the camera is usable with it.
    fn take(&mut self, next: Camera3) {
        if next.is_usable() {
            *self = next;
        }
    }

    /// Looks around from where the camera is, by angles in radians: to the left and up.
    pub fn turn_head(&mut self, around: f32, up: f32) {
        let mut next = *self;
        next.orbit(around, -up);
        let moved = Vec3::from(self.place()) - Vec3::from(next.place());
        next.target = (Vec3::from(next.target) + moved).to_array();
        self.take(next);
    }

    /// Goes by units of the scene to the right, up and ahead, as the camera sees it.
    pub fn go(&mut self, [right, up, ahead]: [f32; 3]) {
        let [x, y, back] = self.axes();
        self.go_by(x * right + y * up - back * ahead);
    }

    /// Goes by a way in the scene.
    pub(super) fn go_by(&mut self, way: Vec3) {
        let target = (Vec3::from(self.target) + way).to_array();
        self.take(Camera3 { target, ..*self });
    }

    /// Where the camera is.
    pub fn place(&self) -> [f32; 3] {
        (Vec3::from(self.target) + self.back() * self.distance).to_array()
    }

    /// Units of the scene for one point of the view at the distance of the target.
    pub fn unit(&self, size: [f32; 2]) -> f32 {
        2.0 * self.distance * (self.angle() / 2.0).tan() / size[1].max(1.0)
    }

    /// From the scene to the clip space of the GPU for a view of `size` points.
    pub(crate) fn matrix(&self, size: [f32; 2]) -> Mat4 {
        let [right, up, back] = self.axes();
        let eye = Vec3::from(self.place());
        let view = Mat4::from_cols(
            right.extend(0.0),
            up.extend(0.0),
            back.extend(0.0),
            eye.extend(1.0),
        )
        .inverse();
        let aspect = size[0].max(1.0) / size[1].max(1.0);
        // Depth falls from 1 near to 0 far, which keeps its precision over long distances.
        let project = match self.lens {
            Lens::Perspective(_) => perspective_infinite_reverse(self.angle(), aspect, self.near()),
            Lens::Parallel => {
                let high = self.unit(size) * size[1].max(1.0) / 2.0;
                let reach = self.distance * 100.0;
                let wide = high * aspect;
                orthographic(-wide, wide, -high, high, reach, -reach)
            }
        };
        project * view
    }

    /// The distance before the camera from which on something shows.
    pub(crate) fn near(&self) -> f32 {
        self.distance * 0.01
    }

    /// Where a place of the scene is in a view of `size` points; `None` behind the camera.
    pub fn to_view(&self, place: [f32; 3], size: [f32; 2]) -> Option<[f32; 2]> {
        let clip = self.matrix(size) * Vec3::from(place).extend(1.0);
        let least = match self.lens {
            Lens::Perspective(_) => self.near(),
            Lens::Parallel => 0.0,
        };
        let [x, y] = (clip.xy() / clip.w).to_array();
        let point = [(x + 1.0) / 2.0 * size[0], (1.0 - y) / 2.0 * size[1]];
        (clip.w > least && point.iter().all(|n| n.is_finite())).then_some(point)
    }

    /// The way through the scene under a point of a view of `size` points.
    pub fn ray(&self, [x, y]: [f32; 2], size: [f32; 2]) -> Ray {
        let [right, up, back] = self.axes();
        let unit = self.unit(size);
        let at = right * ((x - size[0] / 2.0) * unit) - up * ((y - size[1] / 2.0) * unit);
        let place = Vec3::from(self.place());
        let (from, along) = match self.lens {
            Lens::Perspective(_) => (place, (at - back * self.distance).normalize_or(-back)),
            Lens::Parallel => (place + at + back * (self.distance * 50.0), -back),
        };
        Ray {
            from: from.to_array(),
            along: along.to_array(),
        }
    }

    /// Turns around the target by angles in radians.
    pub fn orbit(&mut self, around: f32, up: f32) {
        if around.is_finite() && up.is_finite() {
            self.around = (self.around + around).rem_euclid(TAU);
            self.up = (self.up + up).clamp(-FRAC_PI_2, FRAC_PI_2);
        }
    }

    /// Moves the look over the scene by points of a view of `size` points.
    pub fn pan(&mut self, [x, y]: [f32; 2], size: [f32; 2]) {
        let [right, up, _] = self.axes();
        let target = Vec3::from(self.target) + (right * x - up * y) * self.unit(size);
        if target.abs().max_element() <= crate::MAX_NUMBER {
            self.target = target.to_array();
        }
    }

    /// Goes closer by a factor above 1 and away by one below 1.
    pub fn zoom(&mut self, factor: f32) {
        let distance = self.distance / factor;
        if distance.is_finite() && distance > 0.0 {
            self.distance = distance.clamp(Camera3::MIN, Camera3::MAX);
        }
    }

    /// Looks from a side, at the same place and distance.
    pub fn look(&mut self, from: Direction) {
        (self.around, self.up) = match from {
            Direction::Front => (0.0, 0.0),
            Direction::Right => (FRAC_PI_2, 0.0),
            Direction::Top => (0.0, FRAC_PI_2),
            Direction::Corner => (PI / 5.0, PI / 6.0),
        };
    }

    /// Goes to the distance at which the box from `low` to `high` fills a view of `size` points,
    /// with `margin` points around it.
    pub fn fit(&mut self, [low, high]: [[f32; 3]; 2], size: [f32; 2], margin: f32) {
        let middle = (Vec3::from(low) + Vec3::from(high)) / 2.0;
        let half = Vec3::from(high) - middle;
        let [right, up, back] = self.axes();
        let tangent = (self.angle() / 2.0).tan();
        let size = size.map(|n| if n.is_finite() { n.max(1.0) } else { 1.0 });
        let margin = if margin.is_finite() {
            margin.max(0.0)
        } else {
            0.0
        };
        let room = |points: f32| ((points - 2.0 * margin) / points).max(0.1);
        let aspect = size[0] / size[1];
        // How far beside the middle the view shows for each unit away.
        let shows = [tangent * aspect * room(size[0]), tangent * room(size[1])];
        let corners = [-1.0, 1.0].map(|x| [-1.0, 1.0].map(|y| [-1.0, 1.0].map(|z| [x, y, z])));
        // The distance that shows every corner, and the place beside the middle to look at.
        let along = |axis: Vec3, shows: f32| {
            let mut most = [f32::NEG_INFINITY; 2];
            for corner in corners.as_flattened().as_flattened() {
                let corner = half * Vec3::from(*corner);
                let near = match self.lens {
                    Lens::Perspective(_) => shows * corner.dot(back),
                    Lens::Parallel => 0.0,
                };
                let beside = corner.dot(axis);
                most = [most[0].max(near + beside), most[1].max(near - beside)];
            }
            let [more, less] = most;
            ((more + less) / 2.0 / shows, (more - less) / 2.0)
        };
        let ((wide, x), (high, y)) = (along(right, shows[0]), along(up, shows[1]));
        self.target = (middle + right * x + up * y).to_array();
        self.distance = wide.max(high).clamp(Camera3::MIN, Camera3::MAX);
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec3;

    use super::{Camera3, Direction, Lens};

    const SIZE: [f32; 2] = [640.0, 400.0];

    #[test]
    fn scv021_a_ray_goes_through_the_place_that_the_view_shows() {
        for lens in [Lens::Perspective(0.7), Lens::Parallel] {
            for from in [Direction::Front, Direction::Top, Direction::Corner] {
                let mut camera = Camera3 {
                    lens,
                    ..Camera3::default()
                };
                camera.look(from);
                let place = [1.0, 0.7, -1.3];
                let point = camera.to_view(place, SIZE).unwrap();
                let ray = camera.ray(point, SIZE);
                let to = Vec3::from(place) - Vec3::from(ray.from);
                let beside = to.cross(Vec3::from(ray.along)).length();
                assert!(beside < 2e-2, "{lens:?} {from:?}: {beside}");
                assert!(to.dot(Vec3::from(ray.along)) > 0.0);
            }
        }
    }

    #[test]
    fn scv021_fitting_shows_the_whole_box() {
        let bounds = [[-3.0, 0.0, -8.0], [5.0, 2.0, 1.0]];
        for lens in [Lens::Perspective(0.7), Lens::Parallel] {
            for size in [SIZE, [390.0, 700.0]] {
                let mut camera = Camera3 {
                    lens,
                    ..Camera3::default()
                };
                camera.fit(bounds, size, 20.0);
                for i in 0..8_usize {
                    let corner = std::array::from_fn(|axis| bounds[(i >> axis) & 1][axis]);
                    let [x, y] = camera.to_view(corner, size).unwrap();
                    assert!((0.0..=size[0]).contains(&x), "{lens:?} {size:?} {x}");
                    assert!((0.0..=size[1]).contains(&y), "{lens:?} {size:?} {y}");
                }
            }
        }
    }

    #[test]
    fn scv021_a_place_behind_the_camera_has_no_point() {
        let mut camera = Camera3::default();
        camera.look(Direction::Front);
        assert!(camera.to_view([0.0, 0.0, 5.0], SIZE).is_some());
        assert_eq!(camera.to_view([0.0, 0.0, 20.0], SIZE), None);
        camera.zoom(f32::NAN);
        camera.zoom(0.0);
        camera.orbit(f32::INFINITY, 0.0);
        assert_eq!(camera.distance, 10.0);
        camera.pan([10.0, 0.0], SIZE);
        assert!(camera.target[0] > 0.0);
    }
}
