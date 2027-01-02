//! `BookingView`: people, rooms and machines by the hour (`RSC-001`).

use std::collections::BTreeSet;
use std::rc::Rc;

use rune::{El, Tx, col, el};
use rune_kit::Kit;

use super::booking_input::Ties;
use super::booking_rows;
use super::booking_state::{BookingEvent, BookingState, BookingZoom, Look};
use super::link::{Act, Link};
use super::parts::Bar;
use crate::model::base::{Id, Loadable};
use crate::model::time::{Date, Instant};
use crate::view::messages::fill;
use crate::view::patterns::{StatePanel, loadable};
use crate::view::tokens::{caption, measures};

/// The width of an hour at least, in a day and in a week.
const DAY_HOUR: f32 = 64.0;
const WEEK_HOUR: f32 = 14.0;
/// The room of the names, and where the view has little width.
const NAMES: f32 = 168.0;
const FEW_NAMES: f32 = 108.0;
/// The least width that the hours keep beside them.
pub(super) const HOURS: f32 = 140.0;
const NARROW: f32 = 560.0;

/// People, rooms or machines in rows, with their bookings over the hours of a day or a week.
///
/// The user moves a booking to another time or resource, but only where that is free: the view
/// refuses the rest and says what is in the way. The host owns the schedule and hears what the user
/// asks for. Give the view room to grow into: it takes the size its parent gives it.
#[must_use = "build gives the element"]
pub struct BookingView<S> {
    name: String,
    link: Ties<S>,
    data: Loadable<()>,
}

impl<S: 'static> BookingView<S> {
    /// The view named `name` to assistive technology. `get` and `get_mut` find its state.
    pub fn new(
        name: impl Into<String>,
        get: fn(&S) -> &BookingState,
        get_mut: fn(&mut S) -> &mut BookingState,
    ) -> BookingView<S> {
        BookingView {
            name: name.into(),
            link: Link::new(get, get_mut),
            data: Loadable::Ready(()),
        }
    }

    /// Lets the user change bookings and ask for new ones. Off unless set.
    pub fn editable(mut self, editable: bool) -> BookingView<S> {
        self.link.editable = editable;
        self
    }

    /// The appointments that cannot be changed.
    pub fn locked(mut self, ids: impl IntoIterator<Item = Id>) -> BookingView<S> {
        self.link.locked = Rc::new(ids.into_iter().collect::<BTreeSet<_>>());
        self
    }

    /// The time now: marks the hour, and offers to go there. The view reads no clock.
    pub fn now(mut self, now: Instant) -> BookingView<S> {
        self.link.now = Some(now);
        self
    }

    /// Shows the preset of this state instead of the bookings.
    pub fn data(mut self, data: Loadable<()>) -> BookingView<S> {
        self.data = data;
        self
    }

    /// Writes dates in the host's way instead of `2 Mar 2026` in the language of the texts.
    pub fn format_date(mut self, format: impl Fn(Date) -> String + 'static) -> BookingView<S> {
        self.link.words.dates = Some(Rc::new(format));
        self
    }

    /// Writes times of day in the host's way instead of `09:30`. The function gets the minutes
    /// after midnight, 0 to 1,440.
    pub fn format_time(mut self, format: impl Fn(u16) -> String + 'static) -> BookingView<S> {
        self.link.words.times = Rc::new(format);
        self
    }

    /// Reports what the user did, once for each action.
    pub fn on_event(
        mut self,
        f: impl Fn(&mut S, BookingEvent, &mut Tx) + 'static,
    ) -> BookingView<S> {
        self.link.emit = Some(Rc::new(f));
        self
    }

    /// The element.
    pub fn build(mut self, s: &S, kit: &Kit) -> El {
        self.link.dressed(kit);
        let state = (self.link.get)(s);
        self.whole(state, kit)
    }

    /// Without handlers, for a story whose host has no state.
    #[cfg(feature = "stories")]
    pub(super) fn picture(mut self, state: &BookingState, kit: &Kit) -> El {
        self.link.dressed(kit);
        self.link.live = false;
        self.whole(state, kit)
    }

    fn whole(&self, state: &BookingState, kit: &Kit) -> El {
        look(&self.link, state, kit);
        let ready = matches!(self.data, Loadable::Ready(()));
        let root = col()
            .key(state.key.clone())
            .grow(1.0)
            .min_w(0.0)
            .min_h(0.0)
            .self_stretch()
            .gap(measures(kit).space.related)
            .child(self.toolbar(state, kit, ready && self.link.live));
        if !ready {
            let key = format!("{}/state", state.key);
            return root.child(loadable(key, &self.data, kit, |()| el()));
        }
        let own = &self.link.words.own;
        if state.resources.is_empty() {
            let empty = StatePanel::empty(format!("{}/empty", state.key));
            return root.child(empty.title(own.no_resources.clone()).build(kit));
        }
        let ends = state.desk.draft.as_ref();
        let ends = ends.is_some_and(|d| d.part == super::desk::Part::End);
        let steps: &[(&'static str, &String, Act)] = if ends {
            &[
                ("left", &own.shorter, Act::Left),
                ("right", &own.longer, Act::Right),
            ]
        } else {
            &[
                ("left", &own.earlier, Act::Left),
                ("up", &own.row_before, Act::Up),
                ("down", &own.row_after, Act::Down),
                ("right", &own.later, Act::Right),
            ]
        };
        let row = Ties::<S>::chosen_row(state);
        // Below the grid: what appears there moves nothing that the user points at.
        root.children(state.rows().found.cut.then(|| self.link.cut(kit)))
            .child(self.grid(state, kit))
            .children(self.link.edit_bar(state, kit, steps, row))
            .children(self.link.notice(state, kit))
    }

    fn toolbar(&self, state: &BookingState, kit: &Kit, live: bool) -> El {
        let own = &self.link.words.own;
        let words = &self.link.words;
        let zooms = [BookingZoom::Day, BookingZoom::Week];
        let [from, to] = state.range();
        let shown = match state.zoom {
            BookingZoom::Day => words.full_day(state.day),
            BookingZoom::Week => fill(
                &own.days,
                &[("from", &words.date(from)), ("to", &words.date(to - 1))],
            ),
        };
        let bar = Bar {
            name: &self.name,
            shown,
            modes: vec![("day", &own.day), ("week", &own.week)],
            mode: zooms.iter().position(|z| *z == state.zoom),
        };
        self.link.toolbar(
            state,
            kit,
            live,
            bar,
            (
                move |link: &Ties<S>, s: &mut S, at: usize, tx: &mut Tx| {
                    link.set_zoom(s, zooms[at], tx);
                },
                |link: &Ties<S>, s: &mut S, by, tx: &mut Tx| link.page(s, by, tx),
                |link: &Ties<S>, s: &mut S, tx: &mut Tx| link.go_today(s, tx),
            ),
        )
    }

    /// The focusable area, which takes the keys.
    fn grid(&self, state: &BookingState, kit: &Kit) -> El {
        let link = &self.link;
        let own = &link.words.own;
        let rows = state.rows();
        let count = rows.found.occurrences.len().to_string();
        let many = state.resources.len().to_string();
        let summary = fill(&own.summary, &[("resources", &many), ("count", &count)]);
        let known = state.width > 0.0;
        let mut grid = col()
            .key(format!("{}/grid", state.key))
            .role("grid")
            .label(self.name.clone())
            .description(summary)
            .row_count(state.resources.len() + 1)
            .grow(1.0)
            .self_stretch()
            .min_w(0.0)
            .min_h(0.0)
            .children(known.then(|| booking_rows::body(link, state, kit)));
        if !link.live {
            return grid;
        }
        if known {
            let row = state.resource().map(Id::key_part).unwrap_or_default();
            grid = grid.active_descendant(match state.selected() {
                Some(id) => format!("{}/item/{row}/{}", state.key, super::state::part(id)),
                None => {
                    let minute = state.slot_of(state.minute);
                    format!("{}/slot/{row}/{}/{minute}", state.key, state.day)
                }
            });
        }
        let (keys, measure) = (link.clone(), link.clone());
        grid.focusable(true)
            .on_key(move |s: &mut S, event, tx| keys.key(s, event, tx))
            .on_layout_tx(move |s: &mut S, [_, _, width, _], _| {
                let state = (measure.get_mut)(s);
                state.width = width;
                state.names.lay(width);
            })
    }
}

/// The width of the names until the user changes it.
pub(super) fn names_of(state: &BookingState) -> f32 {
    if state.width < NARROW {
        FEW_NAMES
    } else {
        NAMES
    }
}

/// Works out the sizes from the room and the kit, and keeps them for the handlers.
fn look<S: 'static>(link: &Ties<S>, state: &BookingState, kit: &Kit) {
    let layout = measures(kit);
    let names = state.names.width(names_of(state), HOURS);
    let small = caption(kit).line_height;
    let room = state.width - names;
    let day = state.zoom == BookingZoom::Day;
    let (hour, slot) = match (state.zoom, link.touch) {
        (BookingZoom::Day, false) => (DAY_HOUR.max(room / 24.0), 30),
        (BookingZoom::Day, true) => (DAY_HOUR, 60),
        // Slots wide enough for a finger.
        (BookingZoom::Week, true) => (WEEK_HOUR, 240),
        (BookingZoom::Week, false) => (WEEK_HOUR.max(room / 168.0), 120),
    };
    let lines = if day { 1.0 } else { 2.0 };
    state.look.set(Look {
        hour,
        row: (2.0 * small + 2.0 * layout.space.related).max(layout.target),
        names,
        head: lines * small + layout.space.related,
        slot,
        first: link.first,
    });
}
