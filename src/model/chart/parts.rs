//! The parts of a whole, for a donut (`PTC-010` to `PTC-013`).

use std::collections::BTreeSet;

use crate::model::base::{Id, ModelError};

/// The most parts of one whole.
const MOST: usize = 1000;

/// A part of a whole.
#[derive(Clone, Debug, PartialEq)]
pub struct SharePart {
    /// Its identity, unique among the parts.
    pub id: Id,
    /// Its name.
    pub title: String,
    /// Its value, zero or more.
    pub value: f64,
}

impl SharePart {
    /// A part with this name and value.
    pub fn new(id: Id, title: impl Into<String>, value: f64) -> SharePart {
        SharePart {
            id,
            title: title.into(),
            value,
        }
    }
}

/// What a chart of parts draws: one part, or the smallest ones together.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Piece {
    /// The part, or none for the small ones together.
    pub(crate) part: Option<usize>,
    pub(crate) value: f64,
    /// Where it starts and ends, as shares of the whole.
    pub(crate) from: f64,
    pub(crate) to: f64,
}

/// The first error of the parts.
pub(crate) fn check(parts: &[SharePart]) -> Result<(), ModelError> {
    if parts.len() > MOST {
        return Err(ModelError::LimitExceeded {
            limit: "donut.parts",
        });
    }
    let mut seen = BTreeSet::new();
    for (index, part) in parts.iter().enumerate() {
        if !seen.insert(&part.id) {
            return Err(ModelError::DuplicateId {
                id: part.id.clone(),
            });
        }
        if !part.value.is_finite() {
            return Err(ModelError::NonFinite { index });
        }
        if part.value < 0.0 {
            return Err(ModelError::InvalidDomain);
        }
    }
    total(parts)
        .is_finite()
        .then_some(())
        .ok_or(ModelError::InvalidDomain)
}

pub(crate) fn total(parts: &[SharePart]) -> f64 {
    parts.iter().map(|p| p.value).sum()
}

/// At most `most` pieces in the order of the parts. If there are more parts above zero, the
/// smallest ones are one piece at the end.
pub(crate) fn pieces(parts: &[SharePart], most: usize) -> Vec<Piece> {
    let whole = total(parts);
    if whole <= 0.0 {
        return Vec::new();
    }
    let mut shown: Vec<usize> = (0..parts.len()).filter(|&i| parts[i].value > 0.0).collect();
    let mut rest = 0.0;
    if shown.len() > most {
        // The largest first; of equal ones the first.
        shown.sort_by(|&a, &b| parts[b].value.total_cmp(&parts[a].value).then(a.cmp(&b)));
        rest = shown.drain(most - 1..).map(|i| parts[i].value).sum();
        shown.sort_unstable();
    }
    let mut from = 0.0;
    let mut piece = |part: Option<usize>, value: f64| {
        let start = from;
        from += value / whole;
        Piece {
            part,
            value,
            from: start,
            to: from,
        }
    };
    let mut out: Vec<Piece> = shown
        .into_iter()
        .map(|i| piece(Some(i), parts[i].value))
        .collect();
    if rest > 0.0 {
        out.push(piece(None, rest));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parts(values: &[f64]) -> Vec<SharePart> {
        let part = |(i, &v): (usize, &f64)| SharePart::new(Id::new(i.to_string()), "", v);
        values.iter().enumerate().map(part).collect()
    }

    #[test]
    fn the_smallest_parts_are_one_piece_at_the_end() {
        let all = pieces(&parts(&[5.0, 1.0, 40.0, 0.0, 2.0, 30.0]), 4);
        let of: Vec<_> = all.iter().map(|p| (p.part, p.value)).collect();
        assert_eq!(
            of,
            [
                (Some(0), 5.0),
                (Some(2), 40.0),
                (Some(5), 30.0),
                (None, 3.0)
            ]
        );
        assert!((all[3].to - 1.0).abs() < 1e-12);
        assert_eq!(all[1].from, all[0].to);
    }

    #[test]
    fn as_many_parts_as_fit_stay_alone() {
        let all = pieces(&parts(&[5.0, 1.0, 0.0]), 2);
        assert!(all.iter().all(|p| p.part.is_some()));
        assert!(pieces(&parts(&[0.0, 0.0]), 4).is_empty());
        assert!(pieces(&[], 4).is_empty());
    }

    #[test]
    fn parts_are_checked() {
        assert!(check(&parts(&[1.0, 0.0])).is_ok());
        assert_eq!(check(&parts(&[1.0, -1.0])), Err(ModelError::InvalidDomain));
        assert_eq!(
            check(&parts(&[f64::NAN])),
            Err(ModelError::NonFinite { index: 0 })
        );
        assert!(check(&parts(&[f64::MAX, f64::MAX])).is_err());
        assert!(check(&parts(&vec![1.0; 1001])).is_err());
    }
}
