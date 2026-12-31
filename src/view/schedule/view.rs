//! `ScheduleView`: a calendar by hours, days, weeks, months, years and as a list (`CHR-001`).

use std::collections::BTreeSet;
use std::rc::Rc;

use rune::{El, Tx, col, el, icon};
use rune_kit::{Kit, glyphs};

use super::input::Ties;
use super::link::{Act, Link};
use super::parts::{Bar, quiet};
use super::state::{Look, ScheduleEvent, ScheduleMode, ScheduleState};
use crate::model::base::{Id, Loadable};
use crate::model::time::{Date, Instant};
use crate::view::messages::fill;
use crate::view::patterns::loadable;
use crate::view::tokens::{caption, measures};

/// The least width of a day by hours, so that a title keeps some words.
const LEAST_DAY: f32 = 88.0;
/// The room of the times at the left.
pub(super) const TIMES: f32 = 52.0;

/// Appointments by hours, days, weeks, months, years and as a list, in one time zone.
///
/// The host owns the schedule and hears what the user asks for. Give the view room to grow into:
/// it takes the size its parent gives it. It reads no clock: the host says what time it is.
#[must_use = "build gives the element"]
pub struct ScheduleView<S> {
    name: String,
    link: Ties<S>,
    data: Loadable<()>,
}

impl<S: 'static> ScheduleView<S> {
    /// The view named `name` to assistive technology. `get` and `get_mut` find its state.
    pub fn new(
        name: impl Into<String>,
        get: fn(&S) -> &ScheduleState,
        get_mut: fn(&mut S) -> &mut ScheduleState,
    ) -> ScheduleView<S> {
        ScheduleView {
            name: name.into(),
            link: Link::new(get, get_mut),
            data: Loadable::Ready(()),
        }
    }

    /// Lets the user move appointments, change their end and ask for new ones. Off unless set.
    pub fn editable(mut self, editable: bool) -> ScheduleView<S> {
        self.link.editable = editable;
        self
    }

    /// The appointments that cannot be changed.
    pub fn locked(mut self, ids: impl IntoIterator<Item = Id>) -> ScheduleView<S> {
        self.link.locked = Rc::new(ids.into_iter().collect::<BTreeSet<_>>());
        self
    }

    /// The time now: marks today and the hour, and offers to go there.
    pub fn now(mut self, now: Instant) -> ScheduleView<S> {
        self.link.now = Some(now);
        self
    }

    /// Shows the preset of this state instead of the calendar.
    pub fn data(mut self, data: Loadable<()>) -> ScheduleView<S> {
        self.data = data;
        self
    }

    /// Writes dates in the host's way instead of `2 Mar 2026` in the language of the texts.
    pub fn format_date(mut self, format: impl Fn(Date) -> String + 'static) -> ScheduleView<S> {
        self.link.words.dates = Some(Rc::new(format));
        self
    }

    /// Writes times of day in the host's way instead of `09:30`. The function gets the minutes
    /// after midnight, 0 to 1,440.
    pub fn format_time(mut self, format: impl Fn(u16) -> String + 'static) -> ScheduleView<S> {
        self.link.words.times = Rc::new(format);
        self
    }

    /// Reports what the user did, once for each action.
    pub fn on_event(
        mut self,
        f: impl Fn(&mut S, ScheduleEvent, &mut Tx) + 'static,
    ) -> ScheduleView<S> {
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
    pub(super) fn picture(mut self, state: &ScheduleState, kit: &Kit) -> El {
        self.link.dressed(kit);
        self.link.live = false;
        self.whole(state, kit)
    }

    fn whole(&self, state: &ScheduleState, kit: &Kit) -> El {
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
        let ends = state.desk.draft.as_ref();
        let ends = ends.is_some_and(|d| d.part == super::desk::Part::End);
        let (up, down) = if ends {
            (&own.shorter, &own.longer)
        } else {
            (&own.earlier, &own.later)
        };
        let steps = [
            ("left", &own.day_before, Act::Left),
            ("up", up, Act::Up),
            ("down", down, Act::Down),
            ("right", &own.day_after, Act::Right),
        ];
        // Below the grid: what appears there moves nothing that the user points at.
        root.children(state.found().cut.then(|| self.link.cut(kit)))
            .child(self.grid(state, kit))
            .children(self.link.edit_bar(state, kit, &steps, None))
            .children(self.link.notice(state, kit))
    }

    /// The mode, the way to other days and what is shown.
    fn toolbar(&self, state: &ScheduleState, kit: &Kit, live: bool) -> El {
        let own = &self.link.words.own;
        let bar = Bar {
            name: &self.name,
            shown: self.shown(state),
            modes: vec![
                ("day", &own.day),
                ("week", &own.week),
                ("month", &own.month),
                ("agenda", &own.agenda),
                ("year", &own.year),
            ],
            mode: ScheduleMode::ALL.iter().position(|m| *m == state.mode),
        };
        self.link.toolbar(
            state,
            kit,
            live,
            bar,
            (
                |link: &Ties<S>, s: &mut S, at: usize, tx: &mut Tx| {
                    link.set_mode(s, ScheduleMode::ALL[at], tx);
                },
                |link: &Ties<S>, s: &mut S, by, tx: &mut Tx| link.page(s, by, tx),
                |link: &Ties<S>, s: &mut S, tx: &mut Tx| link.go_today(s, tx),
            ),
        )
    }

    /// What is shown, in words.
    fn shown(&self, state: &ScheduleState) -> String {
        let words = &self.link.words;
        let [from, to] = state.range();
        let year = |day| Date::from_day_number(day).map_or(0, Date::year).to_string();
        match state.mode {
            ScheduleMode::Day => words.full_day(state.day),
            ScheduleMode::Year => year(state.day),
            ScheduleMode::Month => {
                let month = state.date().map_or(1, Date::month);
                format!("{} {}", words.month(month), year(state.day))
            }
            _ => fill(
                &words.own.days,
                &[("from", &words.date(from)), ("to", &words.date(to - 1))],
            ),
        }
    }

    /// The focusable area, which takes the keys.
    fn grid(&self, state: &ScheduleState, kit: &Kit) -> El {
        let link = &self.link;
        let known = state.size[0] > 0.0;
        let body = match state.mode {
            _ if !known => el(),
            ScheduleMode::Day | ScheduleMode::Week => super::hours::body(link, state, kit),
            ScheduleMode::Month => super::month::body(link, state, kit),
            ScheduleMode::Agenda => super::agenda::body(link, state, kit),
            ScheduleMode::Year => super::year::body(link, state, kit),
        };
        let role = match state.mode {
            ScheduleMode::Agenda => "listbox",
            _ => "grid",
        };
        let found = state.found().occurrences.len();
        let mut grid = col()
            .key(format!("{}/grid", state.key))
            .role(role)
            .label(self.name.clone())
            .description(format!(
                "{}, {}",
                self.shown(state),
                link.words.count(found)
            ))
            .grow(1.0)
            .self_stretch()
            .min_w(0.0)
            .min_h(0.0)
            .child(body);
        if !link.live {
            return grid;
        }
        if known {
            let active = match (state.selected(), state.mode) {
                (Some(id), mode) if mode != ScheduleMode::Year => {
                    format!("{}/item/{}", state.key, super::state::part(id))
                }
                (_, ScheduleMode::Day | ScheduleMode::Week) => {
                    let minute = state.slot_of(state.minute);
                    format!("{}/slot/{}/{minute}", state.key, state.day)
                }
                _ => format!("{}/day/{}", state.key, state.day),
            };
            grid = grid.active_descendant(active);
        }
        let (keys, measure) = (link.clone(), link.clone());
        grid.focusable(true)
            .on_key(move |s: &mut S, event, tx| keys.key(s, event, tx))
            .on_layout_tx(move |s: &mut S, [_, _, width, height], _| {
                (measure.get_mut)(s).size = [width, height];
            })
    }
}

/// Works out the sizes from the room and the kit, and keeps them for the handlers.
fn look<S: 'static>(link: &Ties<S>, state: &ScheduleState, kit: &Kit) {
    let layout = measures(kit);
    let room = (state.size[0] - times(state)).max(1.0);
    // Seven days or at most four: five or six would take the week apart.
    let days = match state.mode {
        ScheduleMode::Day => 1,
        _ if room >= 6.0 * LEAST_DAY => 7,
        _ => ((room / LEAST_DAY).floor() as i64).clamp(1, 4),
    };
    let small = caption(kit).line_height;
    state.look.set(Look {
        hour: if link.touch {
            layout.size.touch + layout.space.group
        } else {
            2.0 * (small + layout.space.related)
        },
        day: (room / days as f32).floor(),
        days,
        first: link.first,
        slot: if link.touch { 60 } else { 30 },
        line: (kit.ty.ui.line_height + small + 2.0 * layout.space.related).max(layout.target),
    });
}

/// The room of the times at the left, for one zone or two.
pub(super) fn times(state: &ScheduleState) -> f32 {
    if state.second.is_some() {
        2.0 * TIMES
    } else {
        TIMES
    }
}

/// A line that says that nothing is planned.
pub(super) fn nothing<S: 'static>(link: &Ties<S>, kit: &Kit) -> El {
    let layout = measures(kit);
    col()
        .self_stretch()
        .items_center()
        .gap(layout.space.related)
        .padding(layout.space.section)
        .role("status")
        .label(link.words.own.nothing.clone())
        .child(icon(&glyphs::CALENDAR, layout.icon.large).color(kit.c.text_muted))
        .child(quiet(kit, link.words.own.nothing.clone()))
}
