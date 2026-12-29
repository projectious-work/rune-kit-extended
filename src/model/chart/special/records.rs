//! Records of several variables.

use super::{PARTS, extent, known, limit, range, unique, widened};
use crate::model::base::{Id, ModelError};

/// The most variables and records.
const VARIABLES: usize = 12;
const RECORDS: usize = 2_000;

/// One variable.
#[derive(Clone, Debug, PartialEq)]
pub struct Variable {
    /// Its name.
    pub title: String,
    /// What stands after its values.
    pub unit: String,
    /// Its smallest and largest value; `None` for those of the records.
    pub scale: Option<[f64; 2]>,
}

impl Variable {
    /// A variable whose scale the records give.
    pub fn new(title: impl Into<String>) -> Variable {
        Variable {
            title: title.into(),
            unit: String::new(),
            scale: None,
        }
    }

    /// The same with a unit.
    #[must_use]
    pub fn unit(mut self, unit: impl Into<String>) -> Variable {
        self.unit = unit.into();
        self
    }

    /// The same with a scale of its own.
    #[must_use]
    pub fn scale(mut self, from: f64, to: f64) -> Variable {
        self.scale = Some([from, to]);
        self
    }
}

/// One record, such as a car or a measurement.
#[derive(Clone, Debug, PartialEq)]
pub struct Record {
    /// Its identity, unique within its chart.
    pub id: Id,
    /// Its name.
    pub title: String,
    /// The position of its group.
    pub group: usize,
    /// Its value for each variable.
    pub values: Vec<Option<f64>>,
}

impl Record {
    /// A record of the first group.
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        values: Vec<Option<f64>>,
    ) -> Record {
        Record {
            id: Id::new(id),
            title: title.into(),
            group: 0,
            values,
        }
    }

    /// The same in the group at this position.
    #[must_use]
    pub fn group(mut self, group: usize) -> Record {
        self.group = group;
        self
    }
}

/// Records with the same variables, in groups.
#[derive(Clone, Debug, PartialEq)]
pub struct Records {
    variables: Vec<Variable>,
    scales: Vec<[f64; 2]>,
    groups: Vec<String>,
    records: Vec<Record>,
}

impl Records {
    /// Records of these variables. `groups` names the groups; empty for records without groups.
    ///
    /// # Errors
    ///
    /// [`ModelError::InvalidDomain`] for fewer than two variables or a scale without width,
    /// [`ModelError::UnknownId`] for a group that is not there, [`ModelError::DuplicateId`], and
    /// [`ModelError::LimitExceeded`], also for a record with more values than variables. What a
    /// record does not have is missing.
    pub fn new(
        variables: Vec<Variable>,
        groups: Vec<String>,
        mut records: Vec<Record>,
    ) -> Result<Records, ModelError> {
        limit(variables.len(), VARIABLES, "special.variables")?;
        limit(records.len(), RECORDS, "special.records")?;
        limit(groups.len(), PARTS, "special.parts")?;
        if variables.len() < 2 {
            return Err(ModelError::InvalidDomain);
        }
        unique(records.iter().map(|r| &r.id))?;
        for record in &mut records {
            known(record.group, &groups)?;
            limit(record.values.len(), variables.len(), "special.variables")?;
            record.values.resize(variables.len(), None);
        }
        let scales = variables.iter().enumerate().map(|(at, variable)| {
            if let Some([from, to]) = variable.scale {
                range(from, to)?;
                return Ok([from, to]);
            }
            let values = || records.iter().filter_map(|r| super::finite(r.values[at]));
            match extent(values()) {
                Some(ends) => Ok(widened(ends)),
                None if values().next().is_none() => Ok([0.0, 1.0]),
                None => Err(ModelError::InvalidDomain),
            }
        });
        let scales = scales.collect::<Result<_, ModelError>>()?;
        Ok(Records {
            variables,
            scales,
            groups,
            records,
        })
    }

    /// The variables.
    pub fn variables(&self) -> &[Variable] {
        &self.variables
    }

    /// The smallest and largest value of each variable's scale.
    pub fn scales(&self) -> &[[f64; 2]] {
        &self.scales
    }

    /// The names of the groups.
    pub fn groups(&self) -> &[String] {
        &self.groups
    }

    /// The records.
    pub fn records(&self) -> &[Record] {
        &self.records
    }

    /// How far along its scale a record's value is; `None` where it is missing, not finite or beyond.
    pub fn along(&self, record: usize, variable: usize) -> Option<f64> {
        let value = super::finite(*self.records.get(record)?.values.get(variable)?)?;
        let [from, to] = *self.scales.get(variable)?;
        Some((value - from) / (to - from)).filter(|s| (0.0..=1.0).contains(s))
    }

    /// The correlation of two variables by Pearson, over the records that have both. `None` for fewer
    /// than three of them, or where one variable is always the same.
    pub fn correlation(&self, a: usize, b: usize) -> Option<f64> {
        self.correlation_of(a, b, |_| true)
    }

    /// The same over some of the records.
    pub(crate) fn correlation_of(
        &self,
        a: usize,
        b: usize,
        counts: impl Fn(&Record) -> bool,
    ) -> Option<f64> {
        // Along the scale, so that huge values do not overflow.
        let along = |record: &Record, at: usize| {
            let value = super::finite(*record.values.get(at)?)?;
            let [from, to] = *self.scales.get(at)?;
            Some((value - from) / (to - from))
        };
        let pairs: Vec<[f64; 2]> = self
            .records
            .iter()
            .filter(|r| counts(r))
            .filter_map(|r| Some([along(r, a)?, along(r, b)?]))
            .collect();
        if pairs.len() < 3 {
            return None;
        }
        let count = pairs.len() as f64;
        let mean = |i: usize| pairs.iter().map(|p| p[i]).sum::<f64>() / count;
        let (x, y) = (mean(0), mean(1));
        let sum = |f: fn(f64, f64) -> f64| pairs.iter().map(|p| f(p[0] - x, p[1] - y)).sum::<f64>();
        let size = (sum(|a, _| a * a) * sum(|_, b| b * b)).sqrt();
        let r = sum(|a, b| a * b) / size;
        r.is_finite().then(|| r.clamp(-1.0, 1.0))
    }

    /// Whether a record is inside every range; one range for each variable. A record without a value
    /// is outside a range.
    pub fn inside(&self, record: usize, ranges: &[Option<[f64; 2]>]) -> bool {
        let Some(record) = self.records.get(record) else {
            return false;
        };
        ranges.iter().zip(&record.values).all(|(range, value)| {
            range.is_none_or(|[from, to]| value.is_some_and(|v| (from..=to).contains(&v)))
        })
    }
}
