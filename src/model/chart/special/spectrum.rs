//! How strong each frequency is over time.

use std::f64::consts::PI;

use super::{Field, limit};
use crate::model::base::ModelError;

/// The most samples, and the longest piece.
const SAMPLES: usize = 2_000_000;
const LONGEST: usize = 256;
/// The most pieces of time.
const PIECES: usize = 150;
/// The faintest level that is told apart, in decibels below a full tone.
const FLOOR: f64 = -120.0;

/// The Fourier transform of as many complex numbers as a power of two, in place.
fn transform(re: &mut [f64], im: &mut [f64]) {
    let count = re.len();
    let bits = count.trailing_zeros();
    for i in 0..count {
        let j = i.reverse_bits() >> (usize::BITS - bits);
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut size = 2;
    while size <= count {
        let half = size / 2;
        for start in (0..count).step_by(size) {
            for k in 0..half {
                let (sin, cos) = (-2.0 * PI * k as f64 / size as f64).sin_cos();
                let (a, b) = (start + k, start + k + half);
                let (x, y) = (re[b] * cos - im[b] * sin, re[b] * sin + im[b] * cos);
                (re[b], im[b]) = (re[a] - x, im[a] - y);
                (re[a], im[a]) = (re[a] + x, im[a] + y);
            }
        }
        size *= 2;
    }
}

/// How strong each frequency of `samples` is over time, in decibels: 0 for a sine wave of
/// amplitude 1. `rate` is the number of samples per second and `window` the number of samples of
/// one piece: a power of two from 8 to 256. The pieces overlap by at least half, or have gaps
/// between them where there are more than 150; each is weighted by a Hann window. The field has
/// seconds along x, at the middle of each piece, and hertz along y. A level below -120 is -120.
///
/// # Errors
///
/// [`ModelError::InvalidDomain`] for another window, a rate that is not above zero or samples for
/// fewer than two pieces, [`ModelError::NonFinite`] and [`ModelError::LimitExceeded`].
pub fn spectrogram(samples: &[f64], rate: f64, window: usize) -> Result<Field, ModelError> {
    limit(samples.len(), SAMPLES, "special.samples")?;
    let size = window.is_power_of_two() && (8..=LONGEST).contains(&window);
    if !size || !rate.is_finite() || rate <= 0.0 || samples.len() < window + window / 2 {
        return Err(ModelError::InvalidDomain);
    }
    if let Some(index) = samples.iter().position(|v| !v.is_finite()) {
        return Err(ModelError::NonFinite { index });
    }
    let room = samples.len() - window;
    let step = (window / 2).max(room.div_ceil(PIECES - 1));
    let starts: Vec<usize> = (0..=room).step_by(step).collect();
    if starts.len() < 2 {
        return Err(ModelError::InvalidDomain);
    }
    let hann: Vec<f64> = (0..window)
        .map(|i| 0.5 - 0.5 * (2.0 * PI * i as f64 / window as f64).cos())
        .collect();
    // A sine wave of amplitude 1 puts half of the window's sum into its frequency.
    let full = hann.iter().sum::<f64>() / 2.0;
    let rows = window / 2 + 1;
    let mut values = vec![None; rows * starts.len()];
    for (column, &start) in starts.iter().enumerate() {
        let piece = &samples[start..start + window];
        let mut re: Vec<f64> = piece.iter().zip(&hann).map(|(v, w)| v * w).collect();
        let mut im = vec![0.0; window];
        transform(&mut re, &mut im);
        for row in 0..rows {
            let size = re[row].hypot(im[row]) / full;
            let level = (20.0 * size.log10()).max(FLOOR);
            values[row * starts.len() + column] = Some((level * 100.0).round() / 100.0);
        }
    }
    let middle = |&start: &usize| (start as f64 + window as f64 / 2.0) / rate;
    let x = starts.iter().map(middle).collect();
    let y = (0..rows).map(|row| row as f64 * rate / window as f64);
    Field::new(x, y.collect(), values)
}
