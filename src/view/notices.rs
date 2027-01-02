//! Module `view.notices`: messages that the user can read later (`notification-center`) and who
//! did what (`activity-history`), and first steps in an application (`guided-tours`).
//!
//! The components store nothing and read no clock. The host passes the entries and the present
//! time ([`NoticeClock`]), and applies or ignores what the handlers report.

#[cfg(feature = "activity-history")]
mod activity;
#[cfg(feature = "notice-center")]
mod bell;
#[cfg(feature = "notice-center")]
mod center;
#[cfg(feature = "notice-center")]
mod clock;
mod notice;
#[cfg(feature = "quick-start")]
mod quick_start;
#[cfg(all(feature = "notices", feature = "stories"))]
mod story;
#[cfg(test)]
#[cfg(feature = "notices")]
mod tests;
#[cfg(feature = "guided-tour")]
mod tour;

use std::rc::Rc;

use rune::{El, Tx, text};
use rune_kit::Kit;

use crate::view::tokens::caption;

#[cfg(feature = "activity-history")]
pub use activity::{Activity, ActivityEvent, ActivityHistory, ActivityMore, ActivityState};
#[cfg(feature = "notice-center")]
pub use bell::{NoticeBell, NoticePopover};
#[cfg(feature = "notice-center")]
pub use center::{NoticeCenter, NoticeEvent, NoticeFilter};
#[cfg(feature = "notice-center")]
pub use clock::NoticeClock;
pub use notice::{MAX_SHOWN, Notice, NoticeLevel};
#[cfg(feature = "quick-start")]
pub use quick_start::{QuickStart, QuickStartEvent, QuickStartTask};
#[cfg(all(feature = "notices", feature = "stories"))]
pub(super) use story::{story_activity, story_center, story_quick_start, story_tour};
#[cfg(feature = "guided-tour")]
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

/// Small text in the quiet color.
fn quiet(kit: &Kit, words: String) -> El {
    small(kit, text(words))
}

/// The same for a text that is there already.
fn small(kit: &Kit, words: El) -> El {
    words
        .font(caption(kit))
        .color(kit.c.text_muted)
        .selectable(true)
        .selection_color(kit.selection())
        .wrap()
        .self_stretch()
}
