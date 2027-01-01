//! Motions of a [`Rig`]: clips with keys, and a player that goes over from one to the next.

use std::sync::Arc;

use glam::{Quat, Vec3, Vec4};

use super::rig::{Pose, Rig};
use crate::error::{SceneError, check};

/// The most keys of one clip, of all its tracks together.
pub const MAX_KEYS: usize = 4_000_000;

/// How a track gets from one key to the next.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Way {
    /// It jumps at the next key.
    Step,
    /// Along a straight line, or along the shortest turn.
    #[default]
    Line,
    /// Along a cubic curve as in glTF. Each key has three entries: how fast it comes in, the value,
    /// and how fast it goes out.
    Curve,
}

/// What a track changes.
#[derive(Clone, Debug, PartialEq)]
pub enum Keys {
    /// The place of the joint.
    At(Vec<[f32; 3]>),
    /// Its turn as quaternions x, y, z, w.
    Turn(Vec<[f32; 4]>),
    /// How much larger it is along its own axes.
    Scale(Vec<[f32; 3]>),
}

/// The keys of one joint.
#[derive(Clone, Debug, PartialEq)]
pub struct Track {
    /// The number of the joint in its rig.
    pub joint: usize,
    /// The times of the keys in seconds, each later than the one before.
    pub times: Vec<f32>,
    /// What it changes, one entry for each time, or three for [`Way::Curve`].
    pub keys: Keys,
    /// How it gets from one key to the next.
    pub way: Way,
}

/// A motion with a name, such as "walk".
#[derive(Clone, Debug, PartialEq)]
pub struct Clip {
    name: String,
    length: f32,
    tracks: Vec<Track>,
}

/// Between two numbers of four parts: the key before, its speed out, the key after, its speed in,
/// each already multiplied by the time between both.
fn curve([a, out, b, into]: [Vec4; 4], t: f32) -> Vec4 {
    let (t2, t3) = (t * t, t * t * t);
    a * (2.0 * t3 - 3.0 * t2 + 1.0)
        + out * (t3 - 2.0 * t2 + t)
        + b * (3.0 * t2 - 2.0 * t3)
        + into * (t3 - t2)
}

impl Track {
    fn check(&self) -> Result<usize, SceneError> {
        check(&self.times, "a track")?;
        let (count, turn) = match &self.keys {
            Keys::At(keys) | Keys::Scale(keys) => {
                check(keys.as_flattened(), "a track")?;
                (keys.len(), false)
            }
            Keys::Turn(keys) => {
                check(keys.as_flattened(), "a track")?;
                (keys.len(), true)
            }
        };
        let each = if self.way == Way::Curve { 3 } else { 1 };
        let rises = self.times.windows(2).all(|pair| pair[0] < pair[1]);
        let starts = self.times.first().is_some_and(|first| *first >= 0.0);
        if !rises || !starts || self.times.len().checked_mul(each) != Some(count) {
            let reason = "a track needs rising times from zero on and a key for each";
            return Err(SceneError::BadShape { reason });
        }
        if turn {
            let zero = (0..self.times.len()).any(|at| self.value(at).length_squared() < 1e-6);
            if zero {
                let reason = "a turn needs a length above zero";
                return Err(SceneError::BadShape { reason });
            }
        }
        Ok(count)
    }

    fn entry(&self, at: usize) -> Vec4 {
        let three = |keys: &[[f32; 3]]| Vec3::from(keys.get(at).copied().unwrap_or_default());
        match &self.keys {
            Keys::At(keys) | Keys::Scale(keys) => three(keys).extend(0.0),
            Keys::Turn(keys) => Vec4::from(keys.get(at).copied().unwrap_or_default()),
        }
    }

    /// The value of a key.
    fn value(&self, key: usize) -> Vec4 {
        self.entry(if self.way == Way::Curve {
            key * 3 + 1
        } else {
            key
        })
    }

    fn at(&self, time: f32) -> Vec4 {
        let after = self.times.partition_point(|key| *key <= time);
        let last = self.times.len() - 1;
        if after == 0 || after > last {
            return self.value(after.min(last));
        }
        let before = after - 1;
        let (from, to) = (self.times[before], self.times[after]);
        let long = to - from;
        let part = (time - from) / long;
        let (a, b) = (self.value(before), self.value(after));
        match (self.way, &self.keys) {
            (Way::Step, _) => a,
            (Way::Line, Keys::Turn(_)) => {
                let (a, b) = (
                    Quat::from_vec4(a).normalize(),
                    Quat::from_vec4(b).normalize(),
                );
                a.slerp(b, part).into()
            }
            (Way::Line, _) => a.lerp(b, part),
            (Way::Curve, _) => {
                let (out, into) = (self.entry(before * 3 + 2), self.entry(after * 3));
                curve([a, out * long, b, into * long], part)
            }
        }
    }
}

impl Clip {
    /// A clip from its tracks. It is as long as its last key.
    pub fn new(name: impl Into<String>, tracks: Vec<Track>) -> Result<Clip, SceneError> {
        let (mut keys, mut length) = (0_usize, 0.0_f32);
        for track in &tracks {
            keys = keys.saturating_add(track.check()?);
            length = length.max(track.times.last().copied().unwrap_or(0.0));
        }
        if keys > MAX_KEYS {
            let (what, limit) = ("keys", MAX_KEYS);
            return Err(SceneError::TooMany { what, limit });
        }
        Ok(Clip {
            name: name.into(),
            length,
            tracks,
        })
    }

    /// Its name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Its length in seconds.
    pub fn length(&self) -> f32 {
        self.length
    }

    /// The pose of `rig` at a time in seconds. What the clip does not change is at rest.
    pub fn pose(&self, rig: &Rig, time: f32) -> Pose {
        let mut pose = rig.rest();
        let time = if time.is_finite() { time } else { 0.0 };
        for track in &self.tracks {
            let Some(place) = pose.0.get_mut(track.joint) else {
                continue;
            };
            let value = track.at(time);
            match track.keys {
                Keys::At(_) => place.at = value.truncate().to_array(),
                Keys::Scale(_) => place.scale = value.truncate().to_array(),
                Keys::Turn(_) => {
                    let turn = Quat::from_vec4(value);
                    // A curve between two turns can run through nothing.
                    if turn.length_squared() > 1e-12 {
                        place.turn = turn.normalize().to_array();
                    }
                }
            }
        }
        pose
    }
}

/// A clip that runs.
#[derive(Clone, Debug)]
struct Running {
    clip: Arc<Clip>,
    time: f32,
    again: bool,
}

impl Running {
    fn advance(&mut self, seconds: f32) {
        let length = self.clip.length;
        self.time += seconds;
        self.time = if self.again && length > 0.0 {
            self.time.rem_euclid(length)
        } else {
            self.time.clamp(0.0, length)
        };
    }
}

/// Plays clips of one rig. The host gives it the time that passed, so the same calls give the same
/// poses.
#[derive(Clone, Debug)]
pub struct Player {
    rig: Arc<Rig>,
    now: Option<Running>,
    /// The pose from which it goes over, and how many seconds of how many have passed.
    from: Option<(Pose, f32, f32)>,
    /// How many seconds of motion pass in a second; below zero it plays backwards.
    pub speed: f32,
}

impl Player {
    /// A player whose rig is at rest.
    pub fn new(rig: Arc<Rig>) -> Player {
        Player {
            rig,
            now: None,
            from: None,
            speed: 1.0,
        }
    }

    /// Starts a clip and goes over to it within `over` seconds from the pose that shows now.
    /// `again` repeats it; otherwise it stops at its end.
    pub fn play(&mut self, clip: Arc<Clip>, again: bool, over: f32) {
        let before = self.pose();
        // Backwards it starts at the end.
        let time = if self.speed < 0.0 { clip.length } else { 0.0 };
        self.now = Some(Running { clip, time, again });
        self.from = (over > 0.0 && over.is_finite()).then_some((before, 0.0, over));
    }

    /// Goes back to rest within `over` seconds.
    pub fn rest(&mut self, over: f32) {
        let before = self.pose();
        self.now = None;
        self.from = (over > 0.0 && over.is_finite()).then_some((before, 0.0, over));
    }

    /// Lets time pass.
    pub fn advance(&mut self, seconds: f32) {
        let motion = seconds * self.speed;
        if !seconds.is_finite() || !motion.is_finite() {
            return;
        }
        if let Some(now) = &mut self.now {
            now.advance(motion);
        }
        if let Some((_, passed, over)) = &mut self.from {
            *passed += seconds;
            if *passed >= *over {
                self.from = None;
            }
        }
    }

    /// The name of the clip that runs.
    pub fn playing(&self) -> Option<&str> {
        self.now.as_ref().map(|now| now.clip.name())
    }

    /// Whether a clip that does not repeat has come to its end.
    pub fn is_done(&self) -> bool {
        let at_end = |now: &Running| match self.speed < 0.0 {
            true => now.time <= 0.0,
            false => now.time >= now.clip.length,
        };
        let ended = |now: &Running| !now.again && at_end(now);
        self.now.as_ref().is_none_or(ended)
    }

    /// The pose that shows now.
    pub fn pose(&self) -> Pose {
        let pose = match &self.now {
            Some(now) => now.clip.pose(&self.rig, now.time),
            None => self.rig.rest(),
        };
        match &self.from {
            Some((from, passed, over)) => {
                let part = (passed / over).clamp(0.0, 1.0);
                // It starts and ends softly.
                from.mix(&pose, part * part * (3.0 - 2.0 * part))
            }
            None => pose,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::{FRAC_PI_2, PI};
    use std::sync::Arc;

    use glam::{Quat, Vec3};

    use super::{Clip, Keys, Player, Track, Way};
    use crate::solid::{Joint, Place3, Rig};

    fn arm() -> Rig {
        let joint = |name: &str, parent, y| Joint {
            name: name.into(),
            parent,
            rest: Place3::at([0.0, y, 0.0]),
        };
        Rig::new(vec![
            joint("shoulder", None, 0.0),
            joint("elbow", Some(0), 1.0),
            joint("hand", Some(1), 1.0),
        ])
        .unwrap()
    }

    fn about_z(angle: f32) -> [f32; 4] {
        Quat::from_rotation_z(angle).to_array()
    }

    fn bend(way: Way, keys: Vec<[f32; 4]>) -> Clip {
        let track = Track {
            joint: 0,
            times: vec![1.0, 3.0],
            keys: Keys::Turn(keys),
            way,
        };
        Clip::new("bend", vec![track]).unwrap()
    }

    fn hand(rig: &Rig, clip: &Clip, time: f32) -> Vec3 {
        Vec3::from(rig.places(&clip.pose(rig, time))[2][3])
    }

    #[test]
    fn mvf010_a_clip_goes_from_key_to_key() {
        let rig = arm();
        let keys = vec![about_z(0.0), about_z(-FRAC_PI_2)];
        let line = bend(Way::Line, keys.clone());
        let near = |a: Vec3, b: [f32; 3]| assert!(a.distance(b.into()) < 1e-4, "{a} {b:?}");
        near(hand(&rig, &line, 0.0), [0.0, 2.0, 0.0]);
        near(
            hand(&rig, &line, 2.0),
            [2.0_f32.sqrt(), 2.0_f32.sqrt(), 0.0],
        );
        near(hand(&rig, &line, 9.0), [2.0, 0.0, 0.0]);
        let step = bend(Way::Step, keys);
        near(hand(&rig, &step, 2.9), [0.0, 2.0, 0.0]);
        near(hand(&rig, &step, 3.0), [2.0, 0.0, 0.0]);
        // The shorter way, although the numbers are those of the longer one.
        let far = about_z(-FRAC_PI_2).map(|n| -n);
        near(
            hand(&rig, &bend(Way::Line, vec![about_z(0.0), far]), 2.0),
            [2.0_f32.sqrt(), 2.0_f32.sqrt(), 0.0],
        );
    }

    #[test]
    fn mvf010_a_curve_runs_through_its_keys_with_their_speed() {
        let rig = arm();
        let keys = vec![
            [0.0; 3],
            [0.0; 3],
            [1.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [2.0, 0.0, 0.0],
            [0.0; 3],
        ];
        let track = Track {
            joint: 0,
            times: vec![0.0, 2.0],
            keys: Keys::At(keys),
            way: Way::Curve,
        };
        let clip = Clip::new("slide", vec![track]).unwrap();
        for time in [0.0, 0.5, 1.0, 1.7, 2.0] {
            // With the speed 1 at both ends the curve is a line.
            let x = clip.pose(&rig, time).0[0].at[0];
            assert!((x - time).abs() < 1e-5, "{x} at {time}");
        }
    }

    #[test]
    fn mvf010_keys_that_do_not_fit_are_refused() {
        let track = |times: Vec<f32>, count: usize| Track {
            joint: 0,
            times,
            keys: Keys::At(vec![[0.0; 3]; count]),
            way: Way::Line,
        };
        for bad in [
            track(vec![], 0),
            track(vec![0.0, 0.0], 2),
            track(vec![1.0, 0.5], 2),
            track(vec![-1.0], 1),
            track(vec![0.0, 1.0], 1),
            track(vec![f32::NAN], 1),
        ] {
            assert!(Clip::new("bad", vec![bad]).is_err());
        }
    }

    #[test]
    fn mvf011_only_a_branch_is_mixed() {
        let rig = arm();
        let (rest, mut bent) = (rig.rest(), rig.rest());
        for place in &mut bent.0 {
            place.turn = about_z(PI / 3.0);
        }
        let mixed = rest.mix_some(&bent, 1.0, &rig.branch(1));
        assert_eq!(mixed.0[0], rest.0[0]);
        assert!((mixed.0[1].turn[2] - bent.0[1].turn[2]).abs() < 1e-6);
        assert!((mixed.0[2].turn[2] - bent.0[2].turn[2]).abs() < 1e-6);
    }

    #[test]
    fn mvf012_a_player_goes_over_repeats_and_stops() {
        let rig = Arc::new(arm());
        let keys = vec![about_z(0.0), about_z(-FRAC_PI_2)];
        let clip = Arc::new(bend(Way::Line, keys));
        let mut player = Player::new(Arc::clone(&rig));
        player.play(Arc::clone(&clip), false, 0.5);
        player.advance(10.0);
        assert!(player.is_done());
        assert_eq!(player.pose(), clip.pose(&rig, 3.0));
        player.play(Arc::clone(&clip), true, 1.0);
        // The start of the clip is at rest, but it has to get there from the bent arm.
        assert_eq!(player.pose(), clip.pose(&rig, 3.0));
        player.advance(0.5);
        let angle = 2.0 * player.pose().0[0].turn[2].asin();
        assert!((angle + FRAC_PI_2 / 2.0).abs() < 1e-4, "{angle}");
        player.advance(5.5);
        assert!(!player.is_done());
        let time = 6.0_f32.rem_euclid(3.0);
        assert_eq!(player.pose(), clip.pose(&rig, time));
        player.rest(0.0);
        assert_eq!(player.pose(), rig.rest());
    }
}
