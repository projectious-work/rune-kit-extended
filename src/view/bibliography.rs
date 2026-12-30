//! Module `view.bibliography`: a document with its citations and the list of the works that it cites
//! (`bibliography`).
//!
//! A press on a citation goes to the work in the list, and from there a press goes back. The library
//! opens no address: it tells the host.

mod faults;
mod german;
mod list;
mod state;
#[cfg(feature = "stories")]
mod story;
mod view;

pub use faults::FaultList;
pub use state::CitedState;
#[cfg(feature = "stories")]
pub(in crate::view) use story::{story_cited, story_faults};
pub use view::{CitedView, CitedViewEvent};
