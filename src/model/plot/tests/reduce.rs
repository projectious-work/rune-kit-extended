//! Reduction of long lines (J2).

use super::support::{samples, window};
use crate::model::plot::{Sample, reduce_line};

#[test]
fn few_samples_all_come_back() {
    let s: Vec<Sample> = (0..30)
        .map(|i| Sample {
            x: f64::from(i),
            y: Some(f64::from(i % 7)),
        })
        .collect();
    assert_eq!(
        reduce_line(&s, window(0.0, 29.0), 100),
        (0..30).collect::<Vec<_>>()
    );
    assert_eq!(reduce_line(&s, window(0.0, 29.0), 0), Vec::<usize>::new());
    assert_eq!(reduce_line(&[], window(0.0, 29.0), 10), Vec::<usize>::new());
}

#[test]
fn first_last_min_and_max_each_once_and_earliest() {
    let y = [5.0, 9.0, 1.0, 9.0, 1.0, 4.0];
    let s: Vec<Sample> = y
        .iter()
        .enumerate()
        .map(|(i, &y)| Sample {
            x: i as f64,
            y: Some(y),
        })
        .collect();
    assert_eq!(reduce_line(&s, window(0.0, 5.0), 1), vec![0, 1, 2, 5]);
}

#[test]
fn only_the_window_and_its_end_in_the_last_column() {
    let s = samples(&[
        (-1.0, Some(0.0)),
        (0.0, Some(0.0)),
        (10.0, Some(1.0)),
        (11.0, None),
    ]);
    assert_eq!(reduce_line(&s, window(0.0, 10.0), 2), vec![1, 2]);
}

#[test]
fn the_first_missing_sample_of_a_gap_is_kept() {
    let s = samples(&[
        (0.0, Some(1.0)),
        (1.0, None),
        (2.0, None),
        (3.0, Some(2.0)),
        (4.0, None),
    ]);
    assert_eq!(reduce_line(&s, window(0.0, 4.0), 10), vec![0, 1, 3]);
}

/// A small generator with a fixed seed; the test needs variety, not quality.
struct Random(u64);

impl Random {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
}

/// The rules of `reduction`, written out without the shortcuts of the implementation.
fn expected(s: &[Sample], start: f64, end: f64, columns: u32) -> Vec<usize> {
    let mut kept = Vec::new();
    for column in 0..columns {
        let in_column: Vec<usize> = (0..s.len())
            .filter(|&i| s[i].y.is_some() && s[i].x >= start && s[i].x <= end)
            .filter(|&i| {
                let c = ((s[i].x - start) / (end - start) * f64::from(columns)).floor() as u32;
                c.min(columns - 1) == column
            })
            .collect();
        if in_column.len() <= 4 {
            kept.extend(in_column);
            continue;
        }
        let y = |i: &usize| s[*i].y.unwrap();
        let low = in_column.iter().map(y).fold(f64::INFINITY, f64::min);
        let high = in_column.iter().map(y).fold(f64::NEG_INFINITY, f64::max);
        let mut four = vec![
            in_column[0],
            in_column[in_column.len() - 1],
            *in_column.iter().find(|&i| y(i) == low).unwrap(),
            *in_column.iter().find(|&i| y(i) == high).unwrap(),
        ];
        four.sort_unstable();
        four.dedup();
        kept.extend(four);
    }
    kept.sort_unstable();
    let gaps: Vec<usize> = kept
        .windows(2)
        .filter_map(|p| (p[0] + 1..p[1]).find(|&i| s[i].y.is_none()))
        .collect();
    kept.extend(gaps);
    kept.sort_unstable();
    kept
}

#[test]
fn random_series_follow_every_rule() {
    let mut random = Random(7);
    for round in 0..500 {
        let n = random.below(80) as usize;
        let mut x = -5.0;
        let mut s: Vec<Sample> = (0..n)
            .map(|_| {
                x += random.below(3) as f64;
                let y = (random.below(5) > 0).then(|| random.below(6) as f64);
                Sample { x, y }
            })
            .collect();
        // The function accepts any order, so some rounds give it one.
        if round % 5 == 0 && n > 1 {
            s.swap(0, n - 1);
        }
        let columns = random.below(12) as u32 + 1;
        assert_eq!(
            reduce_line(&s, window(0.0, 60.0), columns),
            expected(&s, 0.0, 60.0, columns),
            "round {round}: {columns} columns of {s:?}"
        );
    }
}
