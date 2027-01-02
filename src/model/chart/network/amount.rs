//! The value of an item or a link as the host has it.

/// What a given value is (`HRC-002`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Amount {
    /// A finite number of zero or more.
    Value(f64),
    /// No value.
    Missing,
    /// A finite number below zero.
    Negative(f64),
    /// Not a finite number.
    NotFinite,
}

impl Amount {
    /// The kind of `value`.
    pub fn of(value: Option<f64>) -> Amount {
        match value {
            None => Amount::Missing,
            Some(v) if !v.is_finite() => Amount::NotFinite,
            Some(v) if v < 0.0 => Amount::Negative(v),
            // Minus zero is written as zero.
            Some(v) => Amount::Value(v + 0.0),
        }
    }

    /// What the value takes of a picture: itself above zero, otherwise nothing.
    pub fn size(self) -> f64 {
        match self {
            Amount::Value(v) => v,
            _ => 0.0,
        }
    }
}
