//! The column beside a calendar: the search, a small month and the categories (`CHR-060` to
//! `CHR-062`).

use crate::view::tokens::Readable;
use rune::{El, Tx, TxHandler, col, row, text};
use rune_kit::{Checkbox, ControlSize, IconButton, IconButtonVariant, Kit, TextInput, glyphs};

use super::input::Ties;
use super::link::Link;
use super::month::dot;
use super::over::next_match;
use super::parts::{button, strong};
use super::state::{ScheduleEvent, ScheduleState, month_of};
use super::year::days;
use crate::model::time::{Date, Instant};
use crate::view::tokens::{caption, measures};

/// The width of the column, in points.
const WIDTH: f32 = 224.0;
/// The most days that are marked in the small month.
const WEEKS: i64 = 14;

/// The search, a small month and the categories of a [`ScheduleView`](super::ScheduleView), with
/// the same state. The host puts it beside the calendar, or leaves it out where there is no room.
#[must_use = "build gives the element"]
pub struct ScheduleSide<S> {
    link: Ties<S>,
    width: f32,
}

impl<S: 'static> ScheduleSide<S> {
    /// The column for the calendar whose state `get` and `get_mut` find.
    pub fn new(
        get: fn(&S) -> &ScheduleState,
        get_mut: fn(&mut S) -> &mut ScheduleState,
    ) -> ScheduleSide<S> {
        ScheduleSide {
            link: Link::new(get, get_mut),
            width: WIDTH,
        }
    }

    /// The names of the categories, as for the calendar.
    pub fn categories<T: Into<String>>(
        mut self,
        names: impl IntoIterator<Item = T>,
    ) -> ScheduleSide<S> {
        self.link.categories = std::rc::Rc::new(names.into_iter().map(Into::into).collect());
        self
    }

    /// The width in points instead of 224.
    pub fn width(mut self, width: f32) -> ScheduleSide<S> {
        self.width = width.max(0.0);
        self
    }

    /// The time now: marks today.
    pub fn now(mut self, now: Instant) -> ScheduleSide<S> {
        self.link.now = Some(now);
        self
    }

    /// Reports the appointment that the search chose, as the calendar does.
    pub fn on_event(
        mut self,
        f: impl Fn(&mut S, ScheduleEvent, &mut Tx) + 'static,
    ) -> ScheduleSide<S> {
        self.link.emit = Some(std::rc::Rc::new(f));
        self
    }

    /// The element.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        let state = (self.link.get)(s);
        self.whole(state, kit)
    }

    /// Without handlers, for a story whose host has no state.
    #[cfg(feature = "stories")]
    pub(super) fn picture(mut self, state: &ScheduleState, kit: &Kit) -> El {
        self.link.live = false;
        self.whole(state, kit)
    }

    fn whole(mut self, state: &ScheduleState, kit: &Kit) -> El {
        self.link.dressed(kit);
        let link = &self.link;
        let key = |part: &str| format!("{}/side{part}", state.key);
        // A finger needs its room on each day.
        let width = self.width.max(7.0 * measures(kit).target);
        col()
            .key(key(""))
            .role("group")
            .label(link.words.own.side.clone())
            .w(width)
            .gap(measures(kit).space.section)
            .child(search(link, state, kit))
            .child(small(link, state, kit, width))
            .children(categories(link, state, kit))
    }
}

fn search<S: 'static>(link: &Ties<S>, state: &ScheduleState, kit: &Kit) -> El {
    let own = &link.words.own;
    let layout = measures(kit);
    let get_mut = link.get_mut;
    let next = link.clone();
    let input = TextInput::new(&state.search)
        .label(own.search.clone())
        .placeholder(own.search.clone())
        .width(None)
        .disabled(!link.live)
        .on_edit(move |s: &mut S| &mut get_mut(s).search)
        .on_change(move |s: &mut S, _| get_mut(s).searched())
        .on_submit(move |s: &mut S, tx: &mut Tx| next.find_next(s, tx))
        .build(kit)
        .key(format!("{}/side/search", state.key));
    let mut out = col().self_stretch().gap(layout.space.control).child(input);
    if state.search.text.trim().is_empty() {
        return out;
    }
    let next = link.clone();
    out = out.child(row().child(button(
        kit,
        &own.next,
        format!("{}/side/next", state.key),
        link.live,
        move |s: &mut S, tx| next.find_next(s, tx),
    )));
    if state.missed {
        out = out.child(
            text(own.found_none.clone())
                .readable(kit)
                .key(format!("{}/side/none", state.key))
                .role("status")
                .font(caption(kit))
                .color(kit.c.text_muted)
                .wrap(),
        );
    }
    out
}

fn small<S: 'static>(link: &Ties<S>, state: &ScheduleState, kit: &Kit, width: f32) -> El {
    let own = &link.words.own;
    let layout = measures(kit);
    let span = month_of(state.side.unwrap_or(state.day));
    let date = Date::from_day_number(span[0]);
    let name = date.map_or_else(String::new, |d| {
        format!("{} {}", link.words.month(d.month()), d.year())
    });
    let arrow = |part: &str, label: &String, glyph, to: i64| {
        let get_mut = link.get_mut;
        IconButton::new(glyph)
            .help(label.clone())
            .variant(IconButtonVariant::Ghost)
            .control_size(ControlSize::Small)
            .press_on_return(true)
            .disabled(!link.live || Date::from_day_number(to).is_none())
            .on_press(TxHandler::new(move |s: &mut S, _: &mut Tx| {
                get_mut(s).side = Some(to);
            }))
            .build(kit)
            .key(format!("{}/side/{part}", state.key))
            .label(label.clone())
    };
    let head = row()
        .self_stretch()
        .items_center()
        .gap(layout.space.related)
        .child(strong(kit, name.clone()).grow(1.0))
        .child(arrow(
            "before",
            &own.month_before,
            &glyphs::CHEVRON_LEFT,
            span[0] - 1,
        ))
        .child(arrow(
            "after",
            &own.month_after,
            &glyphs::CHEVRON_RIGHT,
            span[1],
        ));
    let day = (width / 7.0).floor();
    // The days that the calendar shows, unless it shows them as such a month itself.
    let range = state.range();
    let marked = range[1] - range[0] <= WEEKS;
    let count = |day: i64| usize::from(marked && (range[0]..range[1]).contains(&day));
    col()
        .self_stretch()
        .role("group")
        .label(name)
        .gap(layout.space.control)
        .child(head)
        .child(days(link, (state, kit), span, day, (&count, true)))
}

fn categories<S: 'static>(link: &Ties<S>, state: &ScheduleState, kit: &Kit) -> Option<El> {
    if link.categories.is_empty() {
        return None;
    }
    let own = &link.words.own;
    let layout = measures(kit);
    let boxes = link.categories.iter().enumerate().map(|(at, name)| {
        let link = link.clone();
        let shown = state.is_shown(at);
        row()
            .self_stretch()
            .items_center()
            .gap(layout.space.related)
            .child(
                Checkbox::new(shown)
                    .label(name.clone())
                    .disabled(!link.live)
                    .on_toggle_tx(move |s: &mut S, tx: &mut Tx| {
                        link.shows(s, tx, |state| state.set_shown(at, !shown));
                    })
                    .build(kit)
                    .key(format!("{}/side/category/{at}", state.key))
                    .grow(1.0),
            )
            .child(dot(kit, at))
    });
    Some(
        col()
            .self_stretch()
            .role("group")
            .label(own.categories.clone())
            .gap(layout.space.related)
            .child(strong(kit, own.categories.clone()))
            .children(boxes),
    )
}

impl<S: 'static> Ties<S> {
    /// Shows other appointments, and reports it if the chosen one is hidden by that.
    fn shows(&self, s: &mut S, tx: &mut Tx, change: impl Fn(&mut ScheduleState)) {
        let was = (self.get)(s).selected().is_some();
        change((self.get_mut)(s));
        if was && (self.get)(s).selected().is_none() {
            self.send(s, ScheduleEvent::Selected(None), tx);
        }
    }

    /// Goes to the next appointment that the search finds.
    fn find_next(&self, s: &mut S, tx: &mut Tx) {
        let found = next_match((self.get)(s));
        (self.get_mut)(s).missed = found.is_none();
        if let Some(found) = found {
            self.choose(s, &found, tx);
        }
    }
}
