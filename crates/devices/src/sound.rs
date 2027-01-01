//! Sounds in memory.

use std::sync::Arc;
use std::time::Duration;

use kira::Frame;
use kira::sound::static_sound::{StaticSoundData, StaticSoundSettings};

use crate::DeviceError;

/// The most samples of a [`Sound`] on each side: ten minutes at 48,000 Hz.
pub const MAX_SAMPLES: usize = 28_800_000;
const RATES: std::ops::RangeInclusive<u32> = 8_000..=192_000;

/// A sound that is ready to be played any number of times. A copy shares its samples.
#[derive(Clone)]
pub struct Sound {
    rate: u32,
    frames: Arc<[Frame]>,
}

impl std::fmt::Debug for Sound {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Sound({} samples at {} Hz)",
            self.frames.len(),
            self.rate
        )
    }
}

fn refuse(reason: &'static str) -> DeviceError {
    DeviceError::InvalidSound { reason }
}

fn number<const N: usize>(bytes: &[u8], at: usize) -> Option<[u8; N]> {
    bytes.get(at..at.checked_add(N)?)?.try_into().ok()
}

/// How a WAV file stores a sample.
#[derive(Clone, Copy)]
enum Form {
    Whole,
    Float,
}

impl Sound {
    /// A sound from left and right samples from -1 to 1. Numbers that are none become silence.
    pub fn stereo(rate: u32, samples: &[[f32; 2]]) -> Result<Sound, DeviceError> {
        Sound::new(rate, samples.len(), samples.iter().copied())
    }

    /// A sound from one row of samples from -1 to 1.
    pub fn mono(rate: u32, samples: Vec<f32>) -> Result<Sound, DeviceError> {
        let count = samples.len();
        Sound::new(rate, count, samples.into_iter().map(|n| [n; 2]))
    }

    fn new(
        rate: u32,
        count: usize,
        samples: impl Iterator<Item = [f32; 2]>,
    ) -> Result<Sound, DeviceError> {
        if !RATES.contains(&rate) {
            return Err(refuse(
                "it has less than 8,000 or more than 192,000 samples a second",
            ));
        }
        if count == 0 {
            return Err(refuse("it is empty"));
        }
        if count > MAX_SAMPLES {
            let (what, limit) = ("samples of a sound", MAX_SAMPLES as u64);
            return Err(DeviceError::LimitExceeded { what, limit });
        }
        let clean = |n: f32| {
            if n.is_finite() {
                n.clamp(-1.0, 1.0)
            } else {
                0.0
            }
        };
        let frames = samples.map(|[left, right]| Frame::new(clean(left), clean(right)));
        Ok(Sound {
            rate,
            frames: frames.collect(),
        })
    }

    /// Reads a WAV file with one or two channels of whole numbers of 8 to 32 bits or of 32-bit
    /// numbers with a point. The host decodes other files and gives the samples.
    pub fn wav(bytes: &[u8]) -> Result<Sound, DeviceError> {
        let is = |at: usize, word: &[u8; 4]| number::<4>(bytes, at).as_ref() == Some(word);
        if !is(0, b"RIFF") || !is(8, b"WAVE") {
            return Err(refuse("it is no WAV file"));
        }
        let mut at = 12;
        let mut format = None;
        // Each part has a name and a length, and an even number of bytes.
        while let Some(length) = number::<4>(bytes, at + 4) {
            let length = u32::from_le_bytes(length) as usize;
            let from = at + 8;
            let Some(end) = from.checked_add(length) else {
                break;
            };
            // Who writes a file while it plays does not know its length yet, and says so.
            let open = length == u32::MAX as usize;
            let end = if open { bytes.len() } else { end };
            let Some(part) = bytes.get(from..end) else {
                return Err(refuse("it is cut off"));
            };
            if is(at, b"fmt ") {
                format = Some(part);
            } else if is(at, b"data") {
                let format = format.ok_or(refuse("its format is missing"))?;
                return Sound::samples(format, part);
            }
            let Some(next) = end.checked_add(length % 2) else {
                break;
            };
            at = next;
        }
        Err(refuse("it has no samples"))
    }

    fn samples(format: &[u8], data: &[u8]) -> Result<Sound, DeviceError> {
        let short = |at| number::<2>(format, at).map(u16::from_le_bytes);
        let cut = refuse("its format is cut off");
        let (Some(kind), Some(channels), Some(bits)) = (short(0), short(2), short(14)) else {
            return Err(cut);
        };
        let rate = number::<4>(format, 4).map(u32::from_le_bytes).ok_or(cut)?;
        // The extended form names the kind further behind.
        let kind = if kind == 0xfffe {
            short(24)
        } else {
            Some(kind)
        };
        let form = match (kind, bits) {
            (Some(1), 8 | 16 | 24 | 32) => Form::Whole,
            (Some(3), 32) => Form::Float,
            _ => {
                return Err(refuse(
                    "its samples are stored in a form that is not supported",
                ));
            }
        };
        if !matches!(channels, 1 | 2) {
            return Err(refuse("it has more than two channels"));
        }
        let wide = usize::from(bits / 8);
        let channels = usize::from(channels);
        let count = data.len() / (wide * channels);
        let sample = |at: usize| -> f32 {
            let own = data.get(at * wide..(at + 1) * wide).unwrap_or_default();
            match (form, own) {
                (Form::Whole, [a]) => (f32::from(*a) - 128.0) / 128.0,
                (Form::Whole, [a, b]) => f32::from(i16::from_le_bytes([*a, *b])) / 32_768.0,
                (Form::Whole, [a, b, c]) => {
                    (i32::from_le_bytes([0, *a, *b, *c]) >> 8) as f32 / 8_388_608.0
                }
                (Form::Whole, [a, b, c, d]) => {
                    i32::from_le_bytes([*a, *b, *c, *d]) as f32 / 2_147_483_648.0
                }
                (Form::Float, [a, b, c, d]) => f32::from_le_bytes([*a, *b, *c, *d]),
                _ => 0.0,
            }
        };
        let frames = (0..count).map(|at| {
            let first = at * channels;
            [sample(first), sample(first + channels - 1)]
        });
        Sound::new(rate, count, frames)
    }

    /// How long it takes at its own pitch.
    pub fn length(&self) -> Duration {
        Duration::from_secs_f64(self.frames.len() as f64 / f64::from(self.rate))
    }

    pub(crate) fn data(&self, settings: StaticSoundSettings) -> StaticSoundData {
        StaticSoundData {
            sample_rate: self.rate,
            frames: Arc::clone(&self.frames),
            settings,
            slice: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A WAV file with one part before its samples that nobody needs.
    fn file(kind: u16, channels: u16, bits: u16, data: &[u8]) -> Vec<u8> {
        let mut all = b"RIFF\0\0\0\0WAVELIST\x03\0\0\0abc\0fmt \x10\0\0\0".to_vec();
        all.extend(kind.to_le_bytes());
        all.extend(channels.to_le_bytes());
        all.extend(48_000_u32.to_le_bytes());
        all.extend([0; 6]);
        all.extend(bits.to_le_bytes());
        all.extend(b"data");
        all.extend((data.len() as u32).to_le_bytes());
        all.extend(data);
        all
    }

    fn read(bytes: &[u8]) -> Vec<[f32; 2]> {
        let sound = Sound::wav(bytes).unwrap();
        sound.frames.iter().map(|f| [f.left, f.right]).collect()
    }

    #[test]
    fn gdv020_wav_files_of_all_forms_are_read() {
        assert_eq!(
            read(&file(1, 1, 8, &[0, 128, 192])),
            [[-1.0; 2], [0.0; 2], [0.5; 2]]
        );
        assert_eq!(read(&file(1, 2, 16, &[0, 64, 0, 192])), [[0.5, -0.5]]);
        assert_eq!(read(&file(1, 1, 24, &[0, 0, 192])), [[-0.5; 2]]);
        assert_eq!(read(&file(1, 1, 32, &[0, 0, 0, 64])), [[0.5; 2]]);
        let floats: Vec<u8> = [0.25_f32, f32::NAN]
            .into_iter()
            .flat_map(f32::to_le_bytes)
            .collect();
        assert_eq!(read(&file(3, 2, 32, &floats)), [[0.25, 0.0]]);
        let one = Sound::mono(8_000, vec![0.0; 4_000]).unwrap();
        assert_eq!(one.length(), Duration::from_millis(500));
    }

    #[test]
    fn gdv021_broken_files_are_refused() {
        let good = file(1, 2, 16, &[0, 64, 0, 192]);
        for end in 0..good.len() {
            let _ = Sound::wav(&good[..end]);
        }
        for at in 0..good.len() {
            for value in [0, 1, 127, 255] {
                let mut other = good.clone();
                other[at] = value;
                let _ = Sound::wav(&other);
            }
        }
        let code = |bytes: &[u8]| Sound::wav(bytes).unwrap_err().code();
        assert_eq!(code(b"OggS"), "invalid_sound");
        assert_eq!(code(&file(1, 6, 16, &[0; 12])), "invalid_sound");
        assert_eq!(code(&file(85, 2, 16, &[0; 4])), "invalid_sound");
        assert_eq!(code(&file(1, 2, 16, &[])), "invalid_sound");
        assert!(Sound::mono(1, vec![0.0]).is_err());
        // Half of a sound is no sound, but one whose length was not known yet is.
        assert_eq!(code(&good[..good.len() - 1]), "invalid_sound");
        let mut open = good.clone();
        let at = good.len() - 8;
        open[at..at + 4].fill(255);
        assert_eq!(read(&open), read(&good));
    }
}
