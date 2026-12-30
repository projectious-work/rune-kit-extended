//! `CalendarView`: a month or a week of days with tasks across them (`PLV-030` to `PLV-034`).

use rune::{El, Key, KeyEvent, Tx, TxHandler, col, el, row};
use rune_kit::Kit;

use super::calendar_state::{CalendarEvent, CalendarMode, CalendarState};
use super::common::{
    Emit, Entry, Link, ListAction, PAGE, handled, month_of, say, shell, some_titles, task_list,
    toolbar, waiting_outline, weekday_name, with_pending, with_pending_count,
};
use super::parts::{button, words};
use super::text::Dates;
use crate::model::base::{Id, Loadable};
use crate::model::plan::{DayItem, Segment};
use crate::model::time::Date;
use crate::view::messages::{Messages, fill};
use crate::view::patterns::loadable;
use crate::view::render::{clip, text_width};
use crate::view::tokens::{ChartTokens, PlanningTokens, caption, measures, overline};

type Ties<S> = Link<S, CalendarState, CalendarEvent>;

/// A month or a week of days with the tasks across them.
///
/// It shows the tasks of a plan and no appointments that repeat; those, and hours, are in
/// `view::schedule::ScheduleView`.
///
/// Give it room to grow into: it takes the size its parent gives it.
#[must_use = "build gives the element"]
pub struct CalendarView<S> {
    name: String,
    link: Ties<S>,
    data: Loadable<()>,
}

/// What a build of the view draws from.
struct Draw<'a> {
    state: &'a CalendarState,
    kit: &'a Kit,
    /// The width of a day, the height of a week and the lines of bars in it.
    width: f32,
    height: f32,
    lanes: usize,
    /// The first day of the month shown; every day counts in a week.
    month: Option<[i64; 2]>,
}

fn title(state: &CalendarState, task: usize) -> &str {
    state.plan().tasks()[task].title()
}

/// The name of the cell of a day.
fn day_name<S>(link: &Ties<S>, state: &CalendarState, day: i64, all: &[usize]) -> String {
    let messages = &link.messages;
    let mut name = link.date(day);
    let date = Date::from_day_number(day);
    let weekday = date.map_or(0, |d| d.weekday() as u8);
    name = format!("{} {name}", weekday_name(weekday, messages));
    if link.today.is_some_and(|t| t.day_number() == day) {
        name = format!("{name}, {}", messages.gantt_today);
    }
    if date.is_some_and(|d| !state.calendar().is_working(d)) {
        name = format!("{name}, {}", messages.plan_non_working);
    }
    if !all.is_empty() {
        let count = all.len().to_string();
        let count = fill(&messages.plan_count, &[("count", &count)]);
        let titles = all.iter().map(|&at| title(state, at));
        name = format!("{name}, {count}, {}", some_titles(titles, messages));
    }
    // Over the pending ones, which the host names, not over the tasks of the day.
    let waiting = link.pending.iter().filter(|id| state.covers(id, day));
    with_pending_count(name, waiting.count(), messages)
}

/// Puts the cursor on a day, says it and reports it.
fn move_to<S: 'static>(link: &Ties<S>, s: &mut S, day: i64, tx: &mut Tx) {
    let state = (link.get_mut)(s);
    if day == state.day {
        return;
    }
    let Some(date) = Date::from_day_number(day) else {
        return;
    };
    state.show(date);
    say(
        tx,
        day_name(link, state, day, &state.tasks_in(day, day + 1)),
    );
    link.send(s, CalendarEvent::DayChanged(date), tx);
}

fn set_mode<S: 'static>(link: &Ties<S>, s: &mut S, mode: CalendarMode, tx: &mut Tx) {
    let state = (link.get_mut)(s);
    if state.mode != mode {
        state.mode = mode;
        link.send(s, CalendarEvent::ModeChanged(mode), tx);
    }
}

/// A month or a week earlier or later, as the mode says.
fn page_by<S: 'static>(link: &Ties<S>, s: &mut S, by: i8, tx: &mut Tx) {
    let state = (link.get)(s);
    let day = match state.mode {
        CalendarMode::Month => state.months_later(by),
        CalendarMode::Week => state.day + 7 * i64::from(by),
    };
    move_to(link, s, day, tx);
}

/// Lists the tasks of a day and, by keyboard, puts the focus on the first.
fn open<S: 'static>(link: &Ties<S>, s: &mut S, day: i64, focus: bool, tx: &mut Tx) {
    let state = (link.get_mut)(s);
    let Some(date) = Date::from_day_number(day) else {
        return;
    };
    state.show(date);
    state.open = true;
    if focus {
        tx.focus(format!("{}/list/item/0", state.key), true);
    }
    link.send(s, CalendarEvent::Opened(date), tx);
}

fn close<S: 'static>(link: &Ties<S>, s: &mut S, tx: &mut Tx) {
    let state = (link.get_mut)(s);
    state.open = false;
    tx.focus(format!("{}/grid", state.key), true);
    link.send(s, CalendarEvent::Closed, tx);
}

/// Makes a task current, or asks for it if it is current already.
fn choose<S: 'static>(link: &Ties<S>, s: &mut S, task: Id, tx: &mut Tx) {
    let state = (link.get_mut)(s);
    if state.current.as_ref() == Some(&task) {
        link.send(s, CalendarEvent::Activated(task), tx);
    } else {
        state.current = Some(task.clone());
        link.send(s, CalendarEvent::CurrentChanged(task), tx);
    }
}

fn list_action<S: 'static>(link: &Ties<S>, s: &mut S, action: ListAction, tx: &mut Tx) {
    match action {
        ListAction::Close => close(link, s, tx),
        ListAction::Page(page) => (link.get_mut)(s).page = page,
        ListAction::Task(task) => choose(link, s, task, tx),
    }
}

/// What the grid is described with (`RKA-045`): what is shown and how many tasks it has.
fn summary<S>(link: &Ties<S>, state: &CalendarState) -> String {
    let start = crate::model::plan::week_start(state.day, link.first);
    let (from, to) = match (state.mode(), state.month()) {
        (CalendarMode::Month, Some([from, to])) => (from, to),
        _ => (start, start + 7),
    };
    let shown = state
        .day()
        .map_or_else(String::new, |date| match state.mode() {
            CalendarMode::Month => month_of(date, &link.messages),
            CalendarMode::Week => {
                let from = link.date(start);
                fill(&link.messages.plan_week_of, &[("date", &from)])
            }
        });
    let count = state.tasks_in(from, to).len().to_string();
    let count = fill(&link.messages.plan_count, &[("count", &count)]);
    format!("{shown}, {count}")
}

/// The keys of the days.
fn keys<S: 'static>(link: &Ties<S>, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
    let mods = event.mods;
    if mods.cmd || mods.ctrl || mods.alt {
        return false;
    }
    let day = (link.get)(s).day;
    let start = crate::model::plan::week_start(day, link.first);
    match &event.key {
        Key::Left => move_to(link, s, day - 1, tx),
        Key::Right => move_to(link, s, day + 1, tx),
        Key::Up => move_to(link, s, day - 7, tx),
        Key::Down => move_to(link, s, day + 7, tx),
        Key::Home => move_to(link, s, start, tx),
        Key::End => move_to(link, s, start + 6, tx),
        Key::PageUp => page_by(link, s, -1, tx),
        Key::PageDown => page_by(link, s, 1, tx),
        Key::Enter => open(link, s, day, true, tx),
        Key::Text(c) if c.eq_ignore_ascii_case("m") => set_mode(link, s, CalendarMode::Month, tx),
        Key::Text(c) if c.eq_ignore_ascii_case("w") => set_mode(link, s, CalendarMode::Week, tx),
        Key::Text(c) if c.eq_ignore_ascii_case("t") && link.today.is_some() => {
            if let Some(today) = link.today {
                move_to(link, s, today.day_number(), tx);
            }
        }
        _ => return false,
    }
    true
}

fn buttons<S: 'static>(link: &Ties<S>, state: &CalendarState, kit: &Kit, live: bool) -> Vec<El> {
    let messages = kit.ext::<Messages>();
    let key = |name: &str| format!("{}/toolbar/{name}", state.key);
    let mut out: Vec<El> = [
        (CalendarMode::Month, &messages.gantt_month, "month"),
        (CalendarMode::Week, &messages.gantt_week, "week"),
    ]
    .into_iter()
    .map(|(mode, label, name)| {
        let link = link.clone();
        let on = Some(state.mode() == mode);
        button(kit, label, key(name), on, live, move |s: &mut S, tx| {
            set_mode(&link, s, mode, tx);
        })
    })
    .collect();
    for (by, label, name) in [
        (-1, &messages.plan_previous, "previous"),
        (1, &messages.plan_next, "next"),
    ] {
        let link = link.clone();
        out.push(button(
            kit,
            label,
            key(name),
            None,
            live,
            move |s: &mut S, tx| {
                page_by(&link, s, by, tx);
            },
        ));
    }
    if let Some(today) = link.today {
        let link = link.clone();
        out.push(button(
            kit,
            &messages.gantt_today,
            key("today"),
            None,
            live,
            move |s: &mut S, tx| move_to(&link, s, today.day_number(), tx),
        ));
    }
    // What is shown, which the buttons move.
    let shown = state
        .day()
        .map_or_else(String::new, |date| match state.mode() {
            CalendarMode::Month => month_of(date, &messages),
            CalendarMode::Week => {
                let from = link.date(crate::model::plan::week_start(state.day, link.first));
                fill(&messages.plan_week_of, &[("date", &from)])
            }
        });
    out.push(
        row()
            .items_center()
            .px(measures(kit).space.control)
            .role("status")
            .label(shown.clone())
            .child(words(kit, shown).font(overline(kit)).a11y_hidden()),
    );
    out
}

/// The names of the days of the week.
fn heads<S>(link: &Ties<S>, draw: &Draw<'_>) -> El {
    let space = measures(draw.kit).space;
    let heads = (0..7).map(|column| {
        let name = weekday_name(link.first + column, &link.messages);
        col()
            .w(draw.width)
            .h(link.high.head)
            .justify_center()
            .px(space.control)
            .role("columnheader")
            .label(name.clone())
            .child(
                words(draw.kit, name)
                    .color(draw.kit.c.text_muted)
                    .a11y_hidden(),
            )
    });
    row()
        .role("row")
        .self_stretch()
        .children(heads.collect::<Vec<_>>())
}

/// The ground of a day with its number, and what a week has no room for.
fn cell<S: 'static>(
    link: &Ties<S>,
    draw: &Draw<'_>,
    (week, column): (i64, u8),
    item: &DayItem,
) -> El {
    let (state, kit) = (draw.state, draw.kit);
    let layout = measures(kit);
    let tokens = kit.ext::<PlanningTokens>();
    let day = week + i64::from(column);
    let date = Date::from_day_number(day);
    let outside = draw.month.is_some_and(|[from, to]| day < from || day >= to);
    let number = date.map_or_else(String::new, |d| d.day().to_string());
    let mut number = words(kit, number).a11y_hidden();
    if outside {
        number = number.color(kit.c.text_muted);
    }
    let today = link.today.is_some_and(|t| t.day_number() == day);
    let mut head = row()
        .h(link.high.title)
        .items_center()
        .px(layout.space.control);
    if today {
        // The word stands there where the day has room for it.
        let word = format!("● {}", link.messages.gantt_today);
        let wide = text_width(&word, overline(kit));
        let beside = link.high.title + 3.0 * layout.space.control;
        let fits = wide + beside <= draw.width;
        let mark = words(kit, if fits { word } else { "●".to_owned() });
        head = head.gap(layout.space.control).child(number).child(
            mark.color(kit.c.text_base)
                .font(overline(kit))
                .a11y_hidden(),
        );
    } else {
        head = head.child(number);
    }
    let ground = if date.is_some_and(|d| state.calendar().is_working(d)) {
        tokens.working
    } else {
        tokens.non_working
    };
    let press = link.clone();
    let mut out = col()
        .key(format!("{}/day/{day}", state.key))
        .role("gridcell")
        .label(day_name(link, state, day, &item.all))
        .a11y_selected(state.day == day)
        .focusable(false)
        .w(draw.width)
        .h(draw.height)
        .fill(ground)
        .child(head);
    out = handled(link.live, out, |out| {
        out.on_press(TxHandler::new(move |s: &mut S, tx| {
            let state = (press.get_mut)(s);
            tx.focus(format!("{}/grid", state.key), false);
            move_to(&press, s, day, tx);
        }))
    });
    if item.hidden > 0 {
        let count = item.hidden.to_string();
        let more = fill(&link.messages.plan_more, &[("count", &count)]);
        let room = draw.width - 2.0 * layout.space.control;
        let wraps = text_width(&more, caption(kit)) > room;
        let mut words = words(kit, more).color(kit.c.text_accent);
        // A day of a phone has room for the words below each other, where a lane is high enough.
        if wraps && link.high.lane >= 2.0 * caption(kit).line_height {
            words = words.max_lines(2).w(room);
        }
        let open_day = link.clone();
        let top = link.high.title + draw.lanes.saturating_sub(1) as f32 * link.high.lane;
        let mut hidden = row()
            .key(format!("{}/more/{day}", state.key))
            .focusable(false)
            .w(draw.width)
            .h(link.high.lane)
            .items_center()
            .px(layout.space.control)
            .a11y_hidden()
            .child(words);
        hidden = handled(link.live, hidden, |hidden| {
            hidden.on_press(TxHandler::new(move |s: &mut S, tx| {
                open(&open_day, s, day, false, tx);
            }))
        });
        out = out.child(hidden.absolute(0.0, top));
    }
    if state.day == day {
        out.border(layout.shape.line_strong, kit.c.border_focus)
    } else {
        out.border(layout.shape.line, kit.c.border_muted)
    }
}

/// The bar of a task within one week. Signs say that it goes on beyond it.
fn bar<S: 'static>(link: &Ties<S>, draw: &Draw<'_>, week: i64, segment: Segment) -> El {
    let (state, kit) = (draw.state, draw.kit);
    let layout = measures(kit);
    let tokens = kit.ext::<PlanningTokens>();
    let task = &state.plan().tasks()[segment.what];
    let mut text = task.title().to_owned();
    if task.is_milestone() {
        text = format!("◆ {text}");
    }
    if segment.before {
        text = format!("‹ {text}");
    }
    let inset = layout.space.hairline;
    let width = f32::from(segment.length) * draw.width - 2.0 * inset;
    let id = task.id().clone();
    let current = state.current() == Some(&id);
    let press = link.clone();
    let mut inside = vec![
        el().w(layout.shape.line_strong)
            .h_full()
            .fill(if task.is_milestone() {
                tokens.milestone
            } else {
                tokens.task
            }),
        words(kit, text).truncate().grow(1.0).min_w(0.0),
    ];
    if segment.after {
        inside.push(words(kit, "›"));
    }
    let mut out = row()
        .key(format!("{}/bar/{id}/{week}", state.key))
        .focusable(false)
        .a11y_hidden()
        .w(width.max(0.0))
        .h(link.high.lane - inset)
        .items_center()
        .gap(layout.space.control)
        .radius(layout.shape.small)
        .fill(kit.c.layer_02)
        .children(inside);
    out = handled(link.live, out, |out| {
        out.on_press(TxHandler::new(move |s: &mut S, tx| {
            let state = (press.get_mut)(s);
            tx.focus(format!("{}/grid", state.key), false);
            choose(&press, s, id.clone(), tx);
        }))
    });
    if link.pending.contains(task.id()) {
        out = out.child(waiting_outline(kit));
    }
    if current {
        let selection = kit.ext::<ChartTokens>().selection;
        out = out
            .fill(selection.alpha(selection.a * 0.2))
            .border(layout.shape.line_strong, kit.c.border_focus);
    }
    out.absolute(
        f32::from(segment.column) * draw.width + inset,
        link.high.title + segment.lane as f32 * link.high.lane,
    )
}

/// One week: its days and the bars across them.
fn week<S: 'static>(link: &Ties<S>, draw: &Draw<'_>, start: i64) -> El {
    let laid = draw.state.week(start, draw.lanes);
    let cells = laid
        .days
        .iter()
        .zip(0..)
        .map(|(item, column)| cell(link, draw, (start, column), item));
    let cells = row()
        .role("row")
        .absolute(0.0, 0.0)
        .children(cells.collect::<Vec<_>>());
    let bars = laid.bars.iter().map(|&b| bar(link, draw, start, b));
    clip(
        el().w(draw.width * 7.0)
            .h(draw.height)
            .child(cells)
            .children(bars.collect::<Vec<_>>()),
    )
}

/// The tasks of the cursor's day.
fn list<S: 'static>(link: &Ties<S>, state: &CalendarState, kit: &Kit) -> Option<El> {
    if !state.open {
        return None;
    }
    let tasks = state.tasks_in(state.day, state.day + 1);
    let page = state.page.min(tasks.len().saturating_sub(1) / PAGE);
    let entries = tasks.iter().skip(page * PAGE).take(PAGE).map(|&at| {
        let task = state.plan().tasks()[at].id().clone();
        Entry {
            current: state.current() == Some(&task),
            text: with_pending(
                title(state, at).to_owned(),
                link.pending.contains(&task),
                &link.messages,
            ),
            task,
        }
    });
    let heading = fill(
        &link.messages.plan_day_list,
        &[("date", &link.date(state.day))],
    );
    let act = link.clone();
    Some(task_list(
        &format!("{}/list", state.key),
        kit,
        (heading, page, tasks.len()),
        Vec::new(),
        entries.collect(),
        move |s: &mut S, action, tx| list_action(&act, s, action, tx),
    ))
}

impl<S: 'static> CalendarView<S> {
    /// The view named `name` to assistive technology. `get` and `get_mut` find its state.
    pub fn new(
        name: impl Into<String>,
        get: fn(&S) -> &CalendarState,
        get_mut: fn(&mut S) -> &mut CalendarState,
    ) -> CalendarView<S> {
        CalendarView {
            name: name.into(),
            link: Link::new(get, get_mut),
            data: Loadable::Ready(()),
        }
    }

    /// Marks this day and offers to go there. The view reads no clock.
    pub fn today(mut self, today: Date) -> CalendarView<S> {
        self.link.today = Some(today);
        self
    }

    /// Marks the tasks whose change the host has not decided yet (`RKA-085`).
    pub fn pending(mut self, tasks: impl IntoIterator<Item = Id>) -> CalendarView<S> {
        self.link.pending = std::rc::Rc::new(tasks.into_iter().collect());
        self
    }

    /// Shows the preset of this state instead of the calendar.
    pub fn data(mut self, data: Loadable<()>) -> CalendarView<S> {
        self.data = data;
        self
    }

    /// Writes dates in the host's way instead of `2026-03-02`.
    pub fn format_date(mut self, format: impl Fn(Date) -> String + 'static) -> CalendarView<S> {
        let format: Dates = std::rc::Rc::new(format);
        self.link.dates = format;
        self
    }

    /// Reports each completed action.
    pub fn on_event(
        mut self,
        f: impl Fn(&mut S, CalendarEvent, &mut Tx) + 'static,
    ) -> CalendarView<S> {
        let emit: Emit<S, CalendarEvent> = std::rc::Rc::new(f);
        self.link.emit = Some(emit);
        self
    }

    /// The element.
    pub fn build(mut self, s: &S, kit: &Kit) -> El {
        self.link.dressed(kit);
        let state = (self.link.get)(s);
        let ready = matches!(self.data, Loadable::Ready(()));
        let tools = toolbar(&state.key, kit, buttons(&self.link, state, kit, ready));
        let root = shell(&state.key, kit).child(tools);
        if !ready {
            let key = format!("{}/state", state.key);
            return root.child(loadable(key, &self.data, kit, |()| el()));
        }
        let escape = self.link.clone();
        root.on_key(move |s: &mut S, event, tx| {
            let take = event.key == Key::Escape && (escape.get)(s).open;
            if take {
                close(&escape, s, tx);
            }
            take
        })
        .child(self.grid(state, kit))
        .children(list(&self.link, state, kit))
    }

    /// The days alone, without handlers, for a story whose host has no state.
    #[cfg(feature = "stories")]
    pub(super) fn picture(mut self, state: &CalendarState, kit: &Kit) -> El {
        self.link.dressed(kit);
        self.link.live = false;
        self.grid(state, kit)
    }

    fn grid(&self, state: &CalendarState, kit: &Kit) -> El {
        let link = self.link.clone();
        let weeks = state.weeks(link.first);
        let width = (state.size[0] / 7.0).floor();
        let height = (state.size[1] / weeks.len().max(1) as f32).floor();
        let lanes = ((height - link.high.title) / link.high.lane)
            .floor()
            .max(1.0) as usize;
        let draw = Draw {
            state,
            kit,
            width,
            height,
            lanes,
            month: state
                .month()
                .filter(|_| state.mode() == CalendarMode::Month),
        };
        let shown: Vec<El> = if width > 0.0 && height > 0.0 {
            weeks
                .iter()
                .map(|&start| week(&link, &draw, start))
                .collect()
        } else {
            Vec::new()
        };
        let mut room = el().grow(1.0).self_stretch().min_h(0.0).child(clip(
            col().absolute(0.0, 0.0).w_full().h_full().children(shown),
        ));
        let measure = link.clone();
        room = handled(link.live, room, |room| {
            room.on_layout_tx(move |s: &mut S, [_, _, width, height], _| {
                (measure.get_mut)(s).size = [width, height];
            })
        });
        let mut grid = col()
            .key(format!("{}/grid", state.key))
            .role("grid")
            .label(self.name.clone())
            .description(summary(&link, state))
            .row_count(weeks.len() + 1)
            .focusable(true)
            .grow(1.0)
            .self_stretch()
            .min_h(0.0)
            .child(heads(&link, &draw))
            .child(room);
        let keys_of = link.clone();
        grid = handled(link.live, grid, |grid| {
            grid.on_key(move |s: &mut S, event, tx| keys(&keys_of, s, event, tx))
        });
        if width > 0.0 {
            grid = grid.active_descendant(format!("{}/day/{}", state.key, state.day));
        }
        grid
    }
}

#[cfg(test)]
mod work {
    use rune::{Env, Runtime};

    use super::*;
    use crate::model::plan::{CHECKS, Plan, Task};
    use crate::model::time::Zone;

    fn view(state: &CalendarState, _: &mut rune::Cx<CalendarState>) -> El {
        let view = CalendarView::new("Month", |s| s, |s| s);
        view.build(state, &Kit::neutral(false))
    }

    #[test]
    fn plv054_weeks_are_laid_out_when_the_data_change_not_in_each_frame() {
        let day = |d| Date::new(2026, 3, d).unwrap();
        let tasks = (0..500)
            .map(|at| Task::days(Id::new(format!("t{at}")), "Task", day(2), day(7)))
            .collect();
        let plan = Plan::new(tasks, Vec::new()).unwrap();
        let state = CalendarState::new("cal", plan, Zone::utc());
        let mut rt = Runtime::new(state, view, (900.0, 600.0), Env::new(false, 1.0));
        let frame = |rt: &mut Runtime<CalendarState>| {
            rt.invalidate();
            rt.frame(1.0 / 60.0);
        };
        (0..4).for_each(|_| frame(&mut rt));
        assert!(CHECKS.get() > 0);
        CHECKS.set(0);
        (0..4).for_each(|_| frame(&mut rt));
        assert_eq!(CHECKS.get(), 0);
        // The open list of a day reads its tasks once too. It takes room from the weeks, which
        // are laid out again until that has settled.
        rt.state.open = true;
        (0..4).for_each(|_| frame(&mut rt));
        CHECKS.set(0);
        (0..4).for_each(|_| frame(&mut rt));
        assert_eq!(CHECKS.get(), 0);
    }
}
