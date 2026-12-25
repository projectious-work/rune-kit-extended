//! Quartiles, whiskers and outliers of a box plot (`STA-020`, `STA-021`).

use std::collections::HashSet;
use std::sync::Arc;

use super::{GROUPS, Reading, limit};
use crate::model::base::{Id, ModelError};

/// The reach of the whiskers in interquartile ranges.
const REACH: f64 = 1.5;

/// The values of one category of a box plot.
#[derive(Clone, Debug)]
pub struct BoxGroup {
    /// Its identity, unique within its chart.
    pub id: Id,
    /// Its name.
    pub title: String,
    /// Its values as the host has them.
    pub values: Arc<[Option<f64>]>,
}

impl BoxGroup {
    /// A group of values.
    pub fn new(
        id: Id,
        title: impl Into<String>,
        values: impl Into<Arc<[Option<f64>]>>,
    ) -> BoxGroup {
        BoxGroup {
            id,
            title: title.into(),
            values: values.into(),
        }
    }
}

/// Where the box and whiskers of a group with values stand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spread {
    /// The smallest value within reach below the box.
    pub low: f64,
    /// The lower quartile.
    pub q1: f64,
    /// The median.
    pub median: f64,
    /// The upper quartile.
    pub q3: f64,
    /// The largest value within reach above the box.
    pub high: f64,
}

/// The numbers of one group.
#[derive(Clone, Debug, PartialEq)]
pub struct BoxFigures {
    /// The group.
    pub id: Id,
    /// Its name.
    pub title: String,
    /// Finite values.
    pub count: usize,
    /// Missing values.
    pub missing: usize,
    /// Values that are not finite.
    pub not_finite: usize,
    /// `None` without a finite value.
    pub spread: Option<Spread>,
    /// The values beyond the whiskers' reach, ascending.
    pub outliers: Vec<f64>,
}

/// The quantile `p` of ordered values by linear interpolation: at `h = (n - 1) p`, counted from
/// 0, the value between those at `floor h` and the next.
pub(in crate::model::chart) fn quantile(sorted: &[f64], p: f64) -> f64 {
    let h = (sorted.len() - 1) as f64 * p;
    let at = h.floor() as usize;
    let next = (at + 1).min(sorted.len() - 1);
    let share = h - h.floor();
    // Weighted, so that values far apart do not overflow.
    sorted[at] * (1.0 - share) + sorted[next] * share
}

fn spread(sorted: &[f64]) -> Option<(Spread, Vec<f64>)> {
    if sorted.is_empty() {
        return None;
    }
    let (q1, median, q3) = (
        quantile(sorted, 0.25),
        quantile(sorted, 0.5),
        quantile(sorted, 0.75),
    );
    let reach = REACH * (q3 - q1);
    let first = sorted.partition_point(|&v| v < q1 - reach);
    let end = sorted.partition_point(|&v| v <= q3 + reach);
    let spread = Spread {
        low: sorted.get(first).copied().unwrap_or(q1),
        q1,
        median,
        q3,
        high: end.checked_sub(1).map_or(q3, |i| sorted[i]),
    };
    let outliers = sorted[..first].iter().chain(&sorted[end..]).copied();
    Some((spread, outliers.collect()))
}

fn group(group: &BoxGroup) -> BoxFigures {
    let readings = || group.values.iter().map(|&v| Reading::of(v));
    let mut sorted: Vec<f64> = readings().filter_map(Reading::value).collect();
    sorted.sort_by(f64::total_cmp);
    let (spread, outliers) = match spread(&sorted) {
        Some((spread, outliers)) => (Some(spread), outliers),
        None => (None, Vec::new()),
    };
    BoxFigures {
        id: group.id.clone(),
        title: group.title.clone(),
        count: sorted.len(),
        missing: readings().filter(|&r| r == Reading::Missing).count(),
        not_finite: readings().filter(|&r| r == Reading::NotFinite).count(),
        spread,
        outliers,
    }
}

pub(super) fn figures(groups: &[BoxGroup]) -> Result<Vec<BoxFigures>, ModelError> {
    limit(groups.len(), GROUPS, "statistical.groups")?;
    let mut seen = HashSet::new();
    if let Some(twice) = groups.iter().find(|g| !seen.insert(&g.id)) {
        return Err(ModelError::DuplicateId {
            id: twice.id.clone(),
        });
    }
    Ok(groups.iter().map(group).collect())
}
