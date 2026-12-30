//! The page `geometry`: geometric figures and sets.

use super::{Shelf, Soon};

/// The drawings of the page.
pub(super) fn shelf() -> Option<Box<dyn Shelf>> {
    Soon::shelf("geometry")
}
