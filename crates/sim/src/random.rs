//! Seeded chance: one independent stream for each purpose.

use std::collections::BTreeMap;

use crate::Digest;

/// A stream of numbers that depends on its seed alone (*xoshiro256\*\**). It is not fit for secrets.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Random([u64; 4]);

impl Random {
    /// The stream of `seed`.
    pub fn new(seed: u64) -> Random {
        // *SplitMix64* spreads the seed, as the authors of xoshiro advise.
        let mut state = seed;
        Random(std::array::from_fn(|_| {
            state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = state;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            z ^ (z >> 31)
        }))
    }

    /// The next whole number.
    pub fn next_u64(&mut self) -> u64 {
        let s = &mut self.0;
        let result = s[1].wrapping_mul(5).rotate_left(7).wrapping_mul(9);
        let t = s[1] << 17;
        s[2] ^= s[0];
        s[3] ^= s[1];
        s[1] ^= s[2];
        s[0] ^= s[3];
        s[2] ^= t;
        s[3] = s[3].rotate_left(45);
        result
    }

    /// A number from 0 up to, but not including, 1.
    pub fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// A number from `low` up to `high`. Ends that are not finite or not in order give `low`.
    pub fn range(&mut self, low: f64, high: f64) -> f64 {
        let unit = self.unit();
        let width = high - low;
        if width.is_finite() && width > 0.0 {
            low + unit * width
        } else {
            low
        }
    }

    /// A whole number below `end`, each equally likely; 0 if `end` is 0.
    pub fn below(&mut self, end: u64) -> u64 {
        if end == 0 {
            return 0;
        }
        // Numbers above the last full multiple would favour the small ones.
        let limit = u64::MAX - u64::MAX % end;
        loop {
            let n = self.next_u64();
            if n < limit {
                return n % end;
            }
        }
    }

    /// True with this probability, from 0 (never) to 1 (always).
    pub fn chance(&mut self, probability: f64) -> bool {
        self.unit() < probability
    }

    /// One of the items.
    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> Option<&'a T> {
        let at = self.below(items.len() as u64);
        items.get(usize::try_from(at).ok()?)
    }
}

/// The streams of a run, one for each purpose, so that one more number for the weather does not
/// change the arrivals.
#[derive(Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Streams {
    seed: u64,
    streams: BTreeMap<String, Random>,
}

impl Streams {
    pub(crate) fn new(seed: u64) -> Streams {
        Streams {
            seed,
            streams: BTreeMap::new(),
        }
    }

    pub(crate) fn seed(&self) -> u64 {
        self.seed
    }

    /// The stream of `purpose`.
    pub fn stream(&mut self, purpose: &str) -> &mut Random {
        let seed = self.seed;
        self.streams.entry(purpose.to_owned()).or_insert_with(|| {
            let mut digest = Digest::default();
            digest.u64(seed);
            digest.text(purpose);
            Random::new(digest.value())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Random, Streams};

    #[test]
    fn hds030_a_purpose_has_a_stream_of_its_own() {
        let mut one = Streams::new(5);
        let mut other = Streams::new(5);
        // The other run draws for the weather in between.
        let a: Vec<u64> = (0..4).map(|_| one.stream("arrivals").next_u64()).collect();
        let b: Vec<u64> = (0..4)
            .map(|_| {
                other.stream("weather").next_u64();
                other.stream("arrivals").next_u64()
            })
            .collect();
        assert_eq!(a, b);
        assert_ne!(Streams::new(6).stream("arrivals").next_u64(), a[0]);
    }

    #[test]
    fn hds031_numbers_stay_in_their_range() {
        let mut r = Random::new(1);
        let mut seen = [0u32; 5];
        for _ in 0..5_000 {
            let unit = r.unit();
            assert!((0.0..1.0).contains(&unit));
            assert!((-2.0..3.0).contains(&r.range(-2.0, 3.0)));
            seen[r.below(5) as usize] += 1;
        }
        assert!(seen.iter().all(|n| (850..1150).contains(n)), "{seen:?}");
        assert_eq!(r.below(0), 0);
        assert_eq!(r.range(1.0, f64::NAN), 1.0);
        assert_eq!(r.range(4.0, 2.0), 4.0);
        assert_eq!(r.pick::<u8>(&[]), None);
        assert!(!r.chance(0.0) && r.chance(1.0) && !r.chance(f64::NAN));
    }
}
