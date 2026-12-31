//! Single moments or places, one mark each, in rows.

use super::{PARTS, VALUES, extent, limit, unique, widened};
use crate::model::base::{Id, ModelError};
use crate::model::chart::AxisKind;

/// A row of events.
#[derive(Clone, Debug, PartialEq)]
pub struct EventRow {
    /// Its identity, unique within its chart.
    pub id: Id,
    /// Its name.
    pub title: String,
    /// Where its events are; ascending and finite once they are in a chart.
    pub at: Vec<f64>,
}

impl EventRow {
    /// A row with these events in any order.
    pub fn new(id: impl Into<String>, title: impl Into<String>, at: Vec<f64>) -> EventRow {
        EventRow {
            id: Id::new(id),
            title: title.into(),
            at,
        }
    }
}

/// When or where something happened, one row for each kind of event.
#[derive(Clone, Debug, PartialEq)]
pub struct Events {
    rows: Vec<EventRow>,
    kind: AxisKind,
    scale: [f64; 2],
    not_finite: usize,
}

impl Events {
    /// These rows over an axis of numbers or of time. Each row is sorted; places that are not finite
    /// are left out and counted.
    ///
    /// # Errors
    ///
    /// [`ModelError::DuplicateId`], [`ModelError::LimitExceeded`], and
    /// [`ModelError::InvalidDomain`] for another kind of axis or places too far apart.
    pub fn new(mut rows: Vec<EventRow>, kind: AxisKind) -> Result<Events, ModelError> {
        limit(rows.len(), PARTS, "special.parts")?;
        let count = rows
            .iter()
            .fold(0_usize, |sum, r| sum.saturating_add(r.at.len()));
        limit(count, VALUES, "special.values")?;
        unique(rows.iter().map(|r| &r.id))?;
        if !matches!(kind, AxisKind::Linear | AxisKind::Time) {
            return Err(ModelError::InvalidDomain);
        }
        for row in &mut rows {
            row.at.retain(|v| v.is_finite());
            row.at.sort_by(f64::total_cmp);
        }
        let left: usize = rows.iter().map(|r| r.at.len()).sum();
        let scale = match extent(rows.iter().flat_map(|r| &r.at).copied()) {
            Some(ends) => widened(ends),
            None if left == 0 => [0.0, 1.0],
            None => return Err(ModelError::InvalidDomain),
        };
        Ok(Events {
            rows,
            kind,
            scale,
            not_finite: count - left,
        })
    }

    /// The rows in order.
    pub fn rows(&self) -> &[EventRow] {
        &self.rows
    }

    /// What the axis measures.
    pub fn kind(&self) -> &AxisKind {
        &self.kind
    }

    /// The first and the last place of the axis.
    pub fn scale(&self) -> [f64; 2] {
        self.scale
    }

    /// How many places are left out because they are not finite.
    pub fn not_finite(&self) -> usize {
        self.not_finite
    }
}
