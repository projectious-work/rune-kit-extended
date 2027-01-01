//! Helpers of a host that moves the camera itself.

use glam::Vec3;

use super::Camera3;

/// Flies or walks with a camera: it takes up speed and slows down softly.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flight {
    /// Units for each second at full speed.
    pub speed: f32,
    /// Seconds until most of a change of speed is done; 0 changes it at once.
    pub soft: f32,
    /// Whether it stays at its height and goes along the floor, as on foot.
    pub level: bool,
    velocity: Vec3,
}

impl Flight {
    /// A flight with a speed in units for each second.
    pub fn new(speed: f32) -> Flight {
        Flight {
            speed,
            soft: 0.12,
            level: false,
            velocity: Vec3::ZERO,
        }
    }

    /// Goes at a height that stays the same.
    pub fn level(mut self) -> Flight {
        self.level = true;
        self
    }

    /// Whether the camera still moves.
    pub fn is_moving(&self) -> bool {
        self.velocity.length_squared() > (self.speed * 1e-3).powi(2)
    }

    /// Lets `seconds` pass. `wish` is where to go: right, up and ahead, each from -1 to 1.
    pub fn step(&mut self, camera: &mut Camera3, wish: [f32; 3], seconds: f32) {
        let wish = Vec3::from(wish);
        if !wish.is_finite() || !(0.0..=3600.0).contains(&seconds) {
            return;
        }
        let [right, up, back] = camera.axes();
        let (up, ahead) = if self.level {
            let level = Vec3::new(-back.x, 0.0, -back.z);
            (Vec3::Y, level.normalize_or(up))
        } else {
            (up, -back)
        };
        let way = right * wish.x + up * wish.y + ahead * wish.z;
        let wanted = way.clamp_length_max(1.0) * self.speed;
        let (from, soft) = (self.velocity, self.soft.max(0.0));
        let left = if soft > 0.0 {
            (-seconds / soft).exp()
        } else {
            0.0
        };
        self.velocity = wanted + (from - wanted) * left;
        // The exact way for a speed that falls towards the wanted one.
        camera.go_by(wanted * seconds + (from - wanted) * (soft * (1.0 - left)));
        if !self.is_moving() {
            self.velocity = Vec3::ZERO;
        }
    }
}

/// Follows something from behind, such as a figure or a car.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Chase {
    /// How far behind it the camera stays.
    pub distance: f32,
    /// How far the camera looks down, as an angle in radians.
    pub up: f32,
    /// How far above the place that it follows it looks.
    pub above: f32,
    /// Seconds until most of the way to a new place is done; 0 follows at once.
    pub soft: f32,
    started: bool,
}

impl Chase {
    /// Follows at a distance.
    pub fn new(distance: f32) -> Chase {
        Chase {
            distance,
            up: 0.35,
            above: 1.0,
            soft: 0.2,
            started: false,
        }
    }

    /// Lets `seconds` pass. `at` is where the followed thing is and `ahead` where it looks; the
    /// first call puts the camera there at once.
    pub fn step(&mut self, camera: &mut Camera3, at: [f32; 3], ahead: [f32; 3], seconds: f32) {
        let (at, ahead) = (Vec3::from(at), Vec3::from(ahead));
        if !at.is_finite() || !ahead.is_finite() || !(0.0..=3600.0).contains(&seconds) {
            return;
        }
        let soft = self.started && self.soft > 0.0;
        let part = if soft {
            1.0 - (-seconds / self.soft).exp()
        } else {
            1.0
        };
        self.started = true;
        let target = Vec3::from(camera.target).lerp(at + Vec3::Y * self.above, part);
        let mut next = *camera;
        next.target = target.to_array();
        next.distance += (self.distance - next.distance) * part;
        if ahead.x.hypot(ahead.z) > 1e-6 {
            // The camera stands behind, and its angle counts from z to x.
            let wanted = (-ahead.x).atan2(-ahead.z);
            let turn = (wanted - next.around + std::f32::consts::PI)
                .rem_euclid(std::f32::consts::TAU)
                - std::f32::consts::PI;
            next.orbit(turn * part, (self.up - next.up) * part);
        }
        if next.is_usable() {
            *camera = next;
        }
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec3;

    use super::{Chase, Flight};
    use crate::solid::{Camera3, Direction};

    fn after(steps: u32, level: bool) -> Vec3 {
        let mut camera = Camera3::default();
        camera.look(Direction::Front);
        camera.up = 0.5;
        let start = Vec3::from(camera.place());
        let mut flight = Flight::new(4.0);
        flight.level = level;
        for step in 0..steps * 2 {
            let wish = if step < steps {
                [0.0, 0.0, 1.0]
            } else {
                [0.0; 3]
            };
            flight.step(&mut camera, wish, 1.0 / steps as f32);
        }
        assert!(!flight.is_moving());
        Vec3::from(camera.place()) - start
    }

    #[test]
    fn fcm020_a_flight_goes_ahead_and_stops() {
        let way = after(60, false);
        assert!((way.length() - 4.0).abs() < 0.01, "{way}");
        assert!(way.y < -1.0 && way.z < -3.0, "{way}");
        let way = after(60, true);
        assert!(way.y.abs() < 1e-4 && way.z < -3.9, "{way}");
    }

    #[test]
    fn fcm021_the_number_of_steps_does_not_count() {
        assert!(after(10, false).distance(after(240, false)) < 0.04);
        let chase = |steps: u32| {
            let (mut camera, mut chase) = (Camera3::default(), Chase::new(5.0));
            chase.step(&mut camera, [0.0; 3], [0.0, 0.0, 1.0], 0.0);
            for _ in 0..steps {
                let seconds = 0.3 / steps as f32;
                chase.step(&mut camera, [4.0, 0.0, 0.0], [1.0, 0.0, 0.0], seconds);
            }
            Vec3::from(camera.place())
        };
        assert!(chase(1).distance(chase(100)) < 0.01);
    }

    #[test]
    fn fcm020_a_chase_ends_behind_what_it_follows() {
        let (mut camera, mut chase) = (Camera3::default(), Chase::new(5.0));
        chase.step(&mut camera, [0.0; 3], [0.0, 0.0, -1.0], 0.1);
        for _ in 0..300 {
            chase.step(&mut camera, [10.0, 0.0, 0.0], [1.0, 0.0, 0.0], 0.02);
        }
        let place = Vec3::from(camera.place());
        assert!(
            place.x < 6.0 && place.z.abs() < 0.05 && place.y > 1.0,
            "{place}"
        );
    }

    #[test]
    fn fcm003_numbers_that_are_not_finite_change_nothing() {
        let mut camera = Camera3::default();
        let before = camera;
        Flight::new(1.0).step(&mut camera, [f32::NAN, 0.0, 0.0], 0.1);
        Flight::new(1.0).step(&mut camera, [1.0, 0.0, 0.0], f32::INFINITY);
        Flight::new(1e30).step(&mut camera, [1.0, 0.0, 0.0], 1.0);
        Chase::new(1.0).step(&mut camera, [f32::NAN; 3], [1.0, 0.0, 0.0], 0.1);
        camera.turn_head(f32::NAN, 0.0);
        camera.go([f32::INFINITY, 0.0, 0.0]);
        assert_eq!(camera, before);
    }
}
