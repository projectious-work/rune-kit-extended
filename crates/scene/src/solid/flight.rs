//! Helpers of a host that moves the camera itself.

use std::f32::consts::{PI, TAU};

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
        self.velocity != Vec3::ZERO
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
        let slow = self.velocity.length_squared() <= (self.speed * 1e-3).powi(2);
        if wanted == Vec3::ZERO && slow {
            self.velocity = Vec3::ZERO;
        }
    }
}

/// An angle as the shortest way around.
fn short(angle: f32) -> f32 {
    (angle + PI).rem_euclid(TAU) - PI
}

/// Follows something from behind, such as a figure or a car.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Chase {
    /// How far behind it the camera stays; it has to be above zero.
    pub distance: f32,
    /// How far the camera looks down, as an angle in radians.
    pub up: f32,
    /// How far above the place that it follows it looks.
    pub above: f32,
    /// Seconds until most of the way to a new place is done; 0 follows at once.
    pub soft: f32,
    /// The place and the angle behind it that the camera followed last.
    last: Option<(Vec3, f32)>,
}

impl Chase {
    /// Follows at a distance.
    pub fn new(distance: f32) -> Chase {
        Chase {
            distance,
            up: 0.35,
            above: 1.0,
            soft: 0.2,
            last: None,
        }
    }

    /// Lets `seconds` pass. `at` is where the followed thing is now and `ahead` where it looks; it
    /// went there evenly since the last call. The first call puts the camera there at once.
    pub fn step(&mut self, camera: &mut Camera3, at: [f32; 3], ahead: [f32; 3], seconds: f32) {
        let (at, ahead) = (Vec3::from(at), Vec3::from(ahead));
        if !at.is_finite()
            || !ahead.is_finite()
            || !(0.0..=3600.0).contains(&seconds)
            || self.distance.is_nan()
            || self.distance <= 0.0
        {
            return;
        }
        let goal = at + Vec3::Y * self.above;
        // The camera stands behind, and its angle counts from z to x.
        let angle = if ahead.x.hypot(ahead.z) > 1e-6 {
            (-ahead.x).atan2(-ahead.z)
        } else {
            self.last.map_or(camera.around, |(_, angle)| angle)
        };
        // What is left of a way after this time, and how much the camera stays behind something
        // that goes on evenly.
        let (left, behind) = match self.last {
            Some(_) if self.soft > 0.0 && seconds > 0.0 => {
                let times = seconds / self.soft;
                ((-times).exp(), -(-times).exp_m1() / times)
            }
            Some(_) if self.soft > 0.0 => (1.0, 1.0),
            _ => (0.0, 0.0),
        };
        let (from, was) = self.last.unwrap_or((goal, angle));
        let mut next = *camera;
        let target = goal + (Vec3::from(camera.target) - from) * left - (goal - from) * behind;
        next.target = target.to_array();
        next.distance = self.distance + (camera.distance - self.distance) * left;
        let around = angle + short(camera.around - was) * left - short(angle - was) * behind;
        next.orbit(
            short(around - camera.around),
            (self.up - camera.up) * (1.0 - left),
        );
        if next.is_usable() {
            self.last = Some((goal, angle));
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
        // Also with a small wish.
        let slow = |steps: u32| {
            let (mut camera, mut flight) = (Camera3::default(), Flight::new(10.0));
            flight.soft = 0.5;
            let start = Vec3::from(camera.place());
            for _ in 0..steps {
                flight.step(&mut camera, [0.05, 0.0, 0.0], 4.0 / steps as f32);
            }
            (Vec3::from(camera.place()) - start).length()
        };
        assert!((slow(120) - 1.75).abs() < 0.01, "{}", slow(120));
        assert!((slow(960) - slow(120)).abs() < 0.01, "{}", slow(960));
        // What it follows goes 10 units in a second and turns by a quarter.
        let chase = |steps: u32| {
            let (mut camera, mut chase) = (Camera3::default(), Chase::new(5.0));
            chase.step(&mut camera, [0.0; 3], [0.0, 0.0, 1.0], 0.0);
            for step in 1..=steps {
                let part = step as f32 / steps as f32;
                let (sin, cos) = (part * std::f32::consts::FRAC_PI_2).sin_cos();
                let at = [part * 10.0, 0.0, 0.0];
                chase.step(&mut camera, at, [sin, 0.0, cos], 1.0 / steps as f32);
            }
            (Vec3::from(camera.target), Vec3::from(camera.place()))
        };
        let (often, seldom) = (chase(240), chase(30));
        assert!(often.0.distance(seldom.0) < 0.01, "{often:?} {seldom:?}");
        assert!(often.1.distance(seldom.1) < 0.01, "{often:?} {seldom:?}");
        // It stays behind by the way of 0.2 seconds.
        assert!((often.0.x - 8.0).abs() < 0.05, "{often:?}");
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
        Chase::new(-1.0).step(&mut camera, [0.0; 3], [1.0, 0.0, 0.0], 0.1);
        camera.turn_head(f32::NAN, 0.0);
        camera.go([f32::INFINITY, 0.0, 0.0]);
        assert_eq!(camera, before);
    }
}
