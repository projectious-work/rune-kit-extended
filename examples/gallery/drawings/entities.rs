//! The page `entities`: entities and their relations.

use super::{Shelf, Soon};

/// The drawings of the page.
pub(super) fn shelf() -> Option<Box<dyn Shelf>> {
    Soon::shelf("entities")
}
