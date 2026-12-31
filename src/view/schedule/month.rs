//! A month by days. Where a day has little room it shows dots, and the list of the chosen day
//! stands below (`CHR-017`).

use rune::{El, ScrollSpec, Tx, TxHandler, col, el, row};
use rune_kit::Kit;

use super::agenda::entry;
use super::hours::{bar, day_number, heading};
use super::input::Ties;
use super::parts::{ink, line, quiet, signs, strong};
use super::state::{ScheduleState, part};
use super::view::nothing;
use crate::model::plan::{WeekLayout, lay_week};
use crate::model::schedule::{Found, Occurrence};
use crate::model::time::{DAY_MS, Date};
use crate::view::messages::fill;
use crate::view::patterns::people;
use crate::view::render::clip;
use crate::view::tokens::{PlanningTokens, caption, measures};

/// The least width of a day with room for titles.
const LEAST_TITLES: f32 = 72.0;
/// How many dots a narrow day has at most.
const DOTS: usize = 4;

struct Draw<'a> {
    state: &'a ScheduleState,
    kit: &'a Kit,
    found: &'a Found,
    month: [i64; 2],
    width: f32,
    height: f32,
    /// The height of the number and of a line of a day.
    head: f32,
    lane: f32,
    dots: bool,
}

pub(super) fn body<S: 'static>(link: &Ties<S>, state: &ScheduleState, kit: &Kit) -> El {
    let layout = measures(kit);
    let [from, to] = state.range();
    let weeks = (to - from) / 7;
    let found = state.found();
    let width = (state.size[0] / 7.0).floor();
    let dots = width < LEAST_TITLES;
    let head = caption(kit).line_height + layout.space.related;
    let lane = caption(kit).line_height + layout.space.control;
    let names = layout.size.row.min(head);
    let height = if dots {
        (head + layout.space.group).max(layout.target)
    } else {
        ((state.size[1] - names) / weeks.max(1) as f32).floor()
    };
    let draw = Draw {
        state,
        kit,
        found: &found,
        month: state.month_days(),
        width,
        height,
        head,
        lane,
        dots,
    };
    let titles = (0..7).map(|day| {
        let name = link.words.weekday(link.first + day);
        col()
            .role("columnheader")
            .label(name.clone())
            .w(width)
            .h(names)
            .items_center()
            .child(quiet(kit, name))
    });
    let spans = found.occurrences.iter().enumerate();
    let spans: Vec<_> = spans
        .map(|(at, o)| {
            let [first, after] = o.when.days(state.zone());
            (first, after, at)
        })
        .collect();
    let weeks = (0..weeks).map(|at| week(link, &draw, &spans, from + at * 7));
    let grid = col()
        .key(format!("{}/month", state.key))
        .child(row().role("row").children(titles.collect::<Vec<_>>()))
        .children(weeks.collect::<Vec<_>>());
    if !dots {
        return grid;
    }
    col()
        .key(format!("{}/monthlist", state.key))
        .grow(1.0)
        .self_stretch()
        .min_h(0.0)
        .gap(layout.space.group)
        .child(grid)
        .child(day_list(link, &draw))
}

fn week<S: 'static>(
    link: &Ties<S>,
    draw: &Draw<'_>,
    spans: &[(i64, i64, usize)],
    start: i64,
) -> El {
    let lanes = if draw.dots {
        DOTS
    } else {
        ((draw.height - draw.head) / draw.lane).floor().max(1.0) as usize
    };
    let laid = lay_week(spans, start, lanes);
    let cells = (0..7).map(|column| cell(link, draw, &laid, start + column as i64, column));
    let mut out = el()
        .role("row")
        .w(7.0 * draw.width)
        .h(draw.height)
        .child(row().children(cells.collect::<Vec<_>>()));
    if !draw.dots {
        let bars = laid.bars.iter().map(|bar| {
            let occurrence = &draw.found.occurrences[bar.what];
            let shown = item(link, draw, occurrence, [bar.before, bar.after], start)
                .w(f32::from(bar.length) * draw.width - 2.0 * measures(draw.kit).space.hairline)
                .h(draw.lane - measures(draw.kit).space.hairline);
            shown.absolute(
                f32::from(bar.column) * draw.width + measures(draw.kit).space.hairline,
                draw.head + bar.lane as f32 * draw.lane,
            )
        });
        out = out.children(bars.collect::<Vec<_>>());
    }
    clip(out)
}

/// An appointment in a week: a bar over whole days, a dot with its time on one day.
fn item<S: 'static>(
    link: &Ties<S>,
    draw: &Draw<'_>,
    occurrence: &Occurrence,
    beyond: [bool; 2],
    week: i64,
) -> El {
    let (state, kit) = (draw.state, draw.kit);
    let layout = measures(kit);
    let id = part(&occurrence.id);
    // The part of a later week has a key of its own.
    let key = if beyond[0] && week > state.range()[0] {
        format!("{}/item/{id}/{week}", state.key)
    } else {
        format!("{}/item/{id}", state.key)
    };
    let [first, after] = occurrence.when.days(state.zone());
    if occurrence.when.is_days() || after - first > 1 {
        return bar(link, state, kit, occurrence, beyond).key(key);
    }
    let item = &state.schedule().appointments()[occurrence.at];
    let marks = state.desk.marks(&occurrence.id, &link.locked);
    let label = link
        .words
        .occurrence(state.schedule(), state.zone(), occurrence, marks);
    let label = people::described(label, people::said(kit, state.desk.others(&occurrence.id)));
    let start = link.words.time(occurrence.when.wall(state.zone())[0]);
    let mut out = row()
        .key(key)
        .role("gridcell")
        .label(label)
        .a11y_selected(marks.selected)
        .items_center()
        .gap(layout.space.control)
        .px(layout.space.hairline)
        .radius(layout.shape.small)
        .hover(kit.c.hover)
        .child(dot(kit, item.color_number()))
        .child(quiet(kit, start))
        .child(line(kit, item.title()).grow(1.0))
        .children(signs(kit, marks, item));
    if marks.selected || marks.waiting {
        let tokens = kit.ext::<PlanningTokens>();
        let edge = if marks.waiting {
            tokens.pending
        } else {
            kit.c.border_focus
        };
        out = out.border(layout.shape.line_strong, edge);
    }
    link.item(state, kit, out, (&occurrence.id, None))
}

pub(super) fn dot(kit: &Kit, color: usize) -> El {
    let layout = measures(kit);
    let side = layout.space.related;
    el().w(side)
        .h(side)
        .radius(layout.shape.full)
        .fill(ink(kit, color))
        .a11y_hidden()
}

fn cell<S: 'static>(
    link: &Ties<S>,
    draw: &Draw<'_>,
    laid: &WeekLayout,
    day: i64,
    column: usize,
) -> El {
    let (state, kit) = (draw.state, draw.kit);
    let layout = measures(kit);
    let tokens = kit.ext::<PlanningTokens>();
    let date = Date::from_day_number(day);
    let outside = day < draw.month[0] || day >= draw.month[1];
    let today = link.today(state) == Some(day);
    let number = date.map_or_else(String::new, |d| d.day().to_string());
    let item = &laid.days[column];
    let works = date.is_none_or(|d| state.calendar.as_ref().is_none_or(|c| c.is_working(d)));
    let here = state.day == day;
    let mut head = row()
        .self_stretch()
        .h(draw.head)
        .items_center()
        .px(layout.space.hairline)
        .child(day_number(kit, number, today, outside));
    if draw.dots {
        head = head.justify_center();
    } else if item.hidden > 0 {
        let count = item.hidden.to_string();
        let more = fill(&link.words.own.more, &[("count", &count)]);
        head = head
            .child(el().grow(1.0))
            .child(strong(kit, more).color(kit.c.text_muted));
    }
    let mut out = col()
        .key(format!("{}/day/{day}", state.key))
        .role("gridcell")
        .label(link.slot_name(state, day, None))
        .a11y_selected(here)
        .w(draw.width)
        .h(draw.height)
        .fill(if works {
            tokens.working
        } else {
            tokens.non_working
        })
        .child(head);
    if draw.dots && !item.all.is_empty() {
        let dots = item.all.iter().take(DOTS).map(|&at| {
            let at = draw.found.occurrences[at].at;
            dot(kit, state.schedule().appointments()[at].color_number())
                .w(layout.space.control)
                .h(layout.space.control)
        });
        out = out.child(
            row()
                .self_stretch()
                .justify_center()
                .gap(layout.space.hairline)
                .children(dots.collect::<Vec<_>>()),
        );
    }
    out = if here {
        out.border(layout.shape.line_strong, kit.c.border_focus)
    } else {
        // Each cell draws two of its edges, so that no line is drawn twice.
        let line = layout.shape.line;
        out.border_sides([line, 0.0, 0.0, line], kit.c.border_muted)
    };
    if !link.live {
        return out;
    }
    let (link, dots) = (link.clone(), draw.dots);
    if link.layered {
        let link = link.clone();
        out = out.on_secondary_press(move |s: &mut S, at, tx| {
            link.free_menu(s, (day, None), at, tx);
        });
    }
    out.focusable(false)
        .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
            link.keep_focus(s, tx);
            let state = (link.get)(s);
            let minute = state.minute;
            // The list below has what a narrow day holds; a wide one opens at the second press.
            if state.day == day && !dots {
                link.open_day(s, day, tx);
            } else {
                link.go(s, day, minute, tx);
            }
        }))
}

/// What takes place on the chosen day, below a month of dots.
fn day_list<S: 'static>(link: &Ties<S>, draw: &Draw<'_>) -> El {
    let (state, kit) = (draw.state, draw.kit);
    let day = state.day;
    let here = state.at(day * DAY_MS, (day + 1) * DAY_MS);
    let list = col()
        .key(format!("{}/daylist", state.key))
        .role("list")
        .label(link.words.full_day(day))
        .self_stretch()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .child(heading(kit, link.words.full_day(day)));
    if here.is_empty() {
        return list.child(nothing(link, kit));
    }
    let entries = here
        .iter()
        .enumerate()
        .map(|(at, o)| entry(link, state, kit, (o, at, here.len()), None));
    list.children(entries.collect::<Vec<_>>())
}
