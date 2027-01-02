//! The sounds of the cave: made here, so that the example needs no file, and heard from their place.

use std::collections::BTreeMap;
use std::f32::consts::TAU;
use std::time::Duration;

use rune_kit_extended_devices::{DeviceError, Mix, Playing, Sound, Speaker};
use rune_kit_extended_sim::game::{Ears, Source};

use super::rules::{Cave, Moment};

const RATE: u32 = 24_000;
/// The groups of sounds.
const EFFECTS: u8 = 0;
const HUM: u8 = 1;
/// How far the ears are from the floor, half of what the view shows from side to side.
const ABOVE: f32 = 5.0;

pub struct Sounds {
    speaker: Speaker,
    step: Sound,
    crystal: Sound,
    caught: Sound,
    hum: Sound,
    humming: BTreeMap<usize, Playing>,
    /// The step of the simulation up to which its sounds were played.
    done: u64,
}

/// A sound of `seconds` from what it gives at each time.
fn sound(seconds: f32, at: impl Fn(f32) -> f32) -> Result<Sound, DeviceError> {
    let count = (seconds * RATE as f32) as usize;
    let samples = (0..count).map(|i| at(i as f32 / RATE as f32));
    Sound::mono(RATE, samples.collect())
}

fn tone(pitch: f32, t: f32) -> f32 {
    (TAU * pitch * t).sin()
}

impl Sounds {
    /// Call it while a click is handled, or a browser stays silent.
    pub fn open(done: u64) -> Result<Sounds, DeviceError> {
        Sounds::with(Speaker::open()?, done)
    }

    pub fn with(speaker: Speaker, done: u64) -> Result<Sounds, DeviceError> {
        let soft = |t: f32| (t * 400.0).min(1.0);
        Ok(Sounds {
            speaker,
            step: sound(0.09, |t| {
                let low = tone(95.0 - 300.0 * t, t);
                low * (-45.0 * t).exp() * soft(t) * 0.8
            })?,
            crystal: sound(0.9, |t| {
                let notes = [(0.0, 880.0), (0.08, 1_108.7), (0.16, 1_318.5)];
                let note = |(from, pitch): (f32, f32)| {
                    let t = (t - from).max(0.0);
                    tone(pitch, t) * (-5.0 * t).exp() * soft(t) * 0.3
                };
                notes.into_iter().map(note).sum()
            })?,
            caught: sound(0.6, |t| {
                let low = tone(190.0 - 190.0 * t, t) + 0.5 * tone(97.0, t);
                low * (-6.0 * t).exp() * soft(t) * 0.5
            })?,
            // Whole waves in two seconds, so that it goes round without a click.
            hum: sound(2.0, |t| {
                let swell = 0.75 + 0.25 * tone(1.5, t);
                (tone(330.0, t) + 0.5 * tone(495.0, t) + 0.25 * tone(660.5, t)) * swell * 0.25
            })?,
            humming: BTreeMap::new(),
            done,
        })
    }

    /// Forgets the run before, such as at the start of a new one.
    pub fn restart(&mut self) {
        self.done = 0;
    }

    pub fn rest(&mut self) {
        self.speaker.pause(HUM);
    }

    /// Plays what is new and moves what hums to where it is now heard from.
    pub fn follow(&mut self, cave: &Cave, now: &Moment) {
        let Sounds {
            speaker,
            step,
            crystal,
            caught,
            ..
        } = self;
        self.done = speaker.play_cues(&now.cues, self.done, EFFECTS, |name| match name {
            "step" => Some(&*step),
            "crystal" => Some(&*crystal),
            "caught" => Some(&*caught),
            _ => None,
        });
        self.speaker.resume(HUM);
        let short = Duration::from_millis(60);
        let ears = Ears::flat(now.player, ABOVE);
        for (own, at) in cave.crystals.iter().enumerate() {
            if !now.left.contains(&own) {
                if let Some(mut playing) = self.humming.remove(&own) {
                    playing.stop(short);
                }
                continue;
            }
            let heard = ears.hear(&Source::flat(*at, ABOVE, 11.0), f32::INFINITY);
            // A wall between takes the high tones away.
            let muffled = if cave.sees(now.player, *at) {
                0.0
            } else {
                0.75
            };
            let mix = Mix {
                muffled: Some(muffled),
                repeated: true,
                ..Mix::from(heard)
            };
            if let Some(playing) = self.humming.get_mut(&own) {
                playing.set(mix, short);
            } else if let Ok(playing) = self.speaker.play(&self.hum, HUM, mix) {
                self.humming.insert(own, playing);
            }
        }
    }

    /// The next samples of a speaker that plays into memory.
    #[allow(dead_code)]
    pub fn render(&mut self, samples: usize) -> Vec<[f32; 2]> {
        self.speaker.render(samples)
    }
}
