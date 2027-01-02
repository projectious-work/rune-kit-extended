//! How loud and from which side a sound is heard.

/// The one who hears.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ears {
    /// Where they are.
    pub at: [f32; 3],
    /// Where the right ear points, with the length 1.
    pub right: [f32; 3],
    /// How they move, in units for each second.
    pub velocity: [f32; 3],
}

/// Something that sounds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Source {
    /// Where it is.
    pub at: [f32; 3],
    /// How it moves, in units for each second.
    pub velocity: [f32; 3],
    /// How loud it is close by, from 0 to 1.
    pub volume: f32,
    /// Up to this distance it is as loud as it can be.
    pub near: f32,
    /// From this distance on it is silent.
    pub far: f32,
}

/// What arrives.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Heard {
    /// How loud, from 0 to 1.
    pub volume: f32,
    /// From -1 on the left to 1 on the right.
    pub pan: f32,
    /// How much higher it sounds because it comes closer, or lower because it leaves: from 0.5 to 2.
    pub pitch: f32,
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn from_to(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [b[0] - a[0], b[1] - a[1], b[2] - a[2]]
}

impl Source {
    /// A source at rest that is as loud as it can be.
    pub fn new(at: [f32; 3], near: f32, far: f32) -> Source {
        Source {
            at,
            velocity: [0.0; 3],
            volume: 1.0,
            near,
            far,
        }
    }

    /// A source in a flat world.
    pub fn flat([x, y]: [f32; 2], near: f32, far: f32) -> Source {
        Source::new([x, y, 0.0], near, far)
    }
}

impl Ears {
    /// Ears at a place that look along `forward`, with `up` above the head. Without a direction to
    /// the right, as when both are the same, every sound comes from the middle.
    pub fn new(at: [f32; 3], forward: [f32; 3], up: [f32; 3]) -> Ears {
        let side = [
            forward[1] * up[2] - forward[2] * up[1],
            forward[2] * up[0] - forward[0] * up[2],
            forward[0] * up[1] - forward[1] * up[0],
        ];
        let long = dot(side, side).sqrt();
        let right = if long > 0.0 && long.is_finite() {
            side.map(|n| n / long)
        } else {
            [0.0; 3]
        };
        Ears {
            at,
            right,
            velocity: [0.0; 3],
        }
    }

    /// Ears before the middle of a flat world. The larger the distance from it, the less a sound
    /// moves to one side; half of the width that is seen is a good start.
    pub fn flat([x, y]: [f32; 2], distance: f32) -> Ears {
        Ears {
            at: [x, y, distance],
            right: [1.0, 0.0, 0.0],
            velocity: [0.0; 3],
        }
    }

    /// How a source is heard. `speed` is how far sound travels in a second, 343 in meters; infinity
    /// leaves the pitch alone.
    pub fn hear(&self, source: &Source, speed: f32) -> Heard {
        let way = from_to(self.at, source.at);
        let distance = dot(way, way).sqrt();
        let silent = Heard {
            volume: 0.0,
            pan: 0.0,
            pitch: 1.0,
        };
        // So that numbers that are none are silent too.
        if distance.is_nan() || source.far.is_nan() || distance >= source.far {
            return silent;
        }
        let near = source.near.max(1.0e-3);
        // As in the air, but silent at the far end without a jump.
        let natural = (near / distance.max(near)).min(1.0);
        let rest = (distance - near).max(0.0) / (source.far - near).max(1.0e-3);
        let fade = 1.0 - rest * rest;
        let volume = (source.volume * natural * fade * fade).clamp(0.0, 1.0);
        let (pan, pitch) = if distance > 0.0 {
            let side = dot(way, self.right) / distance;
            let approach = dot(from_to(source.velocity, self.velocity), way) / distance;
            let pitch = if speed > 0.0 && speed.is_finite() {
                1.0 + approach / speed
            } else {
                1.0
            };
            // What is right at the ears comes from all around.
            (side * (distance / near).min(1.0), pitch)
        } else {
            (0.0, 1.0)
        };
        if volume.is_nan() || pan.is_nan() || pitch.is_nan() {
            return silent;
        }
        Heard {
            volume,
            pan: pan.clamp(-1.0, 1.0),
            pitch: pitch.clamp(0.5, 2.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gdv010_a_sound_gets_weaker_with_distance_and_ends_without_a_jump() {
        let ears = Ears::new([0.0; 3], [0.0, 0.0, -1.0], [0.0, 1.0, 0.0]);
        let volume = |x| {
            ears.hear(&Source::new([x, 0.0, 0.0], 1.0, 20.0), 343.0)
                .volume
        };
        assert_eq!((volume(0.0), volume(1.0)), (1.0, 1.0));
        assert!((volume(2.0) - 0.5).abs() < 0.01);
        let all: Vec<f32> = (0..250).map(|n| volume(n as f32 / 10.0)).collect();
        assert!(all.windows(2).all(|pair| pair[1] <= pair[0]));
        assert!(volume(19.9) < 1.0e-3 && volume(20.0) == 0.0);
    }

    #[test]
    fn gdv011_sides_and_turns_of_the_head_count() {
        let source = Source::new([5.0, 0.0, 0.0], 1.0, 50.0);
        let up = [0.0, 1.0, 0.0];
        let pan = |forward| Ears::new([0.0; 3], forward, up).hear(&source, 343.0).pan;
        assert_eq!(pan([0.0, 0.0, -2.0]), 1.0);
        assert_eq!(pan([0.0, 0.0, 1.0]), -1.0);
        assert!(pan([1.0, 0.0, 0.0]).abs() < 1.0e-6);
        assert_eq!(pan(up), 0.0);
        let flat = Ears::flat([100.0, 0.0], 50.0);
        let left = flat
            .hear(&Source::flat([50.0, 0.0], 100.0, 900.0), 343.0)
            .pan;
        assert!((-0.6..-0.4).contains(&left), "{left}");
    }

    #[test]
    fn gdv012_what_comes_closer_sounds_higher() {
        let ears = Ears::flat([0.0; 2], 0.0);
        let pitch = |x: f32| {
            let mut source = Source::flat([30.0, 0.0], 1.0, 90.0);
            source.velocity = [x, 0.0, 0.0];
            ears.hear(&source, 343.0).pitch
        };
        assert!(pitch(-34.3) > 1.09 && pitch(34.3) < 0.91 && pitch(0.0) == 1.0);
        assert_eq!(pitch(1.0e9), 0.5);
        let odd = ears.hear(&Source::flat([f32::NAN, 0.0], 1.0, 9.0), 343.0);
        assert_eq!((odd.volume, odd.pan, odd.pitch), (0.0, 0.0, 1.0));
    }
}
