//! How good a value is.

/// How good it is for a value to be in a band.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Quality {
    /// Something has to be done.
    Poor,
    /// It will do.
    Fair,
    /// As wished.
    Good,
}
