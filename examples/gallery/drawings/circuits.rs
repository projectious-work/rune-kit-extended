//! The page `circuits`: circuits and logic gates.

use super::{Shelf, Soon};

/// The drawings of the page.
pub(super) fn shelf() -> Option<Box<dyn Shelf>> {
    Soon::shelf("circuits")
}
