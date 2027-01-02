//! `PivotView` and `PivotFields` (`pivot-tables`): a pivot of the host's rows and the list that
//! arranges it, by pointer and keyboard.

mod cells;
mod entries;
mod fields;
mod keys;
#[cfg(feature = "marks")]
mod places;
mod state;
#[cfg(feature = "stories")]
mod story;
mod surface;
mod widths;

pub use fields::PivotFields;
#[cfg(feature = "marks")]
pub(in crate::view) use places::{PivotPlace, PivotPlaces};
pub use state::{PivotEvent, PivotState, PivotTarget};
pub use surface::PivotView;

#[cfg(feature = "stories")]
pub(in crate::view) use story::story;
