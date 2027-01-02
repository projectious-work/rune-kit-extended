//! Playing sounds.

use std::time::Duration;

use kira::backend::{Backend, DefaultBackend, Renderer};
use kira::effect::filter::{FilterBuilder, FilterHandle};
use kira::sound::PlaybackState;
use kira::sound::static_sound::{StaticSoundHandle, StaticSoundSettings};
use kira::track::{TrackBuilder, TrackHandle};
use kira::{AudioManager, AudioManagerSettings, Capacities, Decibels, Tween};
use rune_kit_extended_sim::game::{CueList, Heard};

use crate::{DeviceError, Sound};

/// The most sounds that play at once, in all groups together.
pub const MAX_PLAYING: usize = 128;
/// How many groups of sounds there are, such as music, effects and voices. Each has its own volume.
pub const GROUPS: u8 = 8;

/// The softest change that nobody hears as a click.
const SOFT: Duration = Duration::from_millis(15);

/// How a sound is played.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mix {
    /// How loud, from 0 to 1.
    pub volume: f32,
    /// From -1 on the left to 1 on the right.
    pub pan: f32,
    /// How many times faster and higher than it was made, from 0.1 to 10.
    pub pitch: f32,
    /// How much it is muffled, as by a wall, from 0 to 1. A sound that starts with `None` cannot be
    /// muffled later and costs less.
    pub muffled: Option<f32>,
    /// Whether it starts again at its end. This cannot be changed later.
    pub repeated: bool,
}

impl Default for Mix {
    /// As it was made, once.
    fn default() -> Mix {
        Mix {
            volume: 1.0,
            pan: 0.0,
            pitch: 1.0,
            muffled: None,
            repeated: false,
        }
    }
}

impl From<Heard> for Mix {
    /// As it is heard from its place.
    fn from(heard: Heard) -> Mix {
        Mix {
            volume: heard.volume,
            pan: heard.pan,
            pitch: heard.pitch,
            ..Mix::default()
        }
    }
}

fn within(n: f32, low: f32, high: f32, other: f32) -> f32 {
    if n.is_nan() {
        other
    } else {
        n.clamp(low, high)
    }
}

/// 60 decibels below full is silence.
fn decibels(volume: f32) -> Decibels {
    let volume = within(volume, 0.0, 1.0, 0.0);
    Decibels((20.0 * volume.log10()).max(-60.0))
}

/// The highest tone that still passes.
fn cutoff(muffled: f32) -> f64 {
    let muffled = f64::from(within(muffled, 0.0, 1.0, 0.0));
    20_000.0 * 0.02_f64.powf(muffled)
}

fn over(time: Duration) -> Tween {
    Tween {
        duration: time.max(SOFT),
        ..Tween::default()
    }
}

/// Plays into memory instead of to a device.
struct Memory(Option<Renderer>);

impl Backend for Memory {
    type Settings = u32;
    type Error = std::convert::Infallible;

    fn setup(rate: u32, _: usize) -> Result<(Memory, u32), Self::Error> {
        Ok((Memory(None), rate))
    }

    fn start(&mut self, renderer: Renderer) -> Result<(), Self::Error> {
        self.0 = Some(renderer);
        Ok(())
    }
}

enum Output {
    Device(Box<AudioManager<DefaultBackend>>),
    Memory(Box<AudioManager<Memory>>),
}

/// The speakers of the computer, or memory in their place.
pub struct Speaker {
    output: Output,
    groups: Vec<TrackHandle>,
}

impl std::fmt::Debug for Speaker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let to = match self.output {
            Output::Device(_) => "a device",
            Output::Memory(_) => "memory",
        };
        write!(f, "Speaker(to {to})")
    }
}

fn settings<B: Backend>(backend_settings: B::Settings) -> AudioManagerSettings<B> {
    AudioManagerSettings {
        capacities: Capacities {
            sub_track_capacity: usize::from(GROUPS),
            ..Capacities::default()
        },
        main_track_builder: Default::default(),
        internal_buffer_size: 128,
        backend_settings,
    }
}

impl Speaker {
    /// Opens the speakers that the person chose in the system. In a browser call it while a click or
    /// a key is handled, because pages are silent before. Without speakers it says so, and the host
    /// goes on in silence.
    pub fn open() -> Result<Speaker, DeviceError> {
        let manager = AudioManager::new(settings(Default::default()));
        let manager = manager.map_err(|_| DeviceError::Unavailable)?;
        Speaker::with(Output::Device(Box::new(manager)))
    }

    /// Plays into memory, for tests and for the sound of a film. [`Speaker::render`] gives the samples.
    pub fn to_memory(rate: u32) -> Result<Speaker, DeviceError> {
        if !(8_000..=192_000).contains(&rate) {
            return Err(DeviceError::Unavailable);
        }
        let manager = AudioManager::new(settings::<Memory>(rate));
        let manager = manager.map_err(|never| match never {})?;
        Speaker::with(Output::Memory(Box::new(manager)))
    }

    fn with(mut output: Output) -> Result<Speaker, DeviceError> {
        let groups = (0..GROUPS).map(|_| {
            let builder = TrackBuilder::new()
                .sound_capacity(MAX_PLAYING)
                .sub_track_capacity(MAX_PLAYING);
            let track = match &mut output {
                Output::Device(manager) => manager.add_sub_track(builder),
                Output::Memory(manager) => manager.add_sub_track(builder),
            };
            track.map_err(|_| DeviceError::Unavailable)
        });
        let groups = groups.collect::<Result<Vec<_>, _>>()?;
        Ok(Speaker { output, groups })
    }

    /// Plays a sound in a group. It goes on when the [`Playing`] is dropped.
    pub fn play(&mut self, sound: &Sound, group: u8, mix: Mix) -> Result<Playing, DeviceError> {
        self.fade_in(sound, group, mix, Duration::ZERO)
    }

    /// Plays a sound that gets louder over this time, such as music.
    pub fn fade_in(
        &mut self,
        sound: &Sound,
        group: u8,
        mix: Mix,
        time: Duration,
    ) -> Result<Playing, DeviceError> {
        let full = |what: &'static str, limit: usize| DeviceError::LimitExceeded {
            what,
            limit: limit as u64,
        };
        // A muffled sound has a track of its own.
        let playing = self
            .groups
            .iter()
            .map(|g| g.num_sounds() + g.num_sub_tracks());
        let playing: usize = playing.sum();
        let group = self.groups.get_mut(usize::from(group));
        let group = group.ok_or(full("groups of sounds", usize::from(GROUPS)))?;
        if playing >= MAX_PLAYING {
            return Err(full("sounds at once", MAX_PLAYING));
        }
        let mut settings = StaticSoundSettings::new()
            .volume(decibels(mix.volume))
            .panning(within(mix.pan, -1.0, 1.0, 0.0))
            .playback_rate(f64::from(within(mix.pitch, 0.1, 10.0, 1.0)));
        if mix.repeated {
            settings = settings.loop_region(..);
        }
        if !time.is_zero() {
            settings = settings.fade_in_tween(over(time));
        }
        let data = sound.data(settings);
        let many = || full("sounds at once", MAX_PLAYING);
        let (handle, wall) = if let Some(muffled) = mix.muffled {
            let mut builder = TrackBuilder::new()
                .sound_capacity(1)
                .persist_until_sounds_finish(true);
            let filter = builder.add_effect(FilterBuilder::new().cutoff(cutoff(muffled)));
            let mut track = group.add_sub_track(builder).map_err(|_| many())?;
            let handle = track.play(data).map_err(|_| many())?;
            (handle, Some((track, filter)))
        } else {
            (group.play(data).map_err(|_| many())?, None)
        };
        Ok(Playing { handle, wall })
    }

    /// Plays all cues of a simulation after the step `since` in a group and returns the step up to
    /// which they are done. The first step of a simulation has the number 1, so begin with 0. `sound`
    /// finds a sound by its name; unknown names and sounds beyond [`MAX_PLAYING`] are left out.
    pub fn play_cues<'a>(
        &mut self,
        cues: &CueList,
        since: u64,
        group: u8,
        mut sound: impl FnMut(&str) -> Option<&'a Sound>,
    ) -> u64 {
        let mut last = since;
        for cue in cues.since(since) {
            last = last.max(cue.tick);
            if let Some(sound) = sound(&cue.sound) {
                let mix = Mix {
                    volume: cue.volume,
                    pan: cue.pan,
                    ..Mix::default()
                };
                let _ = self.play(sound, group, mix);
            }
        }
        last
    }

    /// Changes how loud a group is, from 0 to 1, within a time. A group that does not exist stays silent.
    pub fn set_volume(&mut self, group: u8, volume: f32, time: Duration) {
        if let Some(group) = self.groups.get_mut(usize::from(group)) {
            group.set_volume(decibels(volume), over(time));
        }
    }

    /// Lets all sounds of a group wait, such as behind a menu.
    pub fn pause(&mut self, group: u8) {
        if let Some(group) = self.groups.get_mut(usize::from(group)) {
            group.pause(over(SOFT));
        }
    }

    /// Lets them go on.
    pub fn resume(&mut self, group: u8) {
        if let Some(group) = self.groups.get_mut(usize::from(group)) {
            group.resume(over(SOFT));
        }
    }

    /// The next samples, left and right, if it plays into memory; else none.
    pub fn render(&mut self, samples: usize) -> Vec<[f32; 2]> {
        let Output::Memory(manager) = &mut self.output else {
            return Vec::new();
        };
        let Some(renderer) = &mut manager.backend_mut().0 else {
            return Vec::new();
        };
        let mut all = vec![[0.0; 2]; samples];
        // In short parts, as a device asks for them, because changes begin with a part.
        for part in all.chunks_mut(256) {
            renderer.on_start_processing();
            renderer.process(part.as_flattened_mut(), 2);
        }
        all
    }
}

/// A sound that was started.
pub struct Playing {
    handle: StaticSoundHandle,
    /// Its own track with a filter, if it can be muffled.
    wall: Option<(TrackHandle, FilterHandle)>,
}

impl std::fmt::Debug for Playing {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Playing(over: {})", self.is_over())
    }
}

impl Playing {
    /// Changes how it is heard, within the time until the next change, such as that of a frame.
    /// Whether it is repeated stays.
    pub fn set(&mut self, mix: Mix, time: Duration) {
        let over = over(time);
        self.handle.set_volume(decibels(mix.volume), over);
        self.handle
            .set_panning(within(mix.pan, -1.0, 1.0, 0.0), over);
        let pitch = f64::from(within(mix.pitch, 0.1, 10.0, 1.0));
        self.handle.set_playback_rate(pitch, over);
        if let (Some((_, filter)), Some(muffled)) = (&mut self.wall, mix.muffled) {
            filter.set_cutoff(cutoff(muffled), over);
        }
    }

    /// Ends it within this time.
    pub fn stop(&mut self, time: Duration) {
        self.handle.stop(over(time));
    }

    /// Lets it wait.
    pub fn pause(&mut self) {
        self.handle.pause(over(SOFT));
    }

    /// Lets it go on.
    pub fn resume(&mut self) {
        self.handle.resume(over(SOFT));
    }

    /// Whether it has ended.
    pub fn is_over(&self) -> bool {
        self.handle.state() == PlaybackState::Stopped
    }

    /// Where it is, from its start.
    pub fn position(&self) -> Duration {
        Duration::try_from_secs_f64(self.handle.position()).unwrap_or_default()
    }
}
