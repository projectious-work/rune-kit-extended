//! The page `mind-maps`: mind maps.

use super::{Shelf, Soon};

/// The drawings of the page.
pub(super) fn shelf() -> Option<Box<dyn Shelf>> {
    Soon::shelf("mind-maps")
}
