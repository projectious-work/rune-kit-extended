//! The page `syntax-diagrams`: grammars as railroads.

use super::{Shelf, Soon};

/// The drawings of the page.
pub(super) fn shelf() -> Option<Box<dyn Shelf>> {
    Soon::shelf("syntax-diagrams")
}
