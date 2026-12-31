//! The twelve months of a year, whose days say how much takes place (`REC-023`).

use rune::{El, ScrollPos, ScrollSpec, Tx, TxHandler, col, el, row};
use rune_kit::Kit;

use super::input::Ties;
use super::parts::{quiet, strong};
use super::state::{ScheduleState, month_of};
use crate::model::plan::week_start;
use crate::model::time::Date;
use crate::view::tokens::{caption, measures};

/// The least width of a day and of a month.
const DAY: f32 = 24.0;
const WIDEST: f32 = 48.0;
/// The most columns of months.
const COLUMNS: f32 = 4.0;
/// How strong the ground of a day is with one appointment and with many.
const TINTS: [f32; 4] = [0.0, 0.18, 0.34, 0.5];

/// How many appointments each day of the range has. The work grows with the appointments and the
/// days, not with the length of the appointments.
fn counts(state: &ScheduleState, [from, to]: [i64; 2]) -> Vec<usize> {
    let days = (to - from).max(0) as usize;
    let mut steps = vec![0_isize; days + 1];
    for occurrence in &state.found().occurrences {
        let [first, after] = occurrence.when.days(state.zone());
        let (first, after) = (first.max(from), after.min(to));
        if first < after {
            steps[(first - from) as usize] += 1;
            steps[(after - from) as usize] -= 1;
        }
    }
    let mut sum = 0;
    let running = steps.iter().take(days).map(|step| {
        sum += step;
        sum.unsigned_abs()
    });
    running.collect()
}

pub(super) fn body<S: 'static>(link: &Ties<S>, state: &ScheduleState, kit: &Kit) -> El {
    let layout = measures(kit);
    let [from, to] = state.range();
    let counts = counts(state, [from, to]);
    let gap = layout.space.section;
    let room = state.size[0] + gap;
    let least = DAY.max(layout.target.min(state.size[0] / 7.0));
    let columns = (room / (7.0 * least + gap)).floor().clamp(1.0, COLUMNS);
    // The months share the whole width, as long as the days stay together.
    let widest = ((room / columns - gap) / 7.0).floor();
    // A year that nearly fits the height is shown whole.
    let small = caption(kit).line_height + layout.space.control;
    let lines = (12.0 / columns).ceil();
    let deep = ((state.size[1] / lines - gap - 2.0 * small) / 6.0).floor();
    let day = if deep >= least {
        widest.min(deep)
    } else {
        widest
    };
    let day = day.clamp(DAY, WIDEST);
    let columns = columns as usize;
    // The months of a line start this far down.
    let at = state.date().map_or(0, |d| d.month() - 1);
    let line = usize::from(at.unsigned_abs()) / columns;
    let top = line as f32 * (6.0 * day + 2.0 * small + gap);
    let mut months = Vec::with_capacity(12);
    let mut start = from;
    while start < to && months.len() < 12 {
        let [first, after] = month_of(start);
        let many = |day: i64| counts.get((day - from) as usize).copied().unwrap_or(0);
        months.push(month(link, (state, kit), [first, after], day, &many));
        start = after;
    }
    let mut shown = Vec::new();
    while !months.is_empty() {
        let rest = months.split_off(columns.min(months.len()));
        shown.push(row().w_full().justify_between().gap(gap).children(months));
        months = rest;
    }
    let mut out = col()
        .key(format!("{}/scroll", state.key))
        .grow(1.0)
        .min_h(0.0)
        .self_stretch()
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .child(col().gap(gap).pb(gap).children(shown));
    if link.live {
        let link = link.clone();
        let mounted = link.clone();
        out = out.on_mount(move |s: &mut S, _| (mounted.get_mut)(s).anew = true);
        out = out.on_scroll_offset_state(move |s: &mut S, at: ScrollPos, tx| {
            let state = (link.get_mut)(s);
            if let Some((key, [x, y])) = state.returning(at.viewport[1]) {
                tx.scroll_to_instant(key, x, y);
                return;
            }
            state.offset = at.offset[1];
            if !state.settled && at.viewport[1] > 0.0 {
                // The month of the cursor comes first where not the whole year has room.
                state.settled = true;
                if top + at.viewport[1] / 2.0 > at.viewport[1] && at.max[1] > 0.0 {
                    let top = top.min(at.max[1]);
                    tx.scroll_to_instant(format!("{}/scroll", state.key), 0.0, top);
                }
            }
        });
    }
    out
}

fn month<S: 'static>(
    link: &Ties<S>,
    (state, kit): (&ScheduleState, &Kit),
    span: [i64; 2],
    side: f32,
    count: &dyn Fn(i64) -> usize,
) -> El {
    let name = Date::from_day_number(span[0]).map_or(1, Date::month);
    let name = link.words.month(name);
    col()
        .role("group")
        .label(name.clone())
        .gap(measures(kit).space.control)
        .child(strong(kit, name))
        .child(days(link, (state, kit), span, side, (count, false)))
}

/// The days of one month. `beside` says that they stand beside the calendar, where a press goes to
/// a day without opening it.
pub(super) fn days<S: 'static>(
    link: &Ties<S>,
    (state, kit): (&ScheduleState, &Kit),
    [first, after]: [i64; 2],
    side: f32,
    (count, beside): (&dyn Fn(i64) -> usize, bool),
) -> El {
    let layout = measures(kit);
    let names = (0..7).map(|day| {
        let name = link.words.weekday(link.first + day);
        // One letter is enough above a column of numbers; the days say their whole name.
        let letter: String = name.chars().take(1).collect();
        col()
            .w(side)
            .items_center()
            .child(quiet(kit, letter).a11y_hidden())
    });
    let start = week_start(first, link.first);
    let weeks = (0..6).map(|week| {
        let days = (0..7).map(|column| {
            let day = start + week * 7 + column;
            if day < first || day >= after {
                return el().w(side).h(side);
            }
            cell(link, (state, kit), day, side, (count(day), beside))
        });
        row().role("row").children(days.collect::<Vec<_>>())
    });
    col()
        .gap(layout.space.control)
        .child(row().children(names.collect::<Vec<_>>()))
        .child(col().children(weeks.collect::<Vec<_>>()))
}

fn cell<S: 'static>(
    link: &Ties<S>,
    (state, kit): (&ScheduleState, &Kit),
    day: i64,
    side: f32,
    (count, beside): (usize, bool),
) -> El {
    let layout = measures(kit);
    let date = Date::from_day_number(day);
    let number = date.map_or_else(String::new, |d| d.day().to_string());
    let today = link.today(state) == Some(day);
    let mut name = link.words.full_day(day);
    if today {
        name = format!("{name}, {}", link.words.base.gantt_today);
    }
    if count > 0 && !beside {
        name = format!("{name}, {}", link.words.count(count));
    }
    let tint = TINTS[count.min(TINTS.len() - 1)];
    let words = if today {
        strong(kit, number).color(kit.c.text_contrast)
    } else {
        quiet(kit, number).color(kit.c.text_base)
    };
    let ground = if today {
        kit.c.bg_accent
    } else {
        kit.c.bg_accent.alpha(kit.c.bg_accent.a * tint)
    };
    let inner = (side - layout.space.hairline).max(caption(kit).line_height);
    let mut face = col()
        .w(inner)
        .h(inner)
        .items_center()
        .justify_center()
        .radius(layout.shape.small)
        .fill(ground)
        .child(words);
    if state.day == day {
        face = face.border(layout.shape.line_strong, kit.c.border_focus);
    }
    let out = col()
        .key(if beside {
            format!("{}/side/day/{day}", state.key)
        } else {
            format!("{}/day/{day}", state.key)
        })
        .role("gridcell")
        .label(name)
        .a11y_selected(state.day == day)
        .w(side)
        .h(side)
        .items_center()
        .justify_center()
        .child(face);
    if !link.live {
        return out;
    }
    let link = link.clone();
    out.focusable(false)
        .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
            if beside {
                let minute = (link.get)(s).minute;
                link.go(s, day, minute, tx);
            } else {
                link.open_day(s, day, tx);
            }
        }))
}
