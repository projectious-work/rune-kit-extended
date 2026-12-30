//! The page `syntax-diagrams`: grammars as railroads and flow charts.

use super::{Shelf, Soon};

/// The drawings of the page.
pub(super) fn shelf() -> Option<Box<dyn Shelf>> {
    Soon::shelf("syntax-diagrams")
}
