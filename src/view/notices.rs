//! Module `view.notices`: messages that the user can read later (`notification-center`) and who
//! did what (`activity-history`), and first steps in an application (`guided-tours`).
//!
//! The components store nothing and read no clock. The host passes the entries and the present
//! time ([`NoticeClock`]), and applies or ignores what the handlers report.

mod activity;
mod bell;
mod center;
mod clock;
mod notice;
mod quick_start;
#[cfg(feature = "stories")]
mod story;
#[cfg(test)]
mod tests;
mod tour;

use std::rc::Rc;

use rune::Tx;

pub use activity::{Activity, ActivityEvent, ActivityHistory, ActivityMore, ActivityState};
pub use bell::{NoticeBell, NoticePopover};
pub use center::{NoticeCenter, NoticeEvent, NoticeFilter};
pub use clock::NoticeClock;
pub use notice::{MAX_SHOWN, Notice, NoticeLevel};
pub use quick_start::{QuickStart, QuickStartEvent, QuickStartTask};
#[cfg(feature = "stories")]
pub(super) use story::{story_activity, story_center, story_quick_start, story_tour};
pub use tour::{Tour, TourEvent, TourState, TourStep};

/// The way of an event to the host.
struct Report<S, E>(Option<Handler<S, E>>);

type Handler<S, E> = Rc<dyn Fn(&mut S, E, &mut Tx)>;

impl<S, E> Clone for Report<S, E> {
    fn clone(&self) -> Report<S, E> {
        Report(self.0.clone())
    }
}

impl<S, E> Report<S, E> {
    /// Whether anybody listens. In a story nobody does, and its host has another state.
    fn is_heard(&self) -> bool {
        self.0.is_some()
    }

    fn send(&self, s: &mut S, event: E, tx: &mut Tx) {
        if let Some(handler) = &self.0 {
            handler(s, event, tx);
        }
    }
}
