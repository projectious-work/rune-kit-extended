//! Two values for each name on one common scale, such as the usual and the slow case.

use super::{MANY, PARTS, extent, finite, limit, range, unique, widened};
use crate::model::base::{Id, ModelError};
use crate::model::chart::BoxGroup;
use crate::model::chart::statistical::quantile;
use crate::model::plot::{Axis, Scale, Window};

/// One row: a name with its two values.
#[derive(Clone, Debug, PartialEq)]
pub struct Dumbbell {
    /// Its identity, unique within its chart.
    pub id: Id,
    /// Its name.
    pub title: String,
    /// The value of the hollow sign, if there is one.
    pub from: Option<f64>,
    /// The value of the filled sign, if there is one. It may be the smaller one.
    pub to: Option<f64>,
}

impl Dumbbell {
    /// A row with two values.
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        from: Option<f64>,
        to: Option<f64>,
    ) -> Dumbbell {
        Dumbbell {
            id: Id::new(id),
            title: title.into(),
            from,
            to,
        }
    }

    /// How much the filled value is above the hollow one.
    pub fn difference(&self) -> Option<f64> {
        let [from, to] = [finite(self.from)?, finite(self.to)?];
        Some(to - from).filter(|d| d.is_finite())
    }
}

/// Rows of two values each, a hollow and a filled sign with a line between them.
#[derive(Clone, Debug, PartialEq)]
pub struct Dumbbells {
    rows: Vec<Dumbbell>,
    names: [String; 2],
    scale: [f64; 2],
    axis: bool,
}

/// The ends of a scale that begins at zero where no value is below it, and ends at a round number.
fn rounded(ends: [f64; 2]) -> [f64; 2] {
    let ends = widened([ends[0].min(0.0), ends[1].max(0.0)]);
    let Ok(window) = Window::new(ends[0], ends[1]) else {
        return ends;
    };
    let step = Scale::new(Axis::Linear, window).ticks(8).step;
    let out = [
        (ends[0] / step).floor() * step,
        (ends[1] / step).ceil() * step,
    ];
    if out.iter().all(|v| v.is_finite()) && (out[1] - out[0]).is_finite() {
        out
    } else {
        ends
    }
}

impl Dumbbells {
    /// These rows; `names` say what the hollow and the filled sign mean.
    ///
    /// # Errors
    ///
    /// [`ModelError::DuplicateId`], [`ModelError::LimitExceeded`], and
    /// [`ModelError::InvalidDomain`] for values too far apart.
    pub fn new(rows: Vec<Dumbbell>, names: [String; 2]) -> Result<Dumbbells, ModelError> {
        limit(rows.len(), PARTS, "special.parts")?;
        unique(rows.iter().map(|r| &r.id))?;
        let values = rows.iter().flat_map(|r| [r.from, r.to]);
        let values: Vec<f64> = values.filter_map(finite).collect();
        let ends = extent(values.into_iter().chain([0.0])).ok_or(ModelError::InvalidDomain)?;
        Ok(Dumbbells {
            rows,
            names,
            scale: rounded(ends),
            axis: true,
        })
    }

    /// The two values computed from raw values: `shares` of 0.5 and 0.95 give the value that half,
    /// and that 95 of 100, do not exceed, between neighbours in a straight line. Values that are
    /// missing or not finite are left out; a group without any has no signs.
    ///
    /// # Errors
    ///
    /// As [`Dumbbells::new`]; also [`ModelError::InvalidDomain`] for a share outside 0 to 1.
    pub fn of_values(
        groups: Vec<BoxGroup>,
        shares: [f64; 2],
        names: [String; 2],
    ) -> Result<Dumbbells, ModelError> {
        if shares.iter().any(|s| !(0.0..=1.0).contains(s)) {
            return Err(ModelError::InvalidDomain);
        }
        limit(groups.len(), PARTS, "special.parts")?;
        let count = groups
            .iter()
            .fold(0_usize, |sum, g| sum.saturating_add(g.values.len()));
        limit(count, MANY, "special.many")?;
        let row = |group: BoxGroup| {
            let mut values: Vec<f64> = group.values.iter().filter_map(|&v| finite(v)).collect();
            values.sort_by(f64::total_cmp);
            let at = |share| (!values.is_empty()).then(|| quantile(&values, share));
            Dumbbell {
                from: at(shares[0]),
                to: at(shares[1]),
                id: group.id,
                title: group.title,
            }
        };
        Dumbbells::new(groups.into_iter().map(row).collect(), names)
    }

    /// The same on this scale, such as one that several charts share. A value beyond it stands at
    /// its end and is counted.
    ///
    /// # Errors
    ///
    /// [`ModelError::InvalidDomain`] for a scale without width.
    pub fn scale(mut self, from: f64, to: f64) -> Result<Dumbbells, ModelError> {
        range(from, to)?;
        self.scale = [from, to];
        Ok(self)
    }

    /// Whether the scale stands below the rows; it does unless turned off. Without it a row takes
    /// little room, such as in a list or a card, and the values stand beside it.
    #[must_use]
    pub fn axis(mut self, on: bool) -> Dumbbells {
        self.axis = on;
        self
    }

    /// The rows in order.
    pub fn rows(&self) -> &[Dumbbell] {
        &self.rows
    }

    /// What the hollow and the filled sign mean.
    pub fn names(&self) -> &[String; 2] {
        &self.names
    }

    /// The values at both ends of the scale.
    pub fn ends(&self) -> [f64; 2] {
        self.scale
    }

    /// Whether the scale stands below the rows.
    pub fn has_axis(&self) -> bool {
        self.axis
    }

    /// Whether a value lies beyond the scale.
    pub fn beyond(&self, value: f64) -> bool {
        value < self.scale[0] || value > self.scale[1]
    }
}
