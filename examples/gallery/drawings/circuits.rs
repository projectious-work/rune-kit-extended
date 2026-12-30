//! The page `circuits`: circuits, logic gates and block diagrams.

use super::{Shelf, Soon};

/// The drawings of the page.
pub(super) fn shelf() -> Option<Box<dyn Shelf>> {
    Soon::shelf("circuits")
}
