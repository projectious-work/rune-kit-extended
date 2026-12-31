//! Sounds that a step asks for.

use std::collections::VecDeque;

/// How many cues a [`CueList`] keeps.
pub const MAX_CUES: usize = 256;

/// A sound that the host may play.
#[derive(Clone, Debug, PartialEq)]
pub struct Cue {
    /// The step that asked for it.
    pub tick: u64,
    /// The sound by the name that the host knows.
    pub sound: String,
    /// How loud, from 0 to 1.
    pub volume: f32,
    /// From where, from -1 on the left to 1 on the right.
    pub pan: f32,
}

/// The latest cues of a game, as part of its state. A view may skip states; with the number of the
/// last step it saw, it still finds every sound once.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CueList(VecDeque<Cue>);

impl CueList {
    /// Asks for a sound in the step `tick`. The same sound asked for twice in one step plays once, as
    /// loud as the louder of the two. The oldest cue makes room.
    pub fn play(&mut self, tick: u64, sound: impl Into<String>, volume: f32, pan: f32) {
        let within = |n: f32, low: f32| if n.is_nan() { 0.0 } else { n.clamp(low, 1.0) };
        let (sound, volume, pan) = (sound.into(), within(volume, 0.0), within(pan, -1.0));
        let step = self.0.iter_mut().rev().take_while(|c| c.tick == tick);
        for cue in step {
            if cue.sound == sound {
                if volume > cue.volume {
                    (cue.volume, cue.pan) = (volume, pan);
                }
                return;
            }
        }
        if self.0.len() >= MAX_CUES {
            self.0.pop_front();
        }
        self.0.push_back(Cue {
            tick,
            sound,
            volume,
            pan,
        });
    }

    /// The cues of the steps after `tick`, the oldest first.
    pub fn since(&self, tick: u64) -> impl Iterator<Item = &Cue> {
        self.0.iter().filter(move |cue| cue.tick > tick)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gbl020_every_sound_is_heard_once() {
        let mut cues = CueList::default();
        cues.play(1, "hit", 0.4, -3.0);
        cues.play(1, "coin", f32::NAN, f32::NAN);
        cues.play(1, "hit", 0.9, 0.5);
        cues.play(3, "hit", 7.0, 0.0);
        let heard: Vec<_> = cues.since(0).map(|c| (&*c.sound, c.volume)).collect();
        assert_eq!(heard, [("hit", 0.9), ("coin", 0.0), ("hit", 1.0)]);
        assert_eq!(cues.since(1).count(), 1);
        assert_eq!(cues.since(3).count(), 0);
        for tick in 10..1_000 {
            cues.play(tick, "step", 1.0, 0.0);
        }
        assert_eq!(cues.since(0).count(), MAX_CUES);
    }
}
