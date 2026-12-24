//! `Samples`: the values of a series, shared without a copy until they are appended to
//! (`live-charts`). Appended samples are ordered by `x` and have facts for each block of them, so
//! that the reach of any stretch is found without reading it whole (`LIV-006`).

// Without charts nothing appends.
#![cfg_attr(not(feature = "charts-core"), allow(dead_code))]

use std::collections::BTreeSet;
use std::fmt;
use std::ops::{Deref, Range};
use std::sync::Arc;

use super::types::Sample;

/// The samples of one block.
const BLOCK: usize = 256;

/// The samples of a series, read as a slice. Cloning shares them.
#[derive(Clone)]
pub struct Samples(Repr);

#[derive(Clone)]
enum Repr {
    /// The host's own slice.
    Shared(Arc<[Sample]>),
    /// Samples that have been appended to, from `start` of the held ones on.
    Grown {
        held: Arc<Held>,
        start: usize,
        /// How many samples were dropped from the front so far.
        dropped: u64,
    },
}

#[derive(Clone, Default)]
struct Held {
    data: Vec<Sample>,
    /// The facts of the samples from `i * BLOCK` on.
    blocks: Vec<Facts>,
    /// Blocks before `shifted` in which a sample was replaced.
    replaced: BTreeSet<usize>,
    /// The first position from which the blocks are out of date.
    shifted: Option<usize>,
}

/// What is known about a stretch of samples. Positions count from its owner's first sample.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Facts {
    /// Samples with a value.
    pub(crate) present: usize,
    /// Samples without one.
    pub(crate) missing: usize,
    /// Values of zero or below.
    pub(crate) nonpositive: usize,
    /// The lowest value and the first sample with it.
    pub(crate) low: Option<(f64, usize)>,
    /// The highest value and the first sample with it.
    pub(crate) high: Option<(f64, usize)>,
    /// The lowest value above zero.
    pub(crate) least_positive: Option<f64>,
    /// The first sample with a value.
    pub(crate) first: Option<usize>,
    /// The last one.
    pub(crate) last: Option<usize>,
}

fn least(a: Option<f64>, b: Option<f64>) -> Option<f64> {
    match (a, b) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    }
}

impl Facts {
    fn add(&mut self, at: usize, sample: Sample) {
        let Some(y) = sample.y else {
            self.missing += 1;
            return;
        };
        self.present += 1;
        if y > 0.0 {
            self.least_positive = least(self.least_positive, Some(y));
        } else {
            self.nonpositive += 1;
        }
        if self.low.is_none_or(|(low, _)| y < low) {
            self.low = Some((y, at));
        }
        if self.high.is_none_or(|(high, _)| y > high) {
            self.high = Some((y, at));
        }
        self.first = self.first.or(Some(at));
        self.last = Some(at);
    }

    /// Adds the facts of a later stretch.
    fn join(&mut self, later: &Facts) {
        self.present += later.present;
        self.missing += later.missing;
        self.nonpositive += later.nonpositive;
        self.least_positive = least(self.least_positive, later.least_positive);
        if later
            .low
            .is_some_and(|l| self.low.is_none_or(|s| l.0 < s.0))
        {
            self.low = later.low;
        }
        if later
            .high
            .is_some_and(|l| self.high.is_none_or(|s| l.0 > s.0))
        {
            self.high = later.high;
        }
        self.first = self.first.or(later.first);
        self.last = later.last.or(self.last);
    }

    /// The same facts with positions `by` earlier.
    fn earlier(mut self, by: usize) -> Facts {
        let back = |at: usize| at.saturating_sub(by);
        self.low = self.low.map(|(y, at)| (y, back(at)));
        self.high = self.high.map(|(y, at)| (y, back(at)));
        self.first = self.first.map(back);
        self.last = self.last.map(back);
        self
    }

    fn of(data: &[Sample], range: Range<usize>) -> Facts {
        let mut facts = Facts::default();
        for at in range {
            facts.add(at, data[at]);
        }
        facts
    }
}

/// What a sample did to the series it was put into.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Put {
    /// It is new, at this position.
    Added(usize),
    /// It took the place of the sample at this position.
    Replaced(usize),
}

impl Samples {
    fn start(&self) -> usize {
        match &self.0 {
            Repr::Shared(_) => 0,
            Repr::Grown { start, .. } => *start,
        }
    }

    /// Whether the samples are ordered and have facts.
    pub(crate) fn is_indexed(&self) -> bool {
        matches!(self.0, Repr::Grown { .. })
    }

    /// How many samples have been dropped from the front.
    pub(crate) fn dropped(&self) -> u64 {
        match &self.0 {
            Repr::Shared(_) => 0,
            Repr::Grown { dropped, .. } => *dropped,
        }
    }

    /// The positions whose `x` lies from `low` to `high`, for samples ordered by `x`.
    pub(crate) fn between(&self, low: f64, high: f64) -> Range<usize> {
        let from = self.partition_point(|s| s.x < low);
        let to = self.partition_point(|s| s.x <= high);
        from..to.max(from)
    }

    /// Where the samples in `x` from `low` to `high` can be: all of them, unless the samples are
    /// known to be ordered.
    pub(crate) fn near(&self, low: f64, high: f64) -> Range<usize> {
        if self.is_indexed() {
            self.between(low, high)
        } else {
            0..self.len()
        }
    }

    /// Makes the samples ready to be appended to, which copies them once. The caller has checked
    /// that they are ordered by `x`. Returns the samples read.
    pub(crate) fn grow(&mut self) -> usize {
        if self.is_indexed() {
            return 0;
        }
        let data = self.to_vec();
        let read = data.len();
        let blocks = (0..read)
            .step_by(BLOCK)
            .map(|from| Facts::of(&data, from..(from + BLOCK).min(read)))
            .collect();
        let held = Held {
            data,
            blocks,
            ..Held::default()
        };
        self.0 = Repr::Grown {
            held: Arc::new(held),
            start: 0,
            dropped: 0,
        };
        read
    }

    /// Puts a sample in its place: instead of the last one at its `x`, or between the others.
    /// The facts are out of date until [`Samples::settle`]. `None` before [`Samples::grow`].
    pub(crate) fn put(&mut self, sample: Sample) -> Option<Put> {
        let Repr::Grown { held, start, .. } = &mut self.0 else {
            return None;
        };
        let held = Arc::make_mut(held);
        let live = &held.data[*start..];
        // The newest sample is the common case.
        let after = match live.last() {
            Some(last) if sample.x > last.x => live.len(),
            _ => live.partition_point(|s| s.x <= sample.x),
        };
        let same = after > 0 && live[after - 1].x == sample.x;
        let at = *start + after - usize::from(same);
        if same {
            held.data[at] = sample;
            held.replaced.insert(at / BLOCK);
            return Some(Put::Replaced(at - *start));
        }
        held.data.insert(at, sample);
        held.shifted = Some(held.shifted.map_or(at, |before| before.min(at)));
        Some(Put::Added(at - *start))
    }

    /// Adds a sample after all others, also at an `x` that is there; for derived samples such
    /// as the corners of a step.
    pub(crate) fn push(&mut self, sample: Sample) {
        if let Repr::Grown { held, .. } = &mut self.0 {
            let held = Arc::make_mut(held);
            let at = held.data.len();
            held.data.push(sample);
            held.shifted = Some(held.shifted.map_or(at, |before| before.min(at)));
        }
    }

    /// Removes the samples from the first one whose `x` is at least `x`.
    pub(crate) fn cut(&mut self, x: f64) {
        if let Repr::Grown { held, start, .. } = &mut self.0 {
            let held = Arc::make_mut(held);
            let at = *start + held.data[*start..].partition_point(|s| s.x < x);
            held.data.truncate(at);
            held.shifted = Some(held.shifted.map_or(at, |before| before.min(at)));
        }
    }

    /// Brings the facts up to date. Returns the samples read.
    pub(crate) fn settle(&mut self) -> usize {
        let Repr::Grown { held, .. } = &mut self.0 else {
            return 0;
        };
        if held.shifted.is_none() && held.replaced.is_empty() {
            return 0;
        }
        let held = Arc::make_mut(held);
        let len = held.data.len();
        let mut read = 0;
        let kept = held.shifted.map_or(held.blocks.len(), |at| at / BLOCK);
        for block in std::mem::take(&mut held.replaced) {
            if block < kept {
                let range = block * BLOCK..((block + 1) * BLOCK).min(len);
                read += range.len();
                held.blocks[block] = Facts::of(&held.data, range);
            }
        }
        if held.shifted.take().is_some() {
            held.blocks.truncate(kept);
            for from in (kept * BLOCK..len).step_by(BLOCK) {
                let range = from..(from + BLOCK).min(len);
                read += range.len();
                held.blocks.push(Facts::of(&held.data, range));
            }
        }
        read
    }

    /// Keeps the last `keep` samples and returns how many went.
    pub(crate) fn trim(&mut self, keep: usize) -> usize {
        let gone = self.len().saturating_sub(keep);
        let Repr::Grown {
            held,
            start,
            dropped,
        } = &mut self.0
        else {
            return 0;
        };
        *start += gone;
        *dropped += gone as u64;
        // Now and then, so that each sample is moved a few times at most.
        if *start >= BLOCK.max(held.data.len() / 4) {
            let held = Arc::make_mut(held);
            let blocks = *start / BLOCK;
            let by = blocks * BLOCK;
            held.data.drain(..by);
            held.blocks.drain(..blocks);
            for facts in &mut held.blocks {
                *facts = facts.earlier(by);
            }
            *start -= by;
        }
        gone
    }

    /// The facts of the samples at `range`, and how many samples and blocks were read. Without
    /// facts for blocks every sample of the range is read.
    pub(crate) fn facts(&self, range: Range<usize>) -> (Facts, usize) {
        let range = range.start.min(self.len())..range.end.min(self.len());
        let start = self.start();
        let Repr::Grown { held, .. } = &self.0 else {
            let read = range.len();
            return (Facts::of(self, range), read);
        };
        let (from, to) = (start + range.start, start + range.end.max(range.start));
        // The blocks that lie in the range as a whole.
        let first = from.div_ceil(BLOCK);
        let end = (to / BLOCK).max(first);
        let head = from..(first * BLOCK).min(to);
        let tail = (end * BLOCK).clamp(head.end, to)..to;
        let mut facts = Facts::of(&held.data, head.clone());
        for block in held.blocks.get(first..end).unwrap_or_default() {
            facts.join(block);
        }
        facts.join(&Facts::of(&held.data, tail.clone()));
        let read = head.len() + tail.len() + (end - first);
        (facts.earlier(start), read)
    }
}

impl Deref for Samples {
    type Target = [Sample];

    fn deref(&self) -> &[Sample] {
        match &self.0 {
            Repr::Shared(samples) => samples,
            Repr::Grown { held, start, .. } => &held.data[*start..],
        }
    }
}

impl fmt::Debug for Samples {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&**self, f)
    }
}

impl PartialEq for Samples {
    fn eq(&self, other: &Samples) -> bool {
        **self == **other
    }
}

impl From<Arc<[Sample]>> for Samples {
    fn from(samples: Arc<[Sample]>) -> Samples {
        Samples(Repr::Shared(samples))
    }
}

impl From<Vec<Sample>> for Samples {
    fn from(samples: Vec<Sample>) -> Samples {
        Samples(Repr::Shared(samples.into()))
    }
}

impl From<&[Sample]> for Samples {
    fn from(samples: &[Sample]) -> Samples {
        Samples(Repr::Shared(samples.into()))
    }
}

impl<const N: usize> From<[Sample; N]> for Samples {
    fn from(samples: [Sample; N]) -> Samples {
        Samples(Repr::Shared(Arc::from(samples)))
    }
}

impl FromIterator<Sample> for Samples {
    fn from_iter<I: IntoIterator<Item = Sample>>(samples: I) -> Samples {
        Samples(Repr::Shared(samples.into_iter().collect()))
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn sample(x: f64, y: f64) -> Sample {
        Sample { x, y: Some(y) }
    }

    /// Every stretch must have the facts that reading it gives.
    fn agrees(samples: &Samples) {
        let n = samples.len();
        for range in [0..n, 1..n, 0..n / 2, n / 3..n, 300..700, 255..257, n..n] {
            let cut = range.start.min(n)..range.end.min(n);
            let plain = Facts::of(samples, cut.start..cut.end.max(cut.start));
            assert_eq!(samples.facts(range.clone()).0, plain, "{range:?}");
        }
    }

    #[test]
    fn liv006_facts_stay_right_through_puts_and_trims() {
        let mut samples = Samples::from(Vec::new());
        samples.grow();
        for i in 0..5_000_u32 {
            let y = f64::from((i * 7919) % 1009) - 500.0;
            assert_eq!(
                samples.put(sample(f64::from(i), y)),
                Some(Put::Added(samples.len() - 1))
            );
            if i % 97 == 0 && i > 600 {
                // A correction and a late sample.
                samples.put(sample(f64::from(i - 500), 900.0));
                samples.put(sample(f64::from(i - 300) + 0.5, -900.0));
            }
            if i % 13 == 0 {
                samples.settle();
                samples.trim(1_500);
            }
            if i % 631 == 0 {
                samples.settle();
                agrees(&samples);
            }
        }
        samples.settle();
        agrees(&samples);
        assert!(samples.len() <= 1_513);
        assert!(samples.windows(2).all(|p| p[0].x < p[1].x));
    }

    #[test]
    fn liv002_a_known_x_replaces_and_the_host_keeps_its_slice() {
        let own: Arc<[Sample]> = Arc::from([sample(1.0, 1.0), sample(1.0, 2.0)]);
        let mut samples = Samples::from(Arc::clone(&own));
        assert_eq!(samples.put(sample(0.0, 0.0)), None);
        assert_eq!(samples.grow(), 2);
        assert_eq!(samples.put(sample(1.0, 3.0)), Some(Put::Replaced(1)));
        assert_eq!(samples.put(sample(0.0, 0.0)), Some(Put::Added(0)));
        assert_eq!(samples[2], sample(1.0, 3.0));
        assert_eq!(own[1], sample(1.0, 2.0));
    }
}
