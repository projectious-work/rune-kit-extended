//! The rows of the bookings: the hours above, the names at the left and what is booked. Only what
//! is in view is built (`RSC-012`).

use rune::{El, ScrollPos, Tx, TxHandler, col, el, icon, row};
use rune_kit::{Kit, glyphs};

use super::booking::{HOURS, names_of};
use super::booking_input::{Ties, is_open};
use super::booking_state::{BookingState, BookingZoom, Look, Rows};
use super::parts::{face, ghost, handle_depth, line, quiet, signs, strong};
use super::state::part;
use super::words::MINUTE_MS;
use crate::model::schedule::{Bookable, Placed, pack};
use crate::model::time::{DAY_MS, Date};
use crate::view::messages::fill;
use crate::view::patterns::columns::Edge;
use crate::view::patterns::people;
use crate::view::render::{clip, scroll_at_edges};
use crate::view::tokens::{PlanningTokens, caption, measures};

/// How many bookings of one time stand above each other in a row before they become a number.
const LANES: usize = 3;
/// How far beyond the view the slots are built, in points.
const BEYOND: f32 = 160.0;
/// How high the rows in a picture may be together: no picture is higher.
const MOST_HIGH: f32 = 10_000.0;
/// The least width of a booking with a title, and with a second line.
const TITLED: f32 = 36.0;
const TIMED: f32 = 76.0;
/// The room of the name of a day above a week.
const DAY_NAME: f32 = 72.0;
/// Where a drag scrolls by itself, and how fast.
const EDGE: f32 = 36.0;
const SPEED: f32 = 480.0;

struct Draw<'a> {
    state: &'a BookingState,
    kit: &'a Kit,
    look: Look,
    rows: std::rc::Rc<Rows>,
    days: [i64; 2],
    /// The width of all hours.
    width: f32,
    /// The part of the hours that is in view, with some room beyond it.
    shown: [f32; 2],
}

pub(super) fn body<S: 'static>(link: &Ties<S>, state: &BookingState, kit: &Kit) -> El {
    let look = state.look.get();
    let days = state.range();
    let whole = state.whole.get();
    let shown = if state.viewport[0] > 0.0 && !whole {
        let left = state.offset[0];
        [left - BEYOND, left + state.viewport[0] + BEYOND]
    } else {
        [0.0, f32::MAX]
    };
    let draw = Draw {
        state,
        kit,
        look,
        rows: state.rows(),
        days,
        width: (days[1] - days[0]) as f32 * 24.0 * look.hour,
        shown,
    };
    let count = state.resources.len();
    let from = (state.offset[1] / look.row).floor().max(0.0) as usize;
    let high = if state.viewport[1] > 0.0 {
        (state.viewport[1] / look.row).ceil() as usize + 2
    } else {
        // Not known yet: a screen full.
        40
    };
    let mut from = from.saturating_sub(1).min(count);
    let mut to = (from + high).min(count);
    if whole {
        (from, to) = (0, count.min((MOST_HIGH / look.row) as usize));
    }
    // A booking that is dragged must not lose its element while the view scrolls.
    let held = state.desk.grab.as_ref().and_then(|g| g.row.as_ref());
    if let Some(held) = held.and_then(|row| state.row_of(row)) {
        (from, to) = (from.min(held), to.max(held + 1));
    }
    let room = |rows: usize| el().h(rows as f32 * look.row);
    let rows = (from..to).map(|at| resource_row(link, &draw, at));
    let full = look.names + draw.width;
    let sheet = col()
        .w(full)
        .child(heads(link, &draw))
        .child(room(from))
        .children(rows.collect::<Vec<_>>())
        .child(room(count - to));
    let mut out = col()
        .key(format!("{}/scroll", state.key))
        .grow(1.0)
        .min_h(0.0)
        .min_w(0.0)
        .self_stretch()
        .scroll_xy()
        .child(sheet);
    out = scroll_at_edges(out, EDGE, SPEED);
    if link.live {
        let link = link.clone();
        let mounted = link.clone();
        out = out.on_mount(move |s: &mut S, _| (mounted.get_mut)(s).anew = true);
        out = out.on_scroll_offset_state(move |s: &mut S, at: ScrollPos, tx| {
            let state = (link.get_mut)(s);
            state.viewport = at.viewport;
            if at.viewport[0] > 0.0 && std::mem::take(&mut state.anew) && state.settled {
                // Back where the user left it.
                let [x, y] = state.offset;
                tx.scroll_to_instant(format!("{}/scroll", state.key), x, y);
                return;
            }
            state.offset = at.offset;
            if state.settled || at.viewport[0] <= 0.0 {
                return;
            }
            // The view begins just before the hours of work, at a time that has a label, or with
            // the cursor where that is out of view.
            state.settled = true;
            let before = match state.zoom {
                BookingZoom::Day => i64::from(state.morning() / 60).saturating_sub(1),
                BookingZoom::Week => i64::from(state.morning() / 60 / 6 * 6),
            };
            let left = state.x(state.day * DAY_MS + before * 60 * MINUTE_MS);
            state.offset[0] = left.clamp(0.0, at.max[0].max(0.0));
            let _ = state.bring_in(state.slot(), state.row);
            let [x, y] = state.offset;
            tx.scroll_to_instant(format!("{}/scroll", state.key), x, y);
        });
    }
    out
}

/// The hours of a day, or the days of a week with some of their hours.
fn heads<S: 'static>(link: &Ties<S>, draw: &Draw<'_>) -> El {
    let (state, kit, look) = (draw.state, draw.kit, draw.look);
    let layout = measures(kit);
    let small = caption(kit).line_height;
    let mut hours = el()
        .w(draw.width)
        .h(look.head)
        .fill(kit.c.bg_base)
        .border_sides([0.0, 0.0, layout.shape.line, 0.0], kit.c.border_base);
    let day = state.zoom == BookingZoom::Day;
    let step = if day { 1 } else { 6 };
    for date in draw.days[0]..draw.days[1] {
        let start = state.x(date * DAY_MS);
        if !day {
            let of = Date::from_day_number(date);
            let weekday = of.map_or(0, |d| d.weekday() as u8);
            let number = of.map_or(0, Date::day);
            let name = format!("{} {number}", link.words.weekday(weekday));
            let mut words = strong(kit, name);
            let today = link.now.map(|now| state.zone().wall_millis(now));
            if today.is_some_and(|now| now.div_euclid(DAY_MS) == date) {
                words = words.color(kit.c.text_accent);
            }
            let head = col()
                .role("columnheader")
                .label(link.words.full_day(date))
                .w(DAY_NAME)
                .px(layout.space.control)
                .child(words);
            // The day stays named while its hours are scrolled.
            let wide = 24.0 * look.hour;
            let left = state.offset[0].clamp(start, start + wide - DAY_NAME);
            hours = hours.child(head.absolute(left, layout.space.hairline));
        }
        for hour in (0..24_u16).step_by(step) {
            let left = start + f32::from(hour) * look.hour;
            if left + look.hour * (step as f32) < draw.shown[0] || left > draw.shown[1] {
                continue;
            }
            let time = (link.words.times)(hour * 60);
            let mut label = quiet(kit, time.clone()).px(layout.space.control);
            if day {
                label = col().role("columnheader").label(time).child(label);
            }
            let top = look.head - small - layout.space.control;
            hours = hours.child(label.absolute(left, top));
        }
    }
    let mut corner = col()
        .w(look.names)
        .h(look.head)
        .justify_end()
        .px(layout.space.control)
        .pb(layout.space.control)
        .role("columnheader")
        .label(link.words.own.resource.clone())
        .fill(kit.c.bg_base)
        .border_sides([0.0, 0.0, layout.shape.line, 0.0], kit.c.border_base)
        .child(quiet(kit, link.words.own.resource.clone()));
    if link.live {
        let edge = Edge {
            key: format!("{}/edge", state.key),
            label: &link.words.own.resource,
            width: look.names,
            range: state.names.range(names_of(state), HOURS),
            ink: kit.c.border_muted,
        };
        let get_mut = link.get_mut;
        corner = corner.child(edge.build(kit, move |s: &mut S, what, _| {
            get_mut(s).names.change(what);
        }));
    }
    row()
        .role("row")
        .row_index(1)
        .w(look.names + draw.width)
        .h(look.head)
        .fill(kit.c.bg_base)
        .sticky_top(0.0)
        // Later siblings stay below it while they scroll.
        .child(corner.sticky_left(0.0))
        .child(hours)
}

fn resource_row<S: 'static>(link: &Ties<S>, draw: &Draw<'_>, at: usize) -> El {
    let (state, kit, look) = (draw.state, draw.kit, draw.look);
    let resource = &state.resources[at];
    let zone = state.zone();
    let empty = Vec::new();
    let all = draw.rows.of.get(at).unwrap_or(&empty);
    let ranges: Vec<_> = all
        .iter()
        .map(|&what| {
            let [start, end] = draw.rows.found.occurrences[what].when.wall(zone);
            (start, end, what)
        })
        .collect();
    let packed = pack(&ranges, 1, LANES);
    let shared = packed.placed.iter().filter(|p| p.lanes > 1).count();
    let shared = shared + packed.crowds.iter().map(|c| c.count).sum::<usize>();
    let mut sheet = el()
        .w(draw.width)
        .h(look.row)
        .children(slots(link, draw, at));
    if let Some(now) = link.now.map(|now| zone.wall_millis(now))
        && (draw.days[0]..draw.days[1]).contains(&now.div_euclid(DAY_MS))
    {
        let wide = measures(kit).shape.line_strong;
        let mark = el()
            .w(wide)
            .h(look.row)
            .fill(kit.ext::<PlanningTokens>().today)
            .a11y_hidden();
        sheet = sheet.child(mark.absolute(state.x(now) - wide / 2.0, 0.0));
    }
    for placed in &packed.placed {
        let [start, end] = placed.span.map(|wall| state.x(wall));
        let held = state.desk.grab.as_ref();
        let id = &draw.rows.found.occurrences[placed.what].id;
        let held = held.is_some_and(|g| g.id == *id);
        if held || (end >= draw.shown[0] && start <= draw.shown[1]) {
            sheet = sheet.child(booking(link, draw, resource, placed));
        }
    }
    for crowd in &packed.crowds {
        let [start, end] = crowd.span.map(|wall| state.x(wall));
        let high = look.row / crowd.lanes as f32;
        let more = fill(&link.words.own.more, &[("count", &crowd.count.to_string())]);
        let out = col()
            .w((end - start).max(TITLED))
            .h(high)
            .items_center()
            .child(strong(kit, more).color(kit.c.danger.fg));
        sheet = sheet.child(out.absolute(start, high * (crowd.lanes - 1) as f32));
    }
    sheet = sheet.children(draft(link, draw, resource));
    row()
        .key(format!("{}/row/{}", state.key, resource.id().key_part()))
        .role("row")
        .row_index(at + 2)
        .w(look.names + draw.width)
        .h(look.row)
        .child(name(link, draw, at, shared).sticky_left(0.0))
        .child(clip(sheet))
}

/// The name of a resource with its detail and, where bookings overlap, how many.
fn name<S: 'static>(link: &Ties<S>, draw: &Draw<'_>, at: usize, shared: usize) -> El {
    let (state, kit, look) = (draw.state, draw.kit, draw.look);
    let layout = measures(kit);
    let resource = &state.resources[at];
    let own = &link.words.own;
    let bookings = draw.rows.of.get(at).map_or(0, Vec::len);
    let mut parts = vec![resource.name().to_owned()];
    parts.extend(resource.detail_text().map(str::to_owned));
    parts.push(link.words.count(bookings));
    let conflict = (shared > 0).then(|| fill(&own.conflicts, &[("count", &shared.to_string())]));
    parts.extend(conflict.clone());
    let second = match conflict {
        Some(conflict) => Some(
            row()
                .items_center()
                .gap(layout.space.control)
                .child(
                    icon(&glyphs::WARNING, layout.icon.small)
                        .color(kit.c.danger.icon)
                        .a11y_hidden(),
                )
                .child(line(kit, conflict).color(kit.c.danger.fg).shrink()),
        ),
        None => resource.detail_text().map(|detail| quiet(kit, detail)),
    };
    col()
        .key(format!("{}/name/{}", state.key, resource.id().key_part()))
        .role("rowheader")
        .label(parts.join(", "))
        .w(look.names)
        .h(look.row)
        .justify_center()
        .px(layout.space.control)
        .fill(kit.c.bg_base)
        .border_sides(
            [0.0, layout.shape.line, layout.shape.line, 0.0],
            kit.c.border_muted,
        )
        .child(strong(kit, resource.name()))
        .children(second)
}

/// The slots in view, which say when the resource can be booked.
fn slots<S: 'static>(link: &Ties<S>, draw: &Draw<'_>, at: usize) -> Vec<El> {
    let (state, kit, look) = (draw.state, draw.kit, draw.look);
    let layout = measures(kit);
    let tokens = kit.ext::<PlanningTokens>();
    let resource = &state.resources[at];
    let id = resource.id().key_part();
    let width = f32::from(look.slot) / 60.0 * look.hour;
    let mut out = Vec::new();
    for day in draw.days[0]..draw.days[1] {
        let start = state.x(day * DAY_MS);
        for number in 0..24 * 60 / look.slot {
            let (minute, left) = (number * look.slot, start + f32::from(number) * width);
            if left + width < draw.shown[0] || left > draw.shown[1] {
                continue;
            }
            let here = state.row == at
                && state.day == day
                && state.slot_of(state.minute) == minute
                && state.selected().is_none();
            let edge = if number == 0 || minute % 60 != 0 {
                kit.c.border_muted.alpha(kit.c.border_muted.a * 0.4)
            } else {
                kit.c.border_muted
            };
            let edge = if number == 0 && state.zoom == BookingZoom::Week {
                kit.c.border_strong
            } else {
                edge
            };
            let line = layout.shape.line;
            let mut cell = el()
                .key(format!("{}/slot/{id}/{day}/{minute}", state.key))
                .role("gridcell")
                .label(link.slot_name(state, (at, day, minute)))
                .a11y_selected(here)
                .w(width)
                .h(look.row)
                .fill(if is_open(resource, day, minute) {
                    tokens.working
                } else {
                    tokens.non_working
                });
            cell = if here && link.live {
                cell.border(layout.shape.line_strong, kit.c.border_focus)
            } else {
                cell.border_sides([0.0, 0.0, line, line], edge)
            };
            if link.live {
                let link = link.clone();
                cell = cell.focusable(false).on_press(TxHandler::new(
                    move |s: &mut S, tx: &mut Tx| {
                        press(&link, s, (at, day, minute), tx);
                    },
                ));
            }
            out.push(cell.absolute(left, 0.0));
        }
    }
    out
}

/// A press puts the cursor on a slot; a second one asks for a booking there.
fn press<S: 'static>(
    link: &Ties<S>,
    s: &mut S,
    (row, day, minute): (usize, i64, u16),
    tx: &mut Tx,
) {
    link.keep_focus(s, tx);
    let state = (link.get)(s);
    let here = (state.row, state.day, state.slot_of(state.minute));
    if here == (row, day, minute) && state.selected().is_none() {
        link.enter(s, tx);
    } else {
        link.select(s, None, tx);
        link.go(s, row, (day, i64::from(minute)), tx);
    }
}

fn booking<S: 'static>(
    link: &Ties<S>,
    draw: &Draw<'_>,
    resource: &Bookable,
    placed: &Placed,
) -> El {
    let (state, kit, look) = (draw.state, draw.kit, draw.look);
    let layout = measures(kit);
    let occurrence = &draw.rows.found.occurrences[placed.what];
    let item = &state.schedule().appointments()[occurrence.at];
    let mut marks = state.desk.marks(&occurrence.id, &link.locked);
    // A booking of several resources is chosen in the row of the cursor.
    let of_row = state.resource() == Some(resource.id());
    marks.selected &= of_row;
    let gap = layout.space.hairline;
    let [start, end] = placed.span.map(|wall| state.x(wall));
    let width = (end - start - gap).max(layout.space.related);
    let high = (look.row - layout.space.control) / placed.lanes as f32;
    let small = caption(kit).line_height;
    let before = placed.span[0] < draw.days[0] * DAY_MS;
    let after = placed.span[1] > draw.days[1] * DAY_MS;
    let mut words = col()
        .grow(1.0)
        .min_w(0.0)
        .justify_center()
        .px(layout.space.control);
    if width >= TITLED {
        let title = if before {
            format!("‹ {}", item.title())
        } else {
            item.title().to_owned()
        };
        words = words.child(
            row()
                .min_w(0.0)
                .items_center()
                .gap(layout.space.control)
                .child(strong(kit, title))
                .children(signs(kit, marks, item))
                .children(after.then(|| line(kit, "›"))),
        );
        if high >= 2.0 * small && width >= TIMED {
            let time = link.words.short(&occurrence.when, state.zone());
            words = words.child(line(kit, time));
        }
    }
    let label = link
        .words
        .occurrence(state.schedule(), state.zone(), occurrence, marks);
    let mut label = people::described(label, people::said(kit, state.desk.others(&occurrence.id)));
    if placed.lanes > 1 {
        let others = state.desk.schedule.conflicts(
            resource.id(),
            &occurrence.when,
            Some(&occurrence.id),
            state.zone(),
        );
        let others = link.words.titles(state.schedule(), &others);
        label = format!(
            "{label}, {}",
            fill(&link.words.own.taken, &[("others", &others)])
        );
    }
    let key = |name: &str| {
        let row = resource.id().key_part();
        format!("{}/{name}/{row}/{}", state.key, part(&occurrence.id))
    };
    let mut out = face(kit, item, marks)
        .key(key("item"))
        .role("gridcell")
        .label(label)
        .a11y_selected(marks.selected)
        .w(width)
        .h(high - gap)
        .child(words);
    if placed.lanes > 1 && !marks.selected {
        let conflict = kit.ext::<PlanningTokens>().conflict;
        out = out.border(layout.shape.line, conflict);
    }
    let of = (&occurrence.id, Some(resource.id()));
    out = link.item(state, kit, clip(out), of);
    let handle = (of_row && !after).then(|| link.end_of(state, kit, of, true));
    if let Some(handle) = handle.flatten() {
        let depth = handle_depth(kit).min(width / 2.0);
        let handle = handle.key(key("end")).w(depth).h(high - gap);
        out = out.child(handle.absolute(width - depth, 0.0));
    }
    let top = layout.space.hairline + high * placed.lane as f32;
    out.absolute(start, top)
}

/// Where the held booking would go in this row.
fn draft<S: 'static>(link: &Ties<S>, draw: &Draw<'_>, resource: &Bookable) -> Option<El> {
    let (state, kit) = (draw.state, draw.kit);
    let layout = measures(kit);
    let draft = state.desk.draft.as_ref()?;
    if draft.to.as_ref() != Some(resource.id()) {
        return None;
    }
    let taken = !state.desk.conflicts().is_empty();
    let [start, end] = draft.after.wall(state.zone()).map(|wall| state.x(wall));
    let time = link.words.short(&draft.after, state.zone());
    let title = state.desk.title(&draft.occurrence);
    let out = ghost(kit, taken)
        .justify_center()
        .child(strong(kit, title))
        .child(line(kit, time))
        .w((end - start - layout.space.hairline).max(layout.space.related))
        .h(draw.look.row - layout.space.control);
    Some(clip(out).absolute(start, layout.space.hairline))
}
