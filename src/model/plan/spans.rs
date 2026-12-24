//! The days that tasks take, and which of many ranges reach into a shown one.

use super::{Kind, Scheduled};
use crate::model::time::DAY_MS;

/// The first day of a task and the day after its last one, as day numbers of the zone. A
/// milestone takes the day it is on. `None` without a time.
pub fn days_of(task: &Scheduled) -> Option<[i64; 2]> {
    let span = task.span?;
    let first = span.start_ms.div_euclid(DAY_MS);
    let last = if task.kind == Kind::Milestone {
        first
    } else {
        // The end is excluded: a task that ends at midnight does not touch the new day.
        (span.end_ms - 1).div_euclid(DAY_MS).max(first)
    };
    Some([first, last + 1])
}

/// The first and the last day that any task takes, as day numbers of the zone, both included.
/// A milestone after all bars, or without any bar, counts with the day it is on. `None` where no
/// task has a time.
pub fn plan_days(schedule: &[Scheduled]) -> Option<[i64; 2]> {
    let days = schedule.iter().filter_map(days_of);
    let whole = days.reduce(|a, b| [a[0].min(b[0]), a[1].max(b[1])]);
    whole.map(|[first, after]| [first, after - 1])
}

/// Ranges arranged so that those of a shown range are found without reading all, also when a
/// long one began far before.
#[derive(Clone, Debug, Default)]
pub struct Spans {
    /// Start, excluded end and what it is, by start, longer first, then by what it is.
    items: Vec<(i64, i64, usize)>,
    /// A binary tree over the items: node 1 is the root, node `n` has `2n` and `2n + 1` below
    /// it, the items stand from node `width` on. Each node has the latest end below it.
    latest: Vec<i64>,
    width: usize,
}

impl Spans {
    /// Keeps the ranges `(start, end, what)`.
    pub fn new(mut items: Vec<(i64, i64, usize)>) -> Spans {
        items.sort_by_key(|&(start, end, what)| (start, -end, what));
        let width = items.len().next_power_of_two();
        let mut latest = vec![i64::MIN; 2 * width];
        for (at, &(_, end, _)) in items.iter().enumerate() {
            latest[width + at] = end;
        }
        for node in (1..width).rev() {
            latest[node] = latest[2 * node].max(latest[2 * node + 1]);
        }
        Spans {
            items,
            latest,
            width,
        }
    }

    /// The ranges that reach into `from` to `to`, in their order.
    pub fn overlapping(&self, from: i64, to: i64) -> Vec<(i64, i64, usize)> {
        let after = self.items.partition_point(|&(start, ..)| start < to);
        let mut out = Vec::new();
        // Nodes with the first item and the number of items below them.
        let mut open = vec![(1, 0, self.width)];
        while let Some((node, first, count)) = open.pop() {
            if first >= after || self.latest.get(node).is_none_or(|&end| end <= from) {
                continue;
            }
            if count == 1 {
                out.push(self.items[first]);
                continue;
            }
            let half = count / 2;
            // The left one is taken first, so that the order stays.
            open.push((2 * node + 1, first + half, half));
            open.push((2 * node, first, half));
        }
        out
    }

    /// The first start and the latest end.
    pub fn extent(&self) -> Option<[i64; 2]> {
        Some([self.items.first()?.0, *self.latest.get(1)?])
    }
}
