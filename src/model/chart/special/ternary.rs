//! Shares of three parts that add up to a whole.

use super::{PARTS, VALUES, known, limit, unique};
use crate::model::base::{Id, ModelError};

/// One mixture.
#[derive(Clone, Debug, PartialEq)]
pub struct TernaryPoint {
    /// Its identity, unique within its chart.
    pub id: Id,
    /// Its name.
    pub title: String,
    /// The position of its group.
    pub group: usize,
    /// The amounts of the three parts, in any unit.
    pub parts: [f64; 3],
}

impl TernaryPoint {
    /// A mixture of the first group.
    pub fn new(id: impl Into<String>, title: impl Into<String>, parts: [f64; 3]) -> TernaryPoint {
        TernaryPoint {
            id: Id::new(id),
            title: title.into(),
            group: 0,
            parts,
        }
    }

    /// The same in the group at this position.
    #[must_use]
    pub fn group(mut self, group: usize) -> TernaryPoint {
        self.group = group;
        self
    }

    /// The shares of the three parts. `None` where an amount is negative or not finite or all are
    /// zero: such a mixture has no place in the triangle.
    pub fn shares(&self) -> Option<[f64; 3]> {
        let most = self.parts.into_iter().fold(0.0, f64::max);
        let good = self.parts.iter().all(|p| p.is_finite() && *p >= 0.0);
        if !good || most <= 0.0 {
            return None;
        }
        // By the largest first, so that the sum of huge amounts is a number.
        let parts = self.parts.map(|p| p / most);
        let sum: f64 = parts.iter().sum();
        Some(parts.map(|p| p / sum))
    }
}

/// Mixtures of the same three parts.
#[derive(Clone, Debug, PartialEq)]
pub struct Ternary {
    parts: [String; 3],
    groups: Vec<String>,
    points: Vec<TernaryPoint>,
}

impl Ternary {
    /// Mixtures of these parts: the first at the top of the triangle, the second at the lower left
    /// and the third at the lower right. `groups` names the groups; empty for none.
    ///
    /// # Errors
    ///
    /// [`ModelError::UnknownId`] for a group that is not there, [`ModelError::DuplicateId`] and
    /// [`ModelError::LimitExceeded`].
    pub fn new(
        parts: [String; 3],
        groups: Vec<String>,
        points: Vec<TernaryPoint>,
    ) -> Result<Ternary, ModelError> {
        limit(points.len(), VALUES, "special.values")?;
        limit(groups.len(), PARTS, "special.parts")?;
        unique(points.iter().map(|p| &p.id))?;
        points.iter().try_for_each(|p| known(p.group, &groups))?;
        Ok(Ternary {
            parts,
            groups,
            points,
        })
    }

    /// The names of the parts.
    pub fn parts(&self) -> &[String; 3] {
        &self.parts
    }

    /// The names of the groups.
    pub fn groups(&self) -> &[String] {
        &self.groups
    }

    /// The mixtures.
    pub fn points(&self) -> &[TernaryPoint] {
        &self.points
    }
}
