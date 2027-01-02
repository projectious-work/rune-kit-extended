//! Days by hours: the times at the left, the line of whole days above and the appointments beside
//! each other (`CHR-010` to `CHR-016`).

use rune::{Align, Drag, El, Phase, ScrollPos, ScrollSpec, Tx, TxHandler, col, el, row};
use rune_kit::Kit;

use super::desk::Part;
use super::input::Ties;
use super::parts::{face, ghost, handle_depth, line, quiet, signs, strong};
use super::state::{Look, ScheduleMode, ScheduleState, Span, part as key_of};
use super::view::{TIMES, times};
use super::words::MINUTE_MS;
use crate::model::plan::lay_week;
use crate::model::schedule::{Crowd, Occurrence, Placed, When, pack};
use crate::model::time::{DAY_MS, Date, Zone};
use crate::view::messages::fill;
use crate::view::patterns::people;
use crate::view::render::{clip, scroll_at_edges};
use crate::view::tokens::{PlanningTokens, caption, measures, overline};

const HOUR_MS: i64 = 3_600_000;
/// The least width of one of several appointments beside each other.
const LEAST_LANE: f32 = 40.0;
/// How many lines of whole days there are at most.
const LONG_LANES: usize = 3;
/// How far beyond the shown hours the slots are built, in points.
const BEYOND: f32 = 120.0;
/// Where a drag scrolls the hours by itself, and how fast.
const EDGE: f32 = 36.0;
const SPEED: f32 = 480.0;
/// How far a pointer moves before a press is a drag.
const SLOP: f32 = 4.0;

/// What a build draws from.
struct Draw<'a> {
    state: &'a ScheduleState,
    kit: &'a Kit,
    look: Look,
    /// The first day.
    start: i64,
    /// The room of the times.
    left: f32,
    found: std::rc::Rc<crate::model::schedule::Found>,
}

impl Draw<'_> {
    fn x(&self, day: i64) -> f32 {
        self.left + (day - self.start) as f32 * self.look.day
    }

    /// The place of a wall-clock time within a day, from its top.
    fn y(&self, wall: i64, day: i64) -> f32 {
        (wall - day * DAY_MS).clamp(0, DAY_MS) as f32 / HOUR_MS as f32 * self.look.hour
    }

    fn days(&self) -> std::ops::Range<i64> {
        self.start..self.start + self.look.days
    }
}

pub(super) fn body<S: 'static>(link: &Ties<S>, state: &ScheduleState, kit: &Kit) -> El {
    let draw = Draw {
        state,
        kit,
        look: state.look.get(),
        start: state.first_day(),
        left: times(state),
        found: state.found(),
    };
    let layout = measures(kit);
    col()
        .key(format!("{}/hours", state.key))
        .grow(1.0)
        .self_stretch()
        .min_h(0.0)
        .child(heads(link, &draw))
        .child(whole_days(link, &draw))
        .child(
            el().self_stretch()
                .h(layout.shape.line)
                .fill(kit.c.border_base),
        )
        .child(hours(link, &draw))
}

/// The names of the zones and the days.
fn heads<S: 'static>(link: &Ties<S>, draw: &Draw<'_>) -> El {
    let (state, kit) = (draw.state, draw.kit);
    let layout = measures(kit);
    let zone = |name: &str| {
        quiet(kit, name.to_owned())
            .w(TIMES)
            .align(Align::End)
            .px(layout.space.control)
    };
    let mut zones = vec![zone(state.label.as_deref().unwrap_or_default())];
    zones.extend(state.second.as_ref().map(|(_, name)| zone(name)));
    let today = link.today(state);
    let days = draw.days().map(|day| {
        let date = Date::from_day_number(day);
        let number = date.map_or_else(String::new, |d| d.day().to_string());
        let name = date.map_or_else(String::new, |d| link.words.weekday(d.weekday() as u8));
        let is_today = today == Some(day);
        let mut head = row()
            .key(format!("{}/head/{day}", state.key))
            .role("columnheader")
            .label(link.slot_name(state, day, None))
            .w(draw.look.day)
            .h(layout.size.row)
            .items_center()
            .justify_center()
            .gap(layout.space.control)
            .child(quiet(kit, name));
        head = head.child(day_number(kit, number, is_today, false));
        if link.live && state.mode != ScheduleMode::Day {
            let link = link.clone();
            head = head
                .focusable(false)
                .hover(kit.c.hover)
                .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                    link.open_day(s, day, tx)
                }));
        }
        head
    });
    row()
        .role("row")
        .self_stretch()
        .items_center()
        .children(zones)
        .children(days.collect::<Vec<_>>())
}

/// The number of a day; today stands on a full ground, not only in another color.
pub(super) fn day_number(kit: &Kit, number: String, today: bool, faint: bool) -> El {
    let layout = measures(kit);
    let side = caption(kit).line_height + layout.space.control;
    let words = if today {
        strong(kit, number).color(kit.c.text_contrast)
    } else if faint {
        quiet(kit, number)
    } else {
        strong(kit, number)
    };
    let mut out = col()
        .min_w(side)
        .h(side)
        .items_center()
        .justify_center()
        .radius(layout.shape.full)
        .child(words);
    if today {
        out = out.fill(kit.c.bg_accent);
    }
    out
}

/// The appointments on whole days, in lines above the hours.
fn whole_days<S: 'static>(link: &Ties<S>, draw: &Draw<'_>) -> El {
    let (state, kit) = (draw.state, draw.kit);
    let layout = measures(kit);
    let zone = state.zone();
    let all = &draw.found.occurrences;
    let long = all
        .iter()
        .enumerate()
        .filter(|(_, o)| state.is_long(&o.when));
    let last = draw.start + draw.look.days;
    let ranges: Vec<_> = long
        .map(|(at, o)| {
            let [from, to] = o.when.days(zone);
            (from, to.min(last), at)
        })
        .filter(|&(from, to, _)| from < to)
        .collect();
    let laid = lay_week(&ranges, draw.start, LONG_LANES);
    let hidden = |day: i64| laid.days[(day - draw.start) as usize].hidden;
    let crowded = draw.days().any(|day| hidden(day) > 0);
    let lanes = laid.bars.iter().map(|b| b.lane + 1).max().unwrap_or(1);
    let lanes = if crowded { LONG_LANES } else { lanes };
    let high = caption(kit).line_height + layout.space.related;
    let height = lanes as f32 * high + layout.space.control;

    let cells = draw.days().map(|day| all_day_cell(link, draw, day, height));
    let mut items: Vec<El> = cells.collect();
    for bar in &laid.bars {
        let day = draw.start + i64::from(bar.column);
        let width = f32::from(bar.length) * draw.look.day - layout.space.hairline;
        let bar_at = &all[bar.what];
        let out = long_item(link, draw, bar_at, [bar.before, bar.after])
            .w(width)
            .h(high - layout.space.hairline);
        items.push(out.absolute(draw.x(day), bar.lane as f32 * high));
    }
    for day in draw.days().filter(|&day| hidden(day) > 0) {
        let top = (LONG_LANES - 1) as f32 * high;
        let more = more(link, draw, (day, "long"), hidden(day)).h(high);
        items.push(more.w(draw.look.day).absolute(draw.x(day), top));
    }
    if let Some(draft) = state
        .desk
        .draft
        .as_ref()
        .filter(|d| state.is_long(&d.after))
    {
        let [from, to] = draft.after.days(zone);
        let (from, to) = (from.max(draw.start), to.min(last));
        if from < to {
            let title = line(kit, state.desk.title(&draft.occurrence));
            let out = ghost(kit, false)
                .child(title)
                .w((to - from) as f32 * draw.look.day - layout.space.hairline)
                .h(high - layout.space.hairline);
            items.push(out.absolute(draw.x(from), 0.0));
        }
    }
    clip(
        el().role("row")
            .self_stretch()
            .h(height)
            .child(
                quiet(kit, link.words.own.all_day.clone())
                    .w(draw.left)
                    .align(Align::End)
                    .px(layout.space.control)
                    .absolute(0.0, layout.space.hairline),
            )
            .children(items),
    )
}

fn all_day_cell<S: 'static>(link: &Ties<S>, draw: &Draw<'_>, day: i64, height: f32) -> El {
    let (state, kit) = (draw.state, draw.kit);
    let name = format!(
        "{}, {}",
        link.words.own.all_day,
        link.slot_name(state, day, None)
    );
    let mut cell = el()
        .key(format!("{}/allday/{day}", state.key))
        .role("gridcell")
        .label(name)
        .w(draw.look.day)
        .h(height)
        .border_sides(
            [0.0, 0.0, 0.0, measures(kit).shape.line],
            kit.c.border_muted,
        );
    if link.live && link.layered {
        let link = link.clone();
        cell = cell.on_secondary_press(move |s: &mut S, at, tx| {
            link.free_menu(s, (day, None), at, tx);
        });
    }
    if link.live && link.editable {
        let link = link.clone();
        cell = cell
            .focusable(false)
            .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                link.keep_focus(s, tx);
                if let Some(when) = Date::from_day_number(day).and_then(When::day) {
                    link.begin_new(s, when, false, tx);
                }
            }));
    }
    cell.absolute(draw.x(day), 0.0)
}

/// An appointment as a bar across days. Signs say that it goes on beyond them.
pub(super) fn bar<S: 'static>(
    link: &Ties<S>,
    state: &ScheduleState,
    kit: &Kit,
    occurrence: &Occurrence,
    [before, after]: [bool; 2],
) -> El {
    let layout = measures(kit);
    let item = &state.schedule().appointments()[occurrence.at];
    let marks = state.desk.marks(&occurrence.id, &link.locked);
    let title = if before {
        format!("‹ {}", item.title())
    } else {
        item.title().to_owned()
    };
    let label = link
        .words
        .occurrence(state.schedule(), state.zone(), occurrence, marks);
    let label = people::described(label, people::said(kit, state.desk.others(&occurrence.id)));
    let out = face(kit, item, marks)
        .role("gridcell")
        .label(label)
        .a11y_selected(marks.selected)
        .items_center()
        .px(layout.space.control)
        .gap(layout.space.control)
        .child(line(kit, title).grow(1.0))
        .children(signs(kit, marks, item))
        .children(after.then(|| line(kit, "›")));
    link.item(state, kit, out, (&occurrence.id, None))
}

fn long_item<S: 'static>(
    link: &Ties<S>,
    draw: &Draw<'_>,
    occurrence: &Occurrence,
    beyond: [bool; 2],
) -> El {
    let state = draw.state;
    bar(link, state, draw.kit, occurrence, beyond).key(format!(
        "{}/item/{}",
        state.key,
        key_of(&occurrence.id)
    ))
}

/// How many more there are, which leads to the day.
fn more<S: 'static>(link: &Ties<S>, draw: &Draw<'_>, (day, name): (i64, &str), count: usize) -> El {
    let (state, kit) = (draw.state, draw.kit);
    let own = &link.words.own;
    let count = count.to_string();
    let said = [
        ("count", count.as_str()),
        ("day", &link.words.full_day(day)),
    ];
    let mut out = col()
        .key(format!("{}/more/{day}/{name}", state.key))
        .role("button")
        .selection_enabled(false)
        .label(fill(&own.more_named, &said))
        .items_center()
        .justify_center()
        .radius(measures(kit).shape.small)
        .hover(kit.c.hover)
        .child(strong(kit, fill(&own.more, &[("count", &count)])).color(kit.c.text_accent));
    if link.live {
        let link = link.clone();
        out = out
            .focusable(false)
            .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                link.open_day(s, day, tx)
            }));
    }
    out
}

/// The scrolled hours.
fn hours<S: 'static>(link: &Ties<S>, draw: &Draw<'_>) -> El {
    let (state, look) = (draw.state, draw.look);
    let height = 24.0 * look.hour;
    let mut sheet = el()
        .self_stretch()
        .h(height)
        .children(slots(link, draw))
        .children(time_labels(link, draw));
    for day in draw.days() {
        sheet = sheet.children(day_items(link, draw, day));
    }
    sheet = sheet
        .children(draft(link, draw))
        .children(drawn(link, draw))
        .children(now(link, draw));
    let mut out = col()
        .key(format!("{}/scroll", state.key))
        .grow(1.0)
        .min_h(0.0)
        .self_stretch()
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .child(sheet);
    out = scroll_at_edges(out, EDGE, SPEED);
    if link.live {
        let link = link.clone();
        let mounted = link.clone();
        out = out.on_mount(move |s: &mut S, _| (mounted.get_mut)(s).anew = true);
        let hour = look.hour;
        out = out.on_scroll_offset_state(move |s: &mut S, at: ScrollPos, tx| {
            let state = (link.get_mut)(s);
            state.viewport = at.viewport[1];
            if let Some((key, [x, y])) = state.returning(at.viewport[1]) {
                tx.scroll_to_instant(key, x, y);
                return;
            }
            if state.settled || at.viewport[1] <= 0.0 {
                state.offset = at.offset[1];
                return;
            }
            // The day begins with its work, not at midnight.
            state.settled = true;
            let first = f32::from(state.morning()) - 30.0;
            let top = state.keep.take().unwrap_or(first) / 60.0 * hour;
            state.offset = top.clamp(0.0, at.max[1].max(0.0));
            tx.scroll_to_instant(format!("{}/scroll", state.key), 0.0, state.offset);
        });
    }
    out.w(draw.left + look.days as f32 * look.day)
}

/// The slots of the hours that are in view: the ground, and what the cursor goes over.
fn slots<S: 'static>(link: &Ties<S>, draw: &Draw<'_>) -> Vec<El> {
    let (state, kit, look) = (draw.state, draw.kit, draw.look);
    let tokens = kit.ext::<PlanningTokens>();
    let layout = measures(kit);
    let high = f32::from(look.slot) / 60.0 * look.hour;
    let shown = if state.viewport > 0.0 && !state.whole.get() {
        [
            state.offset - BEYOND,
            state.offset + state.viewport + BEYOND,
        ]
    } else {
        [0.0, f32::MAX]
    };
    let cursor = state.slot_of(state.minute);
    let slots = (0..24 * 60 / look.slot).map(|at| (at, at * look.slot));
    let slots = slots.filter(|&(at, _)| {
        let top = f32::from(at) * high;
        top + high > shown[0] && top < shown[1]
    });
    let rows = slots.map(|(at, minute)| {
        let cells = draw.days().map(|day| {
            let here = state.day == day && minute == cursor && state.selected().is_none();
            let ground = if state.works(day, minute) {
                tokens.working
            } else {
                tokens.non_working
            };
            // Half hours have no line of their own on an empty ground: only a fainter one.
            let edge = if minute % 60 == 0 {
                kit.c.border_muted
            } else {
                kit.c.border_muted.alpha(kit.c.border_muted.a * 0.4)
            };
            let line = layout.shape.line;
            let mut cell = el()
                .key(format!("{}/slot/{day}/{minute}", state.key))
                .role("gridcell")
                .label(link.slot_name(state, day, Some(minute)))
                .a11y_selected(here)
                .w(look.day)
                .h(high)
                .fill(ground);
            cell = if here && link.live {
                cell.border(layout.shape.line_strong, kit.c.border_focus)
            } else {
                cell.border_sides([line, 0.0, 0.0, line], edge)
            };
            if !link.live {
                return cell;
            }
            let link = link.clone();
            let cell = pointed(&link, cell, (day, minute));
            cell.focusable(false)
                .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                    link.keep_focus(s, tx);
                    let state = (link.get)(s);
                    // A second press on the same slot asks for an appointment there.
                    let again = state.day == day && state.slot_of(state.minute) == minute;
                    if again && state.selected().is_none() {
                        link.request(s, tx);
                    } else {
                        link.select(s, None, tx);
                        link.go(s, day, minute, tx);
                    }
                }))
        });
        row()
            .role("row")
            .key(format!("{}/hour/{minute}", state.key))
            .row_index(usize::from(at) + 1)
            .children(cells.collect::<Vec<_>>())
            .absolute(draw.left, f32::from(at) * high)
    });
    rows.collect()
}

/// What the second button and a drag do on a free slot. With a finger a drag scrolls.
fn pointed<S: 'static>(link: &Ties<S>, mut cell: El, (day, minute): (i64, u16)) -> El {
    if link.layered {
        let link = link.clone();
        cell = cell.on_secondary_press(move |s: &mut S, at, tx| {
            link.free_menu(s, (day, Some(minute)), at, tx);
        });
    }
    if !link.editable || link.touch {
        return cell;
    }
    let link = link.clone();
    cell.on_drag(move |s: &mut S, drag: &mut Drag, tx| {
        let state = (link.get_mut)(s);
        let look = state.look.get();
        if drag.phase == Phase::Down {
            state.span = Some(Span {
                day,
                from: minute,
                to: minute,
                slot: look.slot,
                offset: state.offset,
                moved: false,
            });
            return;
        }
        let offset = state.offset;
        let Some(span) = &mut state.span else { return };
        span.moved |= drag.dy.abs() > SLOP;
        let high = f32::from(span.slot) / 60.0 * look.hour.max(1.0);
        let by = ((drag.dy + offset - span.offset) / high).round() as i32;
        let last = i32::from((24 * 60 - 1) / span.slot);
        let at = (i32::from(span.from / span.slot) + by).clamp(0, last);
        span.to = at.unsigned_abs() as u16 * span.slot;
        if drag.phase == Phase::Up {
            // The press beside an unmoved one does the rest.
            if drag.cancelled() || !span.moved {
                state.span = None;
            } else {
                link.drawn(s, tx);
            }
        }
    })
}

/// The time that the user draws for a new appointment.
fn drawn<S: 'static>(link: &Ties<S>, draw: &Draw<'_>) -> Option<El> {
    let (state, kit) = (draw.state, draw.kit);
    let span = state.span.as_ref().filter(|span| span.moved)?;
    if !draw.days().contains(&span.day) {
        return None;
    }
    let layout = measures(kit);
    let [start, end] = span.wall();
    let when = state.desk.time_of([start, end])?;
    let (top, bottom) = (draw.y(start, span.day), draw.y(end, span.day));
    let words = strong(kit, link.words.short(&when, state.zone()));
    let out = clip(ghost(kit, false).child(words))
        .key(format!("{}/drawn", state.key))
        .w(draw.look.day - layout.space.control)
        .h((bottom - top).max(least_height(kit)));
    Some(out.absolute(draw.x(span.day), top))
}

/// The times at the left, in one zone or two. Each stands beside its line.
fn time_labels<S: 'static>(link: &Ties<S>, draw: &Draw<'_>) -> Vec<El> {
    let (state, kit) = (draw.state, draw.kit);
    let layout = measures(kit);
    let half = caption(kit).line_height / 2.0;
    let mut out = Vec::new();
    let label = |text: String| {
        quiet(kit, text)
            .w(TIMES)
            .align(Align::End)
            .px(layout.space.control)
    };
    for hour in 1..24_u16 {
        let top = f32::from(hour) * draw.look.hour - half;
        let key = |zone| format!("{}/time/{zone}/{hour}", state.key);
        let time = label((link.words.times)(hour * 60)).key(key(1));
        out.push(time.absolute(0.0, top));
        let Some((zone, _)) = &state.second else {
            continue;
        };
        // Of the first day shown: the distance of two zones may change within a week.
        let wall = draw.start * DAY_MS + i64::from(hour) * HOUR_MS;
        let there = state.zone().instant_of_wall(wall);
        let there = there.map(|at| zone.wall_millis(at));
        if let Some(there) = there {
            out.push(
                label(link.words.time(there))
                    .key(key(2))
                    .absolute(TIMES, top),
            );
        }
    }
    out
}

/// The part of a time within a day, if it has one there.
fn within(when: &When, day: i64, zone: &Zone) -> Option<[i64; 2]> {
    let [start, end] = when.wall(zone);
    let [from, to] = [day * DAY_MS, (day + 1) * DAY_MS];
    let inside = start < to && (end > from || start >= from);
    inside.then(|| [start.max(from), end.min(to)])
}

fn day_items<S: 'static>(link: &Ties<S>, draw: &Draw<'_>, day: i64) -> Vec<El> {
    let (state, kit, look) = (draw.state, draw.kit, draw.look);
    let layout = measures(kit);
    let all = &draw.found.occurrences;
    let timed = all
        .iter()
        .enumerate()
        .filter(|(_, o)| !state.is_long(&o.when));
    let ranges: Vec<_> = timed
        .filter_map(|(at, o)| {
            let [start, end] = within(&o.when, day, state.zone())?;
            Some((start, end, at))
        })
        .collect();
    // At least one line of text high.
    let least = caption(kit).line_height + 2.0 * layout.space.hairline;
    let least = (least / look.hour * HOUR_MS as f32) as i64;
    let room = look.day - layout.space.control;
    let most = ((room / LEAST_LANE).floor() as usize).max(2);
    let packed = pack(&ranges, least, most);
    let blocks = packed.placed.iter().map(|placed| {
        let first = all[placed.what].when.days(state.zone())[0] == day || day == draw.start;
        block(link, draw, (day, first), placed)
    });
    let crowds = packed.crowds.iter().map(|crowd| {
        let Crowd { span, count, lanes } = *crowd;
        let width = room / lanes as f32;
        let (top, bottom) = (draw.y(span[0], day), draw.y(span[1], day));
        let name = format!("{}", (span[0] - day * DAY_MS) / MINUTE_MS);
        more(link, draw, (day, &name), count)
            .fill(kit.c.layer_02)
            .w(width)
            .h((bottom - top - layout.space.hairline).max(least_height(kit)))
            .absolute(draw.x(day) + width * (lanes - 1) as f32, top)
    });
    blocks.chain(crowds).collect()
}

fn least_height(kit: &Kit) -> f32 {
    caption(kit).line_height + measures(kit).space.hairline
}

/// An appointment within one day. `first` says that this is its first part shown, which has the
/// key and the name.
fn block<S: 'static>(
    link: &Ties<S>,
    draw: &Draw<'_>,
    (day, first): (i64, bool),
    placed: &Placed,
) -> El {
    let (state, kit) = (draw.state, draw.kit);
    let layout = measures(kit);
    let occurrence = &draw.found.occurrences[placed.what];
    let item = &state.schedule().appointments()[occurrence.at];
    let marks = state.desk.marks(&occurrence.id, &link.locked);
    let width = (draw.look.day - layout.space.control) / placed.lanes as f32;
    let top = draw.y(placed.span[0], day);
    let bottom = draw.y(placed.span[1], day);
    let height = (bottom - top - layout.space.hairline).max(least_height(kit));
    let small = caption(kit).line_height;
    let lines = ((height - layout.space.hairline) / small).floor().max(1.0) as usize;
    let time = link.words.short(&occurrence.when, state.zone());
    let mut words = col().grow(1.0).min_w(0.0).px(layout.space.control);
    if lines > 1 {
        // The time keeps a line, and what is said of it where there is room; the title gets the
        // others, up to three.
        let below: Vec<&str> = [item.place_text(), item.note_text()]
            .into_iter()
            .flatten()
            .take(lines.saturating_sub(2))
            .collect();
        let title = lines.saturating_sub(1 + below.len()).clamp(1, 3);
        words = words
            .pt(layout.space.hairline)
            .child(strong(kit, item.title()).wrap().max_lines(title))
            .child(
                row()
                    .gap(layout.space.control)
                    .min_w(0.0)
                    .child(quiet(kit, time).color(kit.c.text_base))
                    .children(signs(kit, marks, item)),
            );
        words = words.children(below.into_iter().map(|more| quiet(kit, more)));
    } else {
        words = words.child(
            row()
                .gap(layout.space.control)
                .min_w(0.0)
                .child(strong(kit, item.title()))
                .children(signs(kit, marks, item)),
        );
    }
    let id = key_of(&occurrence.id);
    let key = if first {
        format!("{}/item/{id}", state.key)
    } else {
        format!("{}/item/{id}/{day}", state.key)
    };
    let mut out = face(kit, item, marks)
        .key(key)
        .w(width - layout.space.hairline)
        .h(height)
        .child(words);
    out = if first {
        let label = link
            .words
            .occurrence(state.schedule(), state.zone(), occurrence, marks);
        let label = people::described(label, people::said(kit, state.desk.others(&occurrence.id)));
        out.role("gridcell")
            .label(label)
            .a11y_selected(marks.selected)
    } else {
        out.a11y_hidden()
    };
    out = link.item(state, kit, clip(out), (&occurrence.id, None));
    let part = |part| link.side_of(state, kit, (&occurrence.id, None), (part, false));
    let depth = handle_depth(kit).min(height / 3.0);
    let wide = width - layout.space.hairline;
    if first
        && occurrence.when.wall(state.zone())[0] >= day * DAY_MS
        && let Some(handle) = part(Part::Start)
    {
        let handle = handle
            .key(format!("{}/start/{id}", state.key))
            .w(wide)
            .h(depth);
        out = out.child(handle.absolute(0.0, 0.0));
    }
    let ends_here = occurrence.when.wall(state.zone())[1] <= (day + 1) * DAY_MS;
    if ends_here && let Some(handle) = part(Part::End) {
        let handle = handle
            .key(format!("{}/end/{id}", state.key))
            .w(wide)
            .h(depth);
        out = out.child(handle.absolute(0.0, height - depth));
    }
    let left = draw.x(day) + width * placed.lane as f32;
    out.absolute(left, top)
}

/// Where the held appointment would go, on each of its days.
fn draft<S: 'static>(link: &Ties<S>, draw: &Draw<'_>) -> Vec<El> {
    let (state, kit) = (draw.state, draw.kit);
    let Some(draft) = &state.desk.draft else {
        return Vec::new();
    };
    if state.is_long(&draft.after) {
        return Vec::new();
    }
    let layout = measures(kit);
    let time = link.words.short(&draft.after, state.zone());
    let parts = draw.days().filter_map(|day| {
        let [start, end] = within(&draft.after, day, state.zone())?;
        let (top, bottom) = (draw.y(start, day), draw.y(end, day));
        let height = (bottom - top - layout.space.hairline).max(least_height(kit));
        let words = strong(
            kit,
            format!("{time} {}", state.desk.title(&draft.occurrence)),
        );
        let out = clip(ghost(kit, false).child(words))
            .w(draw.look.day - layout.space.control)
            .h(height);
        Some(out.absolute(draw.x(day), top))
    });
    parts.collect()
}

/// The line of the hour now.
fn now<S: 'static>(link: &Ties<S>, draw: &Draw<'_>) -> Vec<El> {
    let Some(now) = link.now else {
        return Vec::new();
    };
    let wall = draw.state.zone().wall_millis(now);
    let day = wall.div_euclid(DAY_MS);
    if !draw.days().contains(&day) {
        return Vec::new();
    }
    let (kit, layout) = (draw.kit, measures(draw.kit));
    let color = kit.ext::<PlanningTokens>().today;
    let top = draw.y(wall, day);
    let strong = layout.shape.line_strong;
    let dot = layout.space.related;
    let time = fill(&link.words.own.now, &[("time", &link.words.time(wall))]);
    vec![
        el().key(format!("{}/now", draw.state.key))
            .w(draw.look.day)
            .h(strong)
            .fill(color)
            .a11y_hidden()
            .absolute(draw.x(day), top - strong / 2.0),
        el().key(format!("{}/now/time", draw.state.key))
            .w(dot)
            .h(dot)
            .radius(layout.shape.full)
            .fill(color)
            .role("note")
            .label(time)
            .absolute(draw.x(day) - dot / 2.0, top - dot / 2.0),
    ]
}

/// The style of a head above a list of days.
pub(super) fn heading(kit: &Kit, value: String) -> El {
    line(kit, value).font(overline(kit)).color(kit.c.text_muted)
}
