//! `RoadmapView`: lanes of tasks and milestones on a coarse axis (`PLV-040` to `PLV-043`).

use rune::{El, Key, KeyEvent, Tx, TxHandler, col, el, row};
use rune_kit::Kit;

use super::common::{
    Emit, Link, choice, grouped_toolbar, handled, month_of, say, shell, waiting_outline, way,
    with_edge, with_locked, with_pending,
};
use super::desk::{Moves, after, part_at, refuses};
use super::desk_line::{FADED, GRIP_PLACE, ghost, grip};
use super::parts::words;
use super::roadmap_state::{RoadmapEvent, RoadmapLevel, RoadmapState};
use super::text::when;
use super::words::span;
use crate::model::base::{Id, Loadable};
use crate::model::plan::{Kind, Mark, Part, RoadRow, Scheduled};
use crate::model::plot::PlotInput;
use crate::model::time::{DAY_MS, Date, ticks};
use crate::view::messages::{Messages, fill};
use crate::view::patterns::loadable;
use crate::view::render::{clip, pulled, scroll_beside};
use crate::view::tokens::{ChartTokens, PlanningTokens, edged, measures, overline};

/// The width of the names of the lanes.
pub(super) const LANES: f32 = 140.0;
/// The least width that the time keeps beside them.
pub(super) const LEAST: f32 = 120.0;

type Ties<S> = Link<S, RoadmapState, RoadmapEvent>;

/// Lanes of tasks and milestones over months, quarters or years.
///
/// Give it room to grow into: it takes the size its parent gives it.
#[must_use = "build gives the element"]
pub struct RoadmapView<S> {
    name: String,
    link: Ties<S>,
    data: Loadable<()>,
}

/// The title of a lane, or the word for the tasks below none.
fn lane_title<'a>(state: &'a RoadmapState, lane: usize, messages: &'a Messages) -> &'a str {
    let title = state.lanes().get(lane).map_or("", |l| l.title.as_str());
    if title.is_empty() {
        &messages.plan_other_lane
    } else {
        title
    }
}

/// Whether a change of the task waits for the host.
fn waits<S>(link: &Ties<S>, state: &RoadmapState, task: &Id) -> bool {
    link.pending.contains(task) || state.desk.waiting(task)
}

/// The name of a mark.
fn mark_name<S>(link: &Ties<S>, state: &RoadmapState, row: &RoadRow, mark: &Mark) -> String {
    let messages = &link.messages;
    let scheduled = &state.schedule()[mark.task];
    let kind = match scheduled.kind {
        Kind::Milestone => &messages.gantt_milestone,
        Kind::Summary => &messages.gantt_summary,
        _ => &messages.gantt_task,
    };
    let name = fill(
        &messages.plan_mark,
        &[
            ("title", state.plan().tasks()[mark.task].title()),
            ("kind", kind),
            ("when", &when(scheduled, messages, &link.dates)),
            ("lane", lane_title(state, row.lane, messages)),
        ],
    );
    let id = state.plan().tasks()[mark.task].id();
    let name = with_pending(name, waits(link, state, id), messages);
    with_locked(link, name, id)
}

/// Makes the mark there current, says it and reports it.
fn move_to<S: 'static>(link: &Ties<S>, s: &mut S, at: (usize, usize), tx: &mut Tx) {
    let state = (link.get_mut)(s);
    state.row_height = link.high.road;
    let before = state.current.clone();
    let shown = (state.left, state.top);
    let Some(id) = state.select(at) else {
        return;
    };
    let row = &state.rows()[at.0];
    say(tx, mark_name(link, state, row, &row.marks[at.1]));
    let scrolled = (state.left, state.top) != shown;
    if scrolled {
        link.send(s, RoadmapEvent::Scrolled, tx);
    }
    if before.as_ref() != Some(&id) {
        link.send(s, RoadmapEvent::CurrentChanged(id), tx);
    }
}

/// The nearest mark of the next row with marks, up or down.
fn next_row(state: &RoadmapState, down: bool) -> Option<(usize, usize)> {
    let rows = state.rows();
    let Some((row, mark)) = state.current_at() else {
        let first = rows.iter().position(|r| !r.marks.is_empty())?;
        return Some((first, 0));
    };
    let start = rows[row].marks[mark].start_ms;
    let mut others: Box<dyn Iterator<Item = usize>> = if down {
        Box::new(row + 1..rows.len())
    } else {
        Box::new((0..row).rev())
    };
    let to = others.find(|&r| !rows[r].marks.is_empty())?;
    let near = rows[to].marks.iter().enumerate();
    let near = near.min_by_key(|(_, m)| m.start_ms.abs_diff(start))?;
    Some((to, near.0))
}

fn set_level<S: 'static>(link: &Ties<S>, s: &mut S, level: RoadmapLevel, tx: &mut Tx) {
    let state = (link.get_mut)(s);
    let left = state.left;
    if !state.set_level(level) {
        return;
    }
    // The middle stays, so the start of the shown time moves (`RKA-065`).
    let moved = state.left != left;
    link.send(s, RoadmapEvent::LevelChanged(level), tx);
    if moved {
        link.send(s, RoadmapEvent::Scrolled, tx);
    }
}

/// Runs a change of the shown part and reports it, if it moved.
fn scroll<S: 'static>(link: &Ties<S>, s: &mut S, left: f64, top: f64, tx: &mut Tx) {
    let state = (link.get_mut)(s);
    let before = (state.left, state.top);
    state.scroll_to(left, top);
    if (state.left, state.top) != before {
        link.send(s, RoadmapEvent::Scrolled, tx);
    }
}

/// Shows the time `share` widths later.
fn pan<S: 'static>(link: &Ties<S>, s: &mut S, share: f64, tx: &mut Tx) {
    let state = (link.get)(s);
    let width = f64::from(state.size[0]) * state.ms_per_point();
    let (left, top) = (state.left + share * width, state.top);
    scroll(link, s, left, top, tx);
}

fn go_today<S: 'static>(link: &Ties<S>, s: &mut S, tx: &mut Tx) {
    let Some(today) = link.today else { return };
    let state = (link.get)(s);
    let quarter = f64::from(state.size[0]) / 4.0 * state.ms_per_point();
    let left = (today.day_number() * DAY_MS) as f64 - quarter;
    let top = state.top;
    scroll(link, s, left, top, tx);
}

/// The keys of the marks.
fn keys<S: 'static>(link: &Ties<S>, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
    if link.edit_key(s, event, "m", tx) {
        return true;
    }
    let mods = event.mods;
    if mods.cmd || mods.ctrl || mods.alt {
        return false;
    }
    let state = (link.get)(s);
    let at = state.current_at();
    let level = state.level;
    let in_row = |to: fn(usize, usize) -> usize| {
        let (row, mark) = at?;
        let last = state.rows()[row].marks.len().saturating_sub(1);
        Some((row, to(mark, last)))
    };
    let target = match &event.key {
        Key::Left | Key::Right if mods.shift => {
            let share = if event.key == Key::Left { -0.25 } else { 0.25 };
            pan(link, s, share, tx);
            return true;
        }
        Key::Up => next_row(state, false),
        Key::Down => next_row(state, true),
        Key::Left => in_row(|mark, _| mark.saturating_sub(1)).or_else(|| next_row(state, true)),
        Key::Right => in_row(|mark, last| (mark + 1).min(last)).or_else(|| next_row(state, true)),
        Key::Home => in_row(|_, _| 0).or_else(|| next_row(state, true)),
        Key::End => in_row(|_, last| last).or_else(|| next_row(state, true)),
        Key::Enter => {
            if let Some(id) = state.current.clone() {
                let state = (link.get_mut)(s);
                let shown = (state.left, state.top);
                state.go_to(&id);
                if (state.left, state.top) != shown {
                    link.send(s, RoadmapEvent::Scrolled, tx);
                }
                link.send(s, RoadmapEvent::Activated(id), tx);
            }
            return true;
        }
        Key::Text(c) if c == "+" || c == "=" => {
            set_level(link, s, level.farther(-1), tx);
            return true;
        }
        Key::Text(c) if c == "-" => {
            set_level(link, s, level.farther(1), tx);
            return true;
        }
        Key::Text(c) if c.eq_ignore_ascii_case("t") && link.today.is_some() => {
            go_today(link, s, tx);
            return true;
        }
        _ => return false,
    };
    if let Some(target) = target {
        move_to(link, s, target, tx);
    }
    true
}

fn buttons<S: 'static>(link: &Ties<S>, state: &RoadmapState, kit: &Kit, live: bool) -> Vec<El> {
    const LEVELS: [RoadmapLevel; 3] = [
        RoadmapLevel::Month,
        RoadmapLevel::Quarter,
        RoadmapLevel::Year,
    ];
    let messages = kit.ext::<Messages>();
    let key = |name: &str| format!("{}/toolbar/{name}", state.key);
    let chosen = LEVELS.iter().position(|&l| l == state.level()).unwrap_or(0);
    let labels = [
        ("month", messages.gantt_month.as_str()),
        ("quarter", &messages.gantt_quarter),
        ("year", &messages.plan_year),
    ];
    let picked = link.clone();
    let pick = live.then_some(move |s: &mut S, at: usize, tx: &mut Tx| {
        set_level(&picked, s, LEVELS[at], tx);
    });
    let paged = link.clone();
    let today = link.today.map(|_| {
        let link = link.clone();
        move |s: &mut S, tx: &mut Tx| go_today(&link, s, tx)
    });
    // Half of what is shown, so that a part of it stays.
    let page = move |s: &mut S, by: i8, tx: &mut Tx| pan(&paged, s, 0.5 * f64::from(by), tx);
    vec![
        choice(kit, &messages.gantt_zoom, key, &labels, chosen, pick),
        way(kit, key, live, page, today),
    ]
}

/// Where a time stands on the axis.
fn x(state: &RoadmapState, ms: i64) -> f32 {
    ((ms as f64 - state.left) / state.ms_per_point()) as f32
}

/// The first days of the shown units.
fn units(state: &RoadmapState) -> Vec<Date> {
    let day = |ms: f64| Date::from_day_number((ms / DAY_MS as f64).floor() as i64);
    let right = state.left + f64::from(state.size[0]) * state.ms_per_point();
    match day(state.left).zip(day(right)) {
        Some((from, to)) => ticks(state.level().unit(), from, to),
        None => Vec::new(),
    }
}

/// The labels of the units above the axis.
fn heads<S: 'static>(link: &Ties<S>, state: &RoadmapState, kit: &Kit) -> El {
    let messages = &link.messages;
    let space = measures(kit).space;
    let shown = units(state);
    let labels = shown.iter().enumerate().filter_map(|(i, &date)| {
        let at = x(state, date.day_number() * DAY_MS).max(0.0);
        // The first label gives way to the next one.
        let next = shown.get(i + 1);
        let next = next.map_or(f32::INFINITY, |d| x(state, d.day_number() * DAY_MS));
        if next - at < LANES / 2.0 {
            return None;
        }
        let label = match state.level() {
            RoadmapLevel::Month => month_of(date, messages),
            RoadmapLevel::Quarter => {
                let quarter = ((date.month() - 1) / 3 + 1).to_string();
                let quarter = fill(&messages.gantt_quarter_label, &[("quarter", &quarter)]);
                format!("{quarter} {}", date.year())
            }
            RoadmapLevel::Year => date.year().to_string(),
        };
        Some(words(kit, label).absolute(at + space.control, space.control))
    });
    let axis = clip(
        el().grow(1.0)
            .min_w(0.0)
            .h(link.high.head)
            .a11y_hidden()
            .children(labels.collect::<Vec<_>>()),
    );
    let wide = state.beside();
    let mut corner = el().w(wide).h(link.high.head);
    if link.live {
        let (get_mut, range) = (link.get_mut, state.names.range(LANES, LEAST));
        let place = (state.key.as_str(), messages.plan_lane.as_str());
        corner = with_edge(
            kit,
            corner,
            place,
            (wide, range),
            move |s: &mut S, what, _| {
                get_mut(s).widen(what);
            },
        );
    }
    row().self_stretch().child(corner).child(axis)
}

/// The time that a task takes, with its open part.
fn strip_el<S: 'static>(link: &Ties<S>, kit: &Kit, scheduled: &Scheduled, long: f32) -> El {
    let layout = measures(kit);
    let high = link.high.strip;
    if scheduled.kind == Kind::Milestone {
        return el().h(high);
    }
    let wide = long.max(layout.shape.line_strong);
    let strip = el()
        .w(wide)
        .h(high)
        .radius(layout.shape.small)
        .fill(kit.ext::<PlanningTokens>().task);
    // The open part is hollow, as in the portfolio.
    let inset = layout.shape.line;
    let left = (wide * scheduled.progress as f32).max(inset);
    let open = wide - inset - left;
    if open > inset {
        // Round as the strip itself, where the two meet at an end.
        let round = (layout.shape.small - inset).max(0.0);
        let start = if left > inset { 0.0 } else { round };
        let hollow = el()
            .w(open)
            .h(high - 2.0 * inset)
            .corners([start, round, round, start])
            .fill(kit.c.bg_base);
        strip.child(hollow.absolute(left, inset))
    } else {
        strip
    }
}

/// `mark` with the grips at the ends of its time, which may be shorter than the title.
fn with_grips<S: 'static>(link: &Ties<S>, kit: &Kit, mark: El, long: f32) -> El {
    let layout = measures(kit);
    let high = link.high.road - layout.space.control;
    let strip = (high + link.high.title) / 2.0;
    let long_sign = link.high.strip + 2.0 * layout.space.control;
    let top = strip - long_sign / 2.0;
    [0.0, long].into_iter().fold(mark, |mark, end| {
        mark.child(grip(kit, long_sign).absolute(end - GRIP_PLACE / 2.0, top))
    })
}

/// One mark: its title and, below it, the time it takes.
fn mark_el<S: 'static>(
    link: &Ties<S>,
    state: &RoadmapState,
    kit: &Kit,
    (row_at, mark_at): (usize, usize),
) -> El {
    let layout = measures(kit);
    let line = &state.rows()[row_at];
    let mark = &line.marks[mark_at];
    let task = &state.plan().tasks()[mark.task];
    let scheduled = &state.schedule()[mark.task];
    let milestone = scheduled.kind == Kind::Milestone;
    let span = scheduled
        .span
        .map_or([mark.start_ms; 2], |s| [s.start_ms, s.end_ms]);
    let long = x(state, span[1]) - x(state, span[0]);
    let width = x(state, mark.end_ms) - x(state, mark.start_ms) - layout.space.hairline;
    let current = state.current_at() == Some((row_at, mark_at));
    let title = if milestone {
        format!("◆ {}", task.title())
    } else {
        task.title().to_owned()
    };
    let strip = strip_el(link, kit, scheduled, long);
    let press = link.clone();
    let mut out = col()
        .key(format!("{}/mark/{row_at}/{}", state.key, task.id()))
        .role("gridcell")
        .label(mark_name(link, state, line, mark))
        .a11y_selected(current)
        .focusable(false)
        .w(width.max(0.0))
        .h(link.high.road - layout.space.control)
        .justify_center();
    // The edge of the letters breaks the lines of the units and of today behind them.
    let name = row().min_w(0.0);
    if current {
        // An opaque ground under the tint, so that no line shows through the mark.
        let selection = kit.ext::<ChartTokens>().selection;
        let tint = el()
            .w_full()
            .h_full()
            .fill(selection.alpha(selection.a * 0.2));
        out = out
            .fill(kit.c.bg_base)
            .border(layout.shape.line_strong, kit.c.border_focus)
            .child(tint.absolute(0.0, 0.0));
    }
    let title = edged(kit.c.text_base, kit.c.bg_base, |ink| {
        words(kit, title.clone()).color(ink).truncate().min_w(0.0)
    });
    let line_of_title = row()
        .h(link.high.title)
        .items_center()
        .px(layout.space.control)
        .a11y_hidden()
        .child(name.child(title));
    out = out.child(line_of_title).child(strip.a11y_hidden());
    if waits(link, state, task.id()) {
        out = out.child(waiting_outline(kit));
    }
    if state
        .desk
        .shift
        .as_ref()
        .is_some_and(|m| m.task == *task.id())
    {
        out = out.opacity(FADED);
    }
    if link.live && link.editable && (current || !link.touch) {
        let ends = refuses(state, task.id(), Part::Start, &link.locked).is_none();
        if current && ends && state.desk.shift.is_none() {
            out = with_grips(link, kit, out, long);
        }
        let (link, id) = (link.clone(), task.id().clone());
        let corner = [0.0, layout.space.hairline];
        out = pulled(out, link.touch, move |s: &mut S, pull, tx| {
            let part = |x| part_at(x, long, [ends; 2], link.touch);
            link.pull(s, &id, (part, corner), pull, tx);
        });
    }
    handled(link.live, out, |out| {
        out.on_press(TxHandler::new(move |s: &mut S, tx| {
            press.finish(s, false, tx);
            let state = (press.get_mut)(s);
            tx.focus(format!("{}/grid", state.key), false);
            if state.current_at() == Some((row_at, mark_at)) {
                if let Some(id) = state.current.clone() {
                    press.send(s, RoadmapEvent::Activated(id), tx);
                }
            } else {
                move_to(&press, s, (row_at, mark_at), tx);
            }
        }))
    })
}

/// One row: the name of its lane where the lane begins, and the marks in the shown time.
fn row_el<S: 'static>(link: &Ties<S>, state: &RoadmapState, kit: &Kit, at: usize, top: bool) -> El {
    let layout = measures(kit);
    let line = &state.rows()[at];
    // The lane is named where it begins, and at the top where it began before.
    let mut name = row()
        .w(state.beside())
        .h(link.high.road)
        .items_center()
        .px(layout.space.control);
    if line.number == 0 || top {
        let title = lane_title(state, line.lane, &link.messages).to_owned();
        name = name.role("rowheader").label(title.clone()).child(
            words(kit, title)
                .font(overline(kit))
                .truncate()
                .grow(1.0)
                .min_w(0.0)
                .a11y_hidden(),
        );
    }
    let right = state.left + f64::from(state.size[0]) * state.ms_per_point();
    // The mark that a pointer holds stays, also while the time scrolls under it.
    let held = state.current_at().filter(|_| state.desk.grab.is_some());
    // The marks of a row do not overlap, so their ends are in order too.
    let first = line
        .marks
        .partition_point(|m| (m.end_ms as f64) <= state.left);
    let marks = line.marks[first..]
        .iter()
        .take_while(|m| (m.start_ms as f64) < right)
        .count();
    let shown = first..first + marks;
    let held = held.filter(|&(row, mark)| row == at && !shown.contains(&mark));
    let marks = shown.chain(held.map(|held| held.1)).map(|i| {
        mark_el(link, state, kit, (at, i))
            .absolute(x(state, line.marks[i].start_ms), layout.space.hairline)
    });
    let goes = goes(link, state, kit, at);
    let axis = clip(
        el().grow(1.0)
            .min_w(0.0)
            .h(link.high.road)
            .children(marks.collect::<Vec<_>>())
            .children(goes),
    );
    let lines = if line.number == 0 {
        layout.shape.line
    } else {
        0.0
    };
    col()
        .key(format!("{}/row/{at}", state.key))
        .role("row")
        .row_index(at + 1)
        .h(link.high.road)
        .self_stretch()
        .child(el().h(lines).self_stretch().fill(kit.c.border_muted))
        .child(row().h(link.high.road - lines).child(name).child(axis))
}

/// Where the task that is being moved would stand, if that is in this row: at its new time, or in
/// the first row of the lane that it goes to.
fn goes<S>(link: &Ties<S>, state: &RoadmapState, kit: &Kit, at: usize) -> Option<El> {
    let (shift, after) = after(state)?;
    let row = match shift.lane {
        Some(lane) => state.rows().iter().position(|r| r.lane == lane)?,
        None => state.current_at()?.0,
    };
    if row != at {
        return None;
    }
    let layout = measures(kit);
    let span = span(after, Moves::zone(state));
    let left = x(state, span.start_ms);
    let title = state.plan().task(&shift.task)?.title();
    // As wide as its time; a short one has the room of its title beside it.
    let wide = (x(state, span.end_ms) - left).max(layout.size.row);
    let ghost = ghost(kit, title)
        .key(format!("{}/ghost", state.key))
        .w(wide)
        .h(link.high.road - layout.space.control);
    Some(ghost.absolute(left, layout.space.hairline))
}

/// What assistive technology reads of today.
fn today_name<S>(link: &Ties<S>, day: Date) -> String {
    let date = (link.dates)(day);
    fill(&link.messages.plan_today_on, &[("date", &date)])
}

/// The shown rows, with the lines of the units and of today behind them.
fn body<S: 'static>(link: &Ties<S>, state: &RoadmapState, kit: &Kit) -> El {
    let layout = measures(kit);
    let tokens = kit.ext::<PlanningTokens>();
    let top = (state.top.floor() as usize).min(state.rows().len());
    let end = (top + state.rows_in(link.high.road)).min(state.rows().len());
    let height = (end - top) as f32 * link.high.road;
    let line = |at: f32, width: f32, color| {
        (at >= 0.0 && at <= state.size[0]).then(|| {
            el().w(width)
                .h(height)
                .fill(color)
                .a11y_hidden()
                .absolute(state.beside() + at, 0.0)
        })
    };
    let lines: Vec<El> = units(state)
        .iter()
        .filter_map(|d| {
            let at = x(state, d.day_number() * DAY_MS);
            line(at, layout.shape.line, kit.c.border_muted)
        })
        .collect();
    let today = link.today.and_then(|day| {
        let at = x(state, day.day_number() * DAY_MS + DAY_MS / 2);
        let shown = at >= 0.0 && at <= state.size[0];
        shown.then(|| {
            el().key(format!("{}/today", state.key))
                .role("img")
                .label(today_name(link, day))
                .w(layout.shape.line_strong)
                .h(height)
                .fill(tokens.today)
                .absolute(state.beside() + at, 0.0)
        })
    });
    let rows = (top..end).map(|at| row_el(link, state, kit, at, at == top));
    let all = el()
        .w_full()
        .h_full()
        .children(lines)
        .children(today)
        .child(
            col()
                .absolute(0.0, 0.0)
                .w_full()
                .children(rows.collect::<Vec<_>>()),
        );
    if !link.live {
        return clip(all);
    }
    let turn = link.clone();
    scroll_beside(
        clip(all),
        move |s: &mut S, input, tx| {
            if let PlotInput::Wheel { dx, dy, .. } = input {
                let state = (turn.get)(s);
                let left = state.left - f64::from(dx) * state.ms_per_point();
                let top = state.top - f64::from(dy / turn.high.road);
                scroll(&turn, s, left, top, tx);
            }
        },
        None,
    )
}

impl<S: 'static> RoadmapView<S> {
    /// The view named `name` to assistive technology. `get` and `get_mut` find its state.
    pub fn new(
        name: impl Into<String>,
        get: fn(&S) -> &RoadmapState,
        get_mut: fn(&mut S) -> &mut RoadmapState,
    ) -> RoadmapView<S> {
        RoadmapView {
            name: name.into(),
            link: Link::new(get, get_mut),
            data: Loadable::Ready(()),
        }
    }

    /// Draws a line in the middle of this day and offers to go there. The view reads no clock.
    pub fn today(mut self, today: Date) -> RoadmapView<S> {
        self.link.today = Some(today);
        self
    }

    /// Marks the tasks whose change the host has not decided yet (`RKA-085`).
    pub fn pending(mut self, tasks: impl IntoIterator<Item = Id>) -> RoadmapView<S> {
        self.link.pending = std::rc::Rc::new(tasks.into_iter().collect());
        self
    }

    /// Lets the user move tasks and their ends, by dragging, by keys and by buttons. Off unless
    /// turned on: a host turns it on when it answers [`RoadmapEvent::Proposed`].
    pub fn editable(mut self, editable: bool) -> RoadmapView<S> {
        self.link.editable = editable;
        self
    }

    /// Lets the user also move a task to another lane, where the view is
    /// [`RoadmapView::editable`] and shows a lane for each top-level summary task: the task
    /// becomes a part of that one, with [`PlanChange::Place`]. Lanes of the host stay as they are.
    ///
    /// [`PlanChange::Place`]: crate::model::plan::PlanChange::Place
    pub fn structure(mut self, structure: bool) -> RoadmapView<S> {
        self.link.structured = structure;
        self
    }

    /// The tasks that the user cannot change.
    pub fn locked(mut self, tasks: impl IntoIterator<Item = Id>) -> RoadmapView<S> {
        self.link.locked = std::rc::Rc::new(tasks.into_iter().collect());
        self
    }

    /// Shows the preset of this state instead of the roadmap.
    pub fn data(mut self, data: Loadable<()>) -> RoadmapView<S> {
        self.data = data;
        self
    }

    /// Writes dates in the host's way instead of `2 Mar 2026`.
    pub fn format_date(mut self, format: impl Fn(Date) -> String + 'static) -> RoadmapView<S> {
        self.link.dated(format);
        self
    }

    /// Reports each completed action.
    pub fn on_event(
        mut self,
        f: impl Fn(&mut S, RoadmapEvent, &mut Tx) + 'static,
    ) -> RoadmapView<S> {
        let emit: Emit<S, RoadmapEvent> = std::rc::Rc::new(f);
        self.link.emit = Some(emit);
        self
    }

    /// The element.
    pub fn build(mut self, s: &S, kit: &Kit) -> El {
        self.link.dressed(kit);
        let state = (self.link.get)(s);
        let ready = matches!(self.data, Loadable::Ready(()));
        let tools = grouped_toolbar(&state.key, kit, buttons(&self.link, state, kit, ready));
        let root = shell(&state.key, kit).child(tools);
        if !ready {
            let key = format!("{}/state", state.key);
            return root.child(loadable(key, &self.data, kit, |()| el()));
        }
        let mut layer = Vec::new();
        let (above, below) =
            self.link
                .around(state, kit, state.size[0] + state.beside(), &mut layer);
        root.children(above)
            .child(self.grid(state, kit))
            .children(below)
            .children(layer)
    }

    /// The lanes alone, without handlers, for a story whose host has no state.
    #[cfg(feature = "stories")]
    pub(super) fn picture(mut self, state: &RoadmapState, kit: &Kit) -> El {
        self.link.dressed(kit);
        self.link.live = false;
        self.grid(state, kit)
    }

    fn grid(&self, state: &RoadmapState, kit: &Kit) -> El {
        let link = self.link.clone();
        let count = state.lanes().len().to_string();
        let mut room = el()
            .grow(1.0)
            .self_stretch()
            .min_h(0.0)
            .child(body(&link, state, kit).absolute(0.0, 0.0).w_full().h_full());
        let measure = link.clone();
        room = handled(link.live, room, |room| {
            room.on_layout_tx(move |s: &mut S, [_, _, width, height], _| {
                (measure.get_mut)(s).lay([width, height], measure.high.road);
            })
        });
        let mut summary = fill(&link.messages.plan_lanes, &[("count", &count)]);
        if let Some(today) = link.today {
            summary = format!("{summary}, {}", today_name(&link, today));
        }
        if link.editable {
            summary = format!("{summary}. {}", link.edit.roadmap_keys);
        }
        let mut grid = col()
            .key(format!("{}/grid", state.key))
            .role("grid")
            .label(self.name.clone())
            .description(summary)
            .row_count(state.rows().len())
            .focusable(true)
            .grow(1.0)
            .self_stretch()
            .min_h(0.0)
            .child(heads(&link, state, kit))
            .child(room);
        let keys_of = link.clone();
        grid = handled(link.live, grid, |grid| {
            grid.on_key(move |s: &mut S, event, tx| keys(&keys_of, s, event, tx))
        });
        let top = state.top.floor() as usize;
        if let Some((row, mark)) = state.current_at()
            && (top..top + state.rows_in(link.high.road)).contains(&row)
        {
            let task = &state.plan().tasks()[state.rows()[row].marks[mark].task];
            grid = grid.active_descendant(format!("{}/mark/{row}/{}", state.key, task.id()));
        }
        grid
    }
}
