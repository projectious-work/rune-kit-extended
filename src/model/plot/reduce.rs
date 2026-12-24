//! Reduction of long lines: at most four samples per column (`RKA-032`).

use super::types::{Sample, Window};

/// What one column keeps while the samples pass: enough to answer either "all of at most four"
/// or "first, last, lowest and highest".
#[derive(Clone, Copy)]
struct Column {
    number: u32,
    count: usize,
    few: [usize; 4],
    first: usize,
    last: usize,
    low: (f64, usize),
    high: (f64, usize),
}

impl Column {
    fn new(number: u32, index: usize, y: f64) -> Column {
        Column {
            number,
            count: 1,
            few: [index; 4],
            first: index,
            last: index,
            low: (y, index),
            high: (y, index),
        }
    }

    /// Adds the samples of `other`, all of the same column; ties go to the earlier sample.
    fn merge(&mut self, other: &Column) {
        for (slot, &index) in (self.count..4).zip(&other.few[..other.count.min(4)]) {
            self.few[slot] = index;
        }
        self.count += other.count;
        self.first = self.first.min(other.first);
        self.last = self.last.max(other.last);
        if other.low.0 < self.low.0 || (other.low.0 == self.low.0 && other.low.1 < self.low.1) {
            self.low = other.low;
        }
        if other.high.0 > self.high.0 || (other.high.0 == self.high.0 && other.high.1 < self.high.1)
        {
            self.high = other.high;
        }
    }

    /// The indices the column keeps, ascending.
    fn keep(&self, into: &mut Vec<usize>) {
        let mut kept = if self.count <= 4 {
            self.few
        } else {
            [self.first, self.last, self.low.1, self.high.1]
        };
        let n = self.count.min(4);
        kept[..n].sort_unstable();
        for (i, &index) in kept[..n].iter().enumerate() {
            if i == 0 || kept[i - 1] != index {
                into.push(index);
            }
        }
    }
}

/// The columns that hold present samples, ascending. `place` gives how far along the window a
/// present sample inside it is, and its value. Ordered data fills each column in one go; other
/// data is sorted and merged afterwards.
fn fill(
    samples: &[Sample],
    columns: u32,
    place: impl Fn(&Sample) -> Option<(f64, f64)>,
) -> Vec<Column> {
    let mut filled: Vec<Column> = Vec::new();
    let mut ordered = true;
    for (index, sample) in samples.iter().enumerate() {
        let Some((along, y)) = place(sample) else {
            continue;
        };
        // The window's end belongs to the last column.
        let number = ((along * f64::from(columns)) as u32).min(columns - 1);
        let new = Column::new(number, index, y);
        match filled.last_mut() {
            Some(column) if column.number == number => column.merge(&new),
            last => {
                ordered &= last.is_none_or(|column| column.number < number);
                filled.push(new);
            }
        }
    }
    if !ordered {
        filled.sort_by_key(|c| c.number);
        filled.dedup_by(|later, earlier| {
            let same = later.number == earlier.number;
            if same {
                earlier.merge(later);
            }
            same
        });
    }
    filled
}

/// The indices of the samples that stand for `samples` in `window`, drawn `columns` wide, in
/// ascending order: per column every present sample if there are at most four, otherwise the
/// first, the last, the lowest and the highest; and, between two of them with a gap between, the
/// first missing sample of the gap.
pub fn reduce_line(samples: &[Sample], window: Window, columns: u32) -> Vec<usize> {
    let width = window.end() - window.start();
    reduce(
        samples,
        columns,
        |s| {
            let y = s.y.filter(|_| window.contains(s.x))?;
            Some(((s.x - window.start()) / width, y))
        },
        |s| s.y.is_none(),
    )
}

/// [`reduce_line`] for any scale: `place` as for `fill`, `gap` says which samples interrupt a
/// line.
pub(super) fn reduce(
    samples: &[Sample],
    columns: u32,
    place: impl Fn(&Sample) -> Option<(f64, f64)>,
    gap: impl Fn(&Sample) -> bool,
) -> Vec<usize> {
    if columns == 0 {
        return Vec::new();
    }
    let mut present = Vec::new();
    for column in fill(samples, columns, place) {
        column.keep(&mut present);
    }
    present.sort_unstable();
    let mut kept = Vec::with_capacity(present.len());
    for (i, &index) in present.iter().enumerate() {
        if let Some(&before) = present[..i].last() {
            kept.extend((before + 1..index).find(|&k| gap(&samples[k])));
        }
        kept.push(index);
    }
    kept
}
