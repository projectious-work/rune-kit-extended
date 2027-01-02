//! `CapacityView`: utilization and over-allocation over time (`capacity-analysis`), with the
//! causes of the selected period.

use std::borrow::Cow;

use rune::{El, Key, KeyEvent, Tx, TxHandler, col, el, row};
use rune_kit::Kit;

use super::capacity_state::{CapacityEvent, CapacityMode, CapacityState};
use super::capacity_table;
use super::common::{
    Emit, Entry, Link, ListAction, PAGE, amount, choice, handled, head_line, is_narrow, month_of,
    rule, say, shell, some_titles, task_list, waiting_outline, way, wide_choice, with_edge,
    with_pending,
};
use super::desk::Shift;
use super::desk_line::goes;
use super::parts::words;
use super::resource::{COLUMN, NAMES};
use super::staff::{WorkProposal, hand_of};
use super::text::Dates;
use crate::model::base::{Id, Loadable, effort};
use crate::model::plan::{Cause, Figures, LineKey, Period};
use crate::model::time::Date;
use crate::view::messages::{Messages, fill};
use crate::view::patterns::{FoldedToolbar, ToolItem, loadable};
use crate::view::render::{clip, pulled, scroll_beside};
use crate::view::tokens::{ChartTokens, PlanningTokens, measures, overline};

pub(super) type Ties<S> = Link<S, CapacityState, CapacityEvent>;

/// Resources and groups with their utilization over time, per day, week or month.
///
/// Give it room to grow into: it takes the size its parent gives it.
#[must_use = "build gives the element"]
pub struct CapacityView<S> {
    name: String,
    link: Ties<S>,
    data: Loadable<()>,
}

/// Texts of periods and figures.
#[derive(Clone, Copy)]
pub(super) struct Says<'a> {
    pub(super) state: &'a CapacityState,
    pub(super) messages: &'a Messages,
    dates: &'a Dates,
}

impl<'a> Says<'a> {
    pub(super) fn of<S>(link: &'a Ties<S>, state: &'a CapacityState) -> Says<'a> {
        Says {
            state,
            messages: &link.messages,
            dates: &link.dates,
        }
    }

    pub(super) fn date(&self, day: i64) -> String {
        Date::from_day_number(day).map_or_else(String::new, |d| (self.dates)(d))
    }

    /// The period that starts on `from`.
    pub(super) fn when(&self, from: i64) -> String {
        match self.state.period {
            Period::Day => self.date(from),
            Period::Week => fill(&self.messages.plan_week_of, &[("date", &self.date(from))]),
            Period::Month => {
                Date::from_day_number(from).map_or_else(String::new, |d| month_of(d, self.messages))
            }
        }
    }

    /// The utilization in words.
    pub(super) fn usage(&self, figures: Figures) -> String {
        match figures.permille() {
            Some(permille) => {
                let percent = (permille / 10).to_string();
                fill(&self.messages.capacity_percent, &[("percent", &percent)])
            }
            None => self.messages.capacity_unknown.clone(),
        }
    }

    /// What a cell shows: never a color alone.
    fn short(&self, figures: Figures) -> String {
        let percent = (figures.permille().unwrap_or(0) / 10).to_string();
        let count = figures.over_days.to_string();
        let values = [("percent", percent.as_str()), ("count", count.as_str())];
        let text = match figures.permille() {
            None if figures.load > 0 => &self.messages.capacity_no_capacity,
            None => &self.messages.capacity_off,
            Some(_) if figures.is_hidden() => &self.messages.capacity_hidden_cell,
            Some(_) if figures.is_over() => &self.messages.capacity_over_cell,
            Some(_) => &self.messages.capacity_percent,
        };
        fill(text, &values)
    }

    /// What is said of an over-allocation of a period; `None` without one.
    pub(super) fn excess(&self, figures: Figures) -> Option<String> {
        if !figures.is_over() {
            return None;
        }
        let by = amount(figures.excess, self.messages);
        let mut said = fill(&self.messages.plan_over, &[("amount", &by)]);
        if figures.is_hidden() {
            let count = figures.over_days.to_string();
            let hidden = fill(&self.messages.capacity_hidden, &[("count", &count)]);
            said = format!("{said}, {hidden}");
        }
        Some(said)
    }

    /// The name of the cell of a row from a day.
    pub(super) fn cell(&self, line: usize, from: i64) -> String {
        let (plan, capacity) = self.state.drawn();
        let [from, to] = self.state.bounds(from, self.first_of(from));
        let figures = capacity.figures(line, from, to);
        let values = [
            (
                "name",
                effort::name(&capacity.lines()[line].name).into_owned(),
            ),
            ("when", self.when(from)),
            ("use", self.usage(figures)),
            ("load", amount(figures.load, self.messages)),
            ("capacity", amount(figures.capacity, self.messages)),
        ];
        let values = values.each_ref().map(|(n, v)| (*n, v.as_str()));
        let mut name = fill(&self.messages.capacity_cell, &values);
        if let Some(over) = self.excess(figures) {
            let causes = capacity.over_causes(plan, line, from, to);
            let titles = causes.iter();
            let titles = titles.map(|c| self.state.plan().tasks()[c.task].title());
            let list = some_titles(titles, self.messages);
            let from = fill(&self.messages.plan_from, &[("list", &list)]);
            name = format!("{name}, {over}, {from}");
        }
        name
    }

    /// The first weekday of the columns, from a day that starts one.
    fn first_of(&self, from: i64) -> u8 {
        Date::from_day_number(from).map_or(0, |d| d.weekday() as u8)
    }

    pub(super) fn title(&self, cause: &Cause) -> Cow<'a, str> {
        effort::name(self.state.plan().tasks()[cause.task].title())
    }
}

/// Takes a step and reports what it did to the selection and to the shown part (`RKA-065`).
pub(super) fn act<S: 'static>(
    link: &Ties<S>,
    s: &mut S,
    tx: &mut Tx,
    step: impl FnOnce(&mut CapacityState),
) {
    let state = (link.get_mut)(s);
    state.row_height = link.high.resource;
    let period = |state: &CapacityState| state.bounds(state.day, link.first);
    let selected = state.selected.then(|| (state.row, period(state)));
    let shown = |state: &CapacityState| {
        let left = state.period.start(state.left, link.first);
        (left, state.top.floor() as usize)
    };
    let before = shown(state);
    step(state);
    let [from, to] = period(state);
    let now = state.selected.then_some((state.row, [from, to]));
    let after = shown(state);
    if now != selected {
        state.page = 0;
        report_selection(link, s, now, tx);
    }
    if after != before
        && let Some(date) = Date::from_day_number(after.0)
    {
        link.send(s, CapacityEvent::Scrolled(date), tx);
    }
}

fn report_selection<S: 'static>(
    link: &Ties<S>,
    s: &mut S,
    now: Option<(usize, [i64; 2])>,
    tx: &mut Tx,
) {
    let Some((row, [from, to])) = now else {
        link.send(s, CapacityEvent::Cleared, tx);
        return;
    };
    let state = (link.get)(s);
    let line = state.capacity().lines().get(row).map(|l| l.key.clone());
    let dates = Date::from_day_number(from).zip(Date::from_day_number(to));
    if let (Some(line), Some((from, to))) = (line, dates) {
        link.send(s, CapacityEvent::Selected { line, from, to }, tx);
    }
}

/// Selects the period of this row and day, shows it and says what it holds.
pub(super) fn select<S: 'static>(link: &Ties<S>, s: &mut S, row: usize, day: i64, tx: &mut Tx) {
    let state = (link.get)(s);
    if state.count() == 0 {
        return;
    }
    let row = row.min(state.count() - 1);
    let same = state.selected
        && state.row == row
        && state.bounds(state.day, link.first) == state.bounds(day, link.first);
    if same {
        return;
    }
    act(link, s, tx, |state| {
        (state.row, state.day, state.selected) = (row, day, true);
        state.keep_dated();
        state.reveal(link.first);
    });
    let state = (link.get)(s);
    let from = state.bounds(state.day, link.first)[0];
    say(tx, Says::of(link, state).cell(state.row, from));
}

/// Goes to the nearest over-allocated period after or before the cursor, or says that there is
/// none.
fn over<S: 'static>(link: &Ties<S>, s: &mut S, forward: bool, tx: &mut Tx) {
    match (link.get)(s).next_over(forward, link.first) {
        Some((day, row)) => select(link, s, row, day, tx),
        None => say(tx, link.messages.capacity_no_more.clone()),
    }
}

/// Shows the shown time `columns` columns later, the cursor with it.
fn pan<S: 'static>(link: &Ties<S>, s: &mut S, columns: i64, tx: &mut Tx) {
    act(link, s, tx, |state| {
        let step = |day| {
            state
                .period
                .step(state.period.start(day, link.first), columns)
        };
        (state.left, state.day) = (step(state.left), step(state.day));
        state.keep_dated();
    });
}

fn set_period<S: 'static>(link: &Ties<S>, s: &mut S, period: Period, tx: &mut Tx) {
    let state = (link.get_mut)(s);
    if state.period == period {
        return;
    }
    state.period = period;
    state.left = state.day;
    state.page = 0;
    link.send(s, CapacityEvent::PeriodChanged(period), tx);
}

fn set_mode<S: 'static>(link: &Ties<S>, s: &mut S, mode: CapacityMode, tx: &mut Tx) {
    let state = (link.get_mut)(s);
    state.mode = mode;
    link.send(s, CapacityEvent::ModeChanged(mode), tx);
}

fn go_today<S: 'static>(link: &Ties<S>, s: &mut S, tx: &mut Tx) {
    let Some(today) = link.today else { return };
    act(link, s, tx, |state| state.show(today));
}

fn clear<S: 'static>(link: &Ties<S>, s: &mut S, tx: &mut Tx) {
    let state = (link.get)(s);
    let focus = format!("{}/grid", state.key);
    tx.focus(focus, true);
    act(link, s, tx, |state| state.selected = false);
}

/// The keys of the histogram and the table, where up and down go through time.
fn keys<S: 'static>(link: &Ties<S>, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
    let mods = event.mods;
    if link.edit_key(s, event, "v", tx) {
        return true;
    }
    if mods.cmd || mods.ctrl || mods.alt {
        return false;
    }
    let state = (link.get)(s);
    let (row, day, period) = (state.row, state.day, state.period);
    let table = state.mode == CapacityMode::Table;
    let columns = state.columns_shown().max(1) as i64;
    let page = state.rows_in(link.high.resource).max(1);
    let from = period.start(day, link.first);
    let left = period.start(state.left, link.first);
    let step = |by| period.step(from, by);
    match &event.key {
        Key::Left if mods.shift => pan(link, s, -columns, tx),
        Key::Right if mods.shift => pan(link, s, columns, tx),
        Key::Left => select(link, s, row, step(-1), tx),
        Key::Right => select(link, s, row, step(1), tx),
        Key::Up if table => select(link, s, row, step(-1), tx),
        Key::Down if table => select(link, s, row, step(1), tx),
        Key::Up => select(link, s, row.saturating_sub(1), day, tx),
        Key::Down => select(link, s, row + 1, day, tx),
        Key::PageUp if table => select(link, s, row.saturating_sub(1), day, tx),
        Key::PageDown if table => select(link, s, row + 1, day, tx),
        Key::PageUp => select(link, s, row.saturating_sub(page), day, tx),
        Key::PageDown => select(link, s, row + page, day, tx),
        Key::Home => select(link, s, row, left, tx),
        Key::End => select(link, s, row, period.step(left, columns - 1), tx),
        Key::Enter => {
            tx.focus(format!("{}/list/item/0", state.key), true);
            select(link, s, row, day, tx);
        }
        Key::Text(c) => return letter(link, s, c, tx),
        _ => return false,
    }
    true
}

fn letter<S: 'static>(link: &Ties<S>, s: &mut S, key: &str, tx: &mut Tx) -> bool {
    match key.to_lowercase().as_str() {
        "d" => set_period(link, s, Period::Day, tx),
        "w" => set_period(link, s, Period::Week, tx),
        "m" => set_period(link, s, Period::Month, tx),
        "n" => over(link, s, true, tx),
        "p" => over(link, s, false, tx),
        "t" if link.today.is_some() => go_today(link, s, tx),
        _ => return false,
    }
    true
}

/// The wheel: rows downwards, time sideways.
fn wheel<S: 'static>(link: &Ties<S>, s: &mut S, dx: f32, dy: f32, tx: &mut Tx) {
    act(link, s, tx, |state| {
        state.turned -= f64::from(dx / COLUMN);
        let whole = state.turned.trunc();
        state.turned -= whole;
        let start = state.period.start(state.left, link.first);
        state.left = state.period.step(start, whole as i64);
        state.keep_dated();
        let shown = state.rows_in(link.high.resource).max(1);
        let most = state.count().saturating_sub(shown) as f64;
        state.top = (state.top - f64::from(dy / link.high.resource)).clamp(0.0, most);
    });
}

/// The line above the figures: the periods, earlier and later and, as far as there is room, today,
/// the over-allocations and the table.
fn tools<S: 'static>(
    link: &Ties<S>,
    state: &CapacityState,
    kit: &Kit,
    live: bool,
    layer: &mut Vec<El>,
) -> El {
    const PERIODS: [Period; 3] = [Period::Day, Period::Week, Period::Month];
    let messages = kit.ext::<Messages>();
    let wide = state.beside() + state.size[0];
    let narrow = state.size[0] > 0.0 && is_narrow(wide, kit);
    let key = |name: &str| format!("{}/toolbar/{name}", state.key);
    let chosen = PERIODS.iter().position(|&p| p == state.period).unwrap_or(0);
    let labels = [
        ("day", messages.gantt_day.as_str()),
        ("week", &messages.gantt_week),
        ("month", &messages.gantt_month),
    ];
    let picked = link.clone();
    let pick = live.then_some(move |s: &mut S, at: usize, tx: &mut Tx| {
        set_period(&picked, s, PERIODS[at], tx);
    });
    let periods = if narrow {
        wide_choice(
            kit,
            &messages.gantt_zoom,
            key,
            &labels,
            chosen,
            (wide, pick),
        )
    } else {
        choice(kit, &messages.gantt_zoom, key, &labels, chosen, pick)
    };
    let paged = link.clone();
    let page = move |s: &mut S, by: i8, tx: &mut Tx| {
        let columns = (paged.get)(s).columns_shown().max(1) as i64;
        pan(&paged, s, i64::from(by) * columns, tx);
    };
    let mut items = Vec::new();
    let steps = if narrow {
        for (label, name) in [
            (&messages.plan_previous, "previous"),
            (&messages.plan_next, "next"),
        ] {
            items.push(ToolItem::action(Id::new(name), label.clone()));
        }
        None
    } else {
        let today = None::<fn(&mut S, &mut Tx)>;
        Some(way(kit, key, live, page.clone(), today))
    };
    if link.today.is_some() {
        items.push(ToolItem::action(Id::new("today"), messages.gantt_today.clone()).keep(3));
    }
    for (forward, label, name) in [
        (false, &messages.capacity_previous_over, "previous-over"),
        (true, &messages.capacity_next_over, "next-over"),
    ] {
        let none = state.next_over(forward, link.first).is_none();
        let item = ToolItem::action(Id::new(name), label.clone());
        items.push(item.keep(1).disabled(none));
    }
    let table = state.mode == CapacityMode::Table;
    items.push(ToolItem::switch(Id::new("table"), messages.capacity_table.clone(), table).keep(2));
    let (get, get_mut) = (link.get, link.get_mut);
    let name = messages.plan_toolbar.clone();
    let mut folded = FoldedToolbar::new(
        name,
        move |s: &S| &get(s).tools,
        move |s: &mut S| &mut get_mut(s).tools,
    );
    for item in items {
        let item = if live { item } else { item.disabled(true) };
        folded = folded.item(if narrow { item.in_menu() } else { item });
    }
    let link = link.clone();
    let folded = folded.on_choose(move |s: &mut S, id, tx| {
        match id.as_str() {
            "today" => return go_today(&link, s, tx),
            "previous" => return page(s, -1, tx),
            "next" => return page(s, 1, tx),
            "table" => {
                let mode = match (link.get)(s).mode {
                    CapacityMode::Table => CapacityMode::Histogram,
                    CapacityMode::Histogram => CapacityMode::Table,
                };
                return set_mode(&link, s, mode, tx);
            }
            _ => {}
        }
        let forward = id.as_str() == "next-over";
        over(&link, s, forward, tx);
        // The last one turns the button off; the keys must not end there with it.
        let state = (link.get)(s);
        if state.next_over(forward, link.first).is_none() {
            tx.focus(format!("{}/grid", state.key), true);
        }
    });
    let folded = folded.build_of(&state.tools, kit, layer);
    let folded = if narrow { folded } else { folded.grow(1.0) };
    let parts = [Some(periods), steps, Some(folded)];
    head_line(kit, narrow, parts.into_iter().flatten())
}

/// The dates above the columns.
fn heads<S: 'static>(link: &Ties<S>, state: &CapacityState, kit: &Kit, columns: &[i64]) -> El {
    let messages = kit.ext::<Messages>();
    let space = measures(kit).space;
    let says = Says::of(link, state);
    let head = |seen: String, said: String, width: f32, color| {
        col()
            .w(width - space.control)
            .h(link.high.head)
            .justify_center()
            .px(space.related)
            .role("columnheader")
            .label(said)
            .child(words(kit, seen).color(color).truncate().a11y_hidden())
    };
    let title = messages.plan_resource.clone();
    let wide = state.beside();
    let mut names = head(title.clone(), title.clone(), wide, kit.c.text_muted);
    if link.live {
        let (get_mut, range) = (link.get_mut, state.names.range(NAMES, COLUMN));
        let place = (state.key.as_str(), title.as_str());
        names = with_edge(
            kit,
            names,
            place,
            (wide, range),
            move |s: &mut S, what, _| {
                get_mut(s).widen(what);
            },
        );
    }
    let mut out = vec![names];
    for &from in columns {
        let [from, to] = state.bounds(from, link.first);
        // A week is named by its first day; the words for it do not fit a column.
        let seen = match state.period {
            Period::Day | Period::Week => link.short_date(from),
            Period::Month => says.when(from),
        };
        let today = link.today.map(Date::day_number);
        if !today.is_some_and(|t| t >= from && t < to) {
            out.push(head(seen, says.when(from), COLUMN, kit.c.text_muted));
            continue;
        }
        let said = format!("{} · {}", says.when(from), messages.gantt_today);
        let cell = head(format!("● {seen}"), said, COLUMN, kit.c.text_accent);
        out.push(cell.key(format!("{}/today", state.key)));
    }
    row()
        .role("row")
        .self_stretch()
        .gap(space.control)
        .children(out)
}

/// How much of the width of a cell its capacity takes; the rest is for a load beyond it.
const TRACK: f32 = 0.8;

/// The bar of a cell. Its track is the capacity, equally long in every cell. A load beyond the
/// capacity fills it and goes on after its end, in the color of conflicts and at the same scale, as
/// far as there is room.
fn bar(kit: &Kit, figures: Figures, width: f32) -> El {
    let layout = measures(kit);
    let tokens = kit.ext::<PlanningTokens>();
    let high = layout.space.related;
    let share = match figures.permille() {
        Some(permille) => permille as f32 / 1_000.0,
        None if figures.load > 0 => f32::INFINITY,
        None => 0.0,
    };
    let part = |wide: f32, color| {
        el().w(wide.max(0.0))
            .h(high)
            .radius(layout.shape.small)
            .fill(color)
    };
    let apart = layout.space.hairline;
    let track = width * TRACK;
    let filled = part(share.min(1.0) * track, tokens.task).absolute(0.0, 0.0);
    let out = row()
        .w(width)
        .h(high)
        .gap(apart)
        .child(part(track, kit.c.layer_02).child(filled));
    if share <= 1.0 {
        return out;
    }
    // However small the excess is, it can be seen.
    let room = width - track - apart;
    let beyond = ((share - 1.0) * track).max(high / 2.0).min(room);
    out.child(part(beyond, tokens.conflict))
}

/// One cell: the utilization above its bar.
fn cell<S: 'static>(
    link: &Ties<S>,
    state: &CapacityState,
    kit: &Kit,
    line: usize,
    from: i64,
) -> El {
    let layout = measures(kit);
    let says = Says::of(link, state);
    let [from, to] = state.bounds(from, link.first);
    let (plan, capacity) = state.drawn();
    let figures = capacity.figures(line, from, to);
    let cursor = state.row == line && state.bounds(state.day, link.first)[0] == from;
    let shown = words(kit, says.short(figures)).truncate();
    let shown = if figures.is_over() {
        shown.font(overline(kit)).color(kit.c.danger.fg)
    } else if figures.load == 0 {
        shown.color(kit.c.text_muted)
    } else {
        shown
    };
    let wide = COLUMN - layout.space.control;
    let press = link.clone();
    let hand = state.hand_at(line);
    let offered = hand.and_then(|_| offered(state, line, [from, to]));
    let key = format!("{}/cell/{line}/{from}", state.key);

    let mut out = col()
        .key(key)
        .role("gridcell")
        .label(says.cell(line, from))
        .a11y_selected(cursor && state.selected)
        .focusable(false)
        .w(wide)
        .self_stretch()
        .justify_center()
        .gap(layout.space.control)
        .px(layout.space.related)
        .radius(layout.shape.control)
        .child(shown.a11y_hidden());
    // A day off has no room that could be filled.
    if figures.capacity > 0 || figures.load > 0 {
        let width = wide - 2.0 * layout.space.related;
        out = out.child(bar(kit, figures, width).a11y_hidden());
    }
    out = handled(link.live, out, |out| {
        out.on_press(TxHandler::new(move |s: &mut S, tx| {
            let focus = format!("{}/grid", (press.get)(s).key);
            tx.focus(focus, false);
            select(&press, s, line, from, tx);
            press.choose(s, offered.as_ref(), tx);
        }))
    });
    out = pulled_cell(link, state, out, (line, [from, to]));
    let causes = capacity.causes(plan, line, from, to);
    let holds = |task: &Id| causes.iter().any(|c| plan.tasks()[c.task].id() == task);
    let shift = state.desk.shift.as_ref();
    let goes_here = |shift: &Shift| {
        let hand = shift.work.as_ref().and_then(|w| hand_of(state.plan(), w));
        let hand = shift.lane.or(hand);
        hand.is_some() && hand == state.hand_at(line) && holds(&shift.task)
    };
    if shift.is_some_and(goes_here) {
        let high = link.high.resource - 2.0 * layout.space.control;
        let goes = goes(kit).key(format!("{}/goes/{line}/{from}", state.key));
        out = out.child(
            goes.w(wide)
                .h(high)
                .radius(layout.shape.control)
                .absolute(0.0, 0.0),
        );
    }
    let waits = causes
        .iter()
        .any(|c| state.desk.waiting(plan.tasks()[c.task].id()));
    if waits {
        out = out.child(waiting_outline(kit));
    }
    let holds_current = state.current().is_some_and(holds);
    if figures.is_over() {
        out = out.fill(kit.c.danger.bg);
    } else if holds_current {
        let selection = kit.ext::<ChartTokens>().selection;
        out = out.fill(selection.alpha(selection.a * 0.2));
    }
    if cursor {
        out.border(layout.shape.line_strong, kit.c.border_focus)
    } else {
        out
    }
}

/// The task that a cell offers to change: the current one, else the one that loads it most. It is of
/// the plan itself, so that the cell keeps its handler while the preview empties it.
fn offered(state: &CapacityState, line: usize, [from, to]: [i64; 2]) -> Option<Id> {
    let causes = state.capacity().causes(state.plan(), line, from, to);
    let id = |cause: &Cause| state.plan().tasks()[cause.task].id();
    let current = causes.iter().find(|&c| Some(id(c)) == state.current());
    let found = current.or(causes.iter().max_by_key(|c| c.load));
    found.map(|cause| id(cause).clone())
}

/// The cell with a pointer that pulls its work, as in the view of resources. The work of a group
/// belongs to its members, whose rows pull it.
fn pulled_cell<S: 'static>(
    link: &Ties<S>,
    state: &CapacityState,
    cell: El,
    (line, [from, to]): (usize, [i64; 2]),
) -> El {
    let Some(hand) = state.hand_at(line).filter(|_| link.live && link.editable) else {
        return cell;
    };
    let task = offered(state, line, [from, to]);
    let Some(task) = task.filter(|t| !link.touch || state.current() == Some(t)) else {
        return cell;
    };
    let link = link.clone();
    let shown = line.saturating_sub(state.top.floor() as usize);
    let corner = [0.0, shown as f32 * link.high.resource];
    pulled(cell, link.touch, move |s: &mut S, pull, tx| {
        link.pull_work(s, &task, (hand, corner), pull, tx);
    })
}

/// The name of a row with what stands under it.
fn name_cell(state: &CapacityState, kit: &Kit, line: usize) -> El {
    let messages = kit.ext::<Messages>();
    let space = measures(kit).space;
    let row = &state.capacity().lines()[line];
    let mut under = match &row.key {
        LineKey::Group(_) => {
            let count = row.members.len().to_string();
            fill(&messages.capacity_group, &[("count", &count)])
        }
        LineKey::Resource(_) => {
            let who = &state.plan().resources()[row.members[0]];
            let per = amount(i64::from(who.capacity()) * 1_000, &messages);
            fill(&messages.capacity_up_to, &[("amount", &per)])
        }
    };
    let without = state.capacity().without_days(line);
    if without > 0 {
        let count = without.to_string();
        let without = fill(&messages.plan_without_days, &[("count", &count)]);
        under = format!("{under}, {without}");
    }
    let name = words(kit, row.name.clone()).truncate();
    let name = match row.key {
        LineKey::Group(_) => name.font(kit.ty.ui_medium),
        LineKey::Resource(_) => name.font(kit.ty.ui),
    };
    col()
        .w(state.beside() - space.control)
        .self_stretch()
        .justify_center()
        .px(space.related)
        .role("rowheader")
        .label(format!("{}, {under}", effort::name(&row.name)))
        .child(name.a11y_hidden())
        .child(
            words(kit, under)
                .color(kit.c.text_muted)
                .truncate()
                .a11y_hidden(),
        )
}

/// The shown rows with their cells.
fn body<S: 'static>(
    link: &Ties<S>,
    state: &CapacityState,
    kit: &Kit,
    columns: &[i64],
    rows: std::ops::Range<usize>,
) -> El {
    let space = measures(kit).space;
    let rows = rows.map(|line| {
        let cells = columns
            .iter()
            .map(|&from| cell(link, state, kit, line, from));
        row()
            .key(format!("{}/row/{line}", state.key))
            .role("row")
            .row_index(line + 2)
            .h(link.high.resource)
            .child(rule(kit).absolute(0.0, 0.0).w_full())
            .gap(space.control)
            .py(space.control)
            .child(name_cell(state, kit, line))
            .children(cells.collect::<Vec<_>>())
    });
    let rows = clip(col().w_full().h_full().children(rows.collect::<Vec<_>>()));
    if !link.live {
        return rows;
    }
    let turn = link.clone();
    scroll_beside(
        rows,
        move |s: &mut S, input, tx| {
            if let crate::model::plot::PlotInput::Wheel { dx, dy, .. } = input {
                wheel(&turn, s, dx, dy, tx);
            }
        },
        None,
    )
}

/// The over-allocated days of the selection, at most three by name.
fn days_of_excess(says: Says<'_>, kit: &Kit, line: usize, [from, to]: [i64; 2]) -> Vec<El> {
    let capacity = says.state.drawn().1;
    let days = capacity.over_days(line, from, to);
    let mut out: Vec<El> = days
        .iter()
        .take(3)
        .map(|over| {
            let values = [
                (
                    "name",
                    effort::name(says.state.plan().resources()[over.resource].name()).into_owned(),
                ),
                ("date", says.date(over.day)),
                ("load", amount(over.load, says.messages)),
                ("capacity", amount(over.capacity, says.messages)),
            ];
            let values = values.each_ref().map(|(n, v)| (*n, v.as_str()));
            words(kit, fill(&says.messages.capacity_day, &values))
        })
        .collect();
    if days.len() > 3 {
        let more = (days.len() - 3).to_string();
        out.push(words(
            kit,
            fill(&says.messages.plan_and_more, &[("count", &more)]),
        ));
    }
    out
}

fn list_action<S: 'static>(link: &Ties<S>, s: &mut S, action: ListAction, tx: &mut Tx) {
    let state = (link.get_mut)(s);
    match action {
        ListAction::Close => clear(link, s, tx),
        ListAction::Page(page) => state.page = page,
        ListAction::Task(task) => {
            if state.current.as_ref() == Some(&task) {
                link.send(s, CapacityEvent::Activated(task), tx);
            } else {
                state.current = Some(task.clone());
                link.send(s, CapacityEvent::CurrentChanged(task), tx);
            }
        }
    }
}

/// The figures of the selected period and the tasks that load it.
fn details<S: 'static>(link: &Ties<S>, state: &CapacityState, kit: &Kit) -> Option<El> {
    if !state.selected || state.row >= state.count() {
        return None;
    }
    let says = Says::of(link, state);
    let messages = &link.messages;
    let [from, to] = state.bounds(state.day, link.first);
    let line = state.row;
    let (plan, capacity) = state.drawn();
    let figures = capacity.figures(line, from, to);
    let layout = measures(kit);
    let fact = |label: &str, value: String, color| {
        let said = format!("{label}: {value}");
        let label = words(kit, label).color(kit.c.text_muted);
        let value = words(kit, value).font(kit.ty.ui_medium).color(color);
        col()
            .gap(layout.space.hairline)
            .role("label")
            .label(said)
            .child(label.a11y_hidden())
            .child(value.a11y_hidden())
    };
    let ink = kit.c.text_base;
    let mut facts = vec![
        fact(&messages.capacity_utilization, says.usage(figures), ink),
        fact(&messages.capacity_load, amount(figures.load, messages), ink),
        fact(
            &messages.capacity_capacity,
            amount(figures.capacity, messages),
            ink,
        ),
    ];
    if figures.is_over() {
        let by = format!("▲ {}", amount(figures.excess, messages));
        facts.push(fact(&messages.capacity_over, by, kit.c.danger.fg));
    }
    let facts = row().flex_wrap().gap(layout.space.section).children(facts);
    let mut above = vec![facts];
    let mut days = days_of_excess(says, kit, line, [from, to]);
    if figures.is_hidden() {
        let count = figures.over_days.to_string();
        let hidden = fill(&messages.capacity_hidden, &[("count", &count)]);
        days.insert(0, words(kit, hidden));
    }
    if !days.is_empty() {
        above.push(col().gap(layout.space.hairline).children(days));
    }
    let causes = capacity.causes(plan, line, from, to);
    let excess = capacity.over_causes(plan, line, from, to);
    let page = state.page.min(causes.len().saturating_sub(1) / PAGE);
    let entries = causes.iter().skip(page * PAGE).take(PAGE).map(|cause| {
        let task = state.plan().tasks()[cause.task].id().clone();
        let text = if excess.iter().any(|c| c.assignment == cause.assignment) {
            &messages.capacity_cause_over
        } else {
            &messages.plan_cause
        };
        let values = [
            ("title", says.title(cause).into_owned()),
            ("amount", amount(cause.load, messages)),
        ];
        let values = values.each_ref().map(|(n, v)| (*n, v.as_str()));
        Entry {
            current: state.current() == Some(&task),
            text: with_pending(fill(text, &values), state.desk.waiting(&task), messages),
            task,
        }
    });
    let name = effort::name(&state.capacity().lines()[line].name);
    let heading = format!("{name}, {}", says.when(from));
    let act = link.clone();
    let list = task_list(
        &format!("{}/list", state.key),
        kit,
        (heading, page, causes.len()),
        above,
        entries.collect(),
        move |s: &mut S, action, tx| list_action(&act, s, action, tx),
    );
    Some(list.gap(layout.space.group))
}

impl<S: 'static> CapacityView<S> {
    /// The view named `name` to assistive technology. `get` and `get_mut` find its state.
    pub fn new(
        name: impl Into<String>,
        get: fn(&S) -> &CapacityState,
        get_mut: fn(&mut S) -> &mut CapacityState,
    ) -> CapacityView<S> {
        CapacityView {
            name: name.into(),
            link: Link::new(get, get_mut),
            data: Loadable::Ready(()),
        }
    }

    /// Marks this day and offers to go there. The view reads no clock.
    pub fn today(mut self, today: Date) -> CapacityView<S> {
        self.link.today = Some(today);
        self
    }

    /// Shows the preset of this state instead of the analysis.
    pub fn data(mut self, data: Loadable<()>) -> CapacityView<S> {
        self.data = data;
        self
    }

    /// Writes dates in the host's way instead of `2 Mar 2026`.
    pub fn format_date(mut self, format: impl Fn(Date) -> String + 'static) -> CapacityView<S> {
        self.link.dated(format);
        self
    }

    /// Lets the user change the plan: move the work of a task to other days, give it to someone else,
    /// change its amount, add and remove people. Each step asks
    /// [`CapacityView::on_proposal`] once; the plan stays until the host sets another one. Off unless
    /// turned on.
    pub fn editable(mut self, editable: bool) -> CapacityView<S> {
        self.link.editable = editable;
        self.link.structured = editable;
        self
    }

    /// The tasks that the user cannot change.
    pub fn locked(mut self, tasks: impl IntoIterator<Item = Id>) -> CapacityView<S> {
        self.link.locked = std::rc::Rc::new(tasks.into_iter().collect());
        self
    }

    /// Reports each change that the user asks for. The host answers with [`CapacityState::accept`] or
    /// [`CapacityState::reject`].
    pub fn on_proposal(
        mut self,
        f: impl Fn(&mut S, WorkProposal, &mut Tx) + 'static,
    ) -> CapacityView<S> {
        self.link.asks = Some(std::rc::Rc::new(f));
        self
    }

    /// Reports each completed action.
    pub fn on_event(
        mut self,
        f: impl Fn(&mut S, CapacityEvent, &mut Tx) + 'static,
    ) -> CapacityView<S> {
        let emit: Emit<S, CapacityEvent> = std::rc::Rc::new(f);
        self.link.emit = Some(emit);
        self
    }

    /// The element. An open menu stands in it, so a part of the page that scrolls or clips may cut it
    /// off; [`CapacityView::build_in`] avoids that.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        let mut layer = Vec::new();
        let view = self.build_in(s, kit, &mut layer);
        view.children(layer)
    }

    /// The element, with an open menu in `layer`, which the host puts over its window with
    /// `rune_kit::root`.
    pub fn build_in(mut self, s: &S, kit: &Kit, layer: &mut Vec<El>) -> El {
        self.link.dressed(kit);
        let state = (self.link.get)(s);
        let ready = matches!(self.data, Loadable::Ready(()));
        let bar = tools(&self.link, state, kit, ready, layer);
        let space = measures(kit).space;
        let root = shell(&state.key, kit).gap(space.group).child(bar);
        if !ready {
            let key = format!("{}/state", state.key);
            return root.child(loadable(key, &self.data, kit, |()| el()));
        }
        let count = state.over_count().to_string();
        let summary = fill(&self.link.messages.capacity_summary, &[("count", &count)]);
        let (above, under) = self
            .link
            .around(state, kit, state.size[0] + state.beside(), layer);
        let escape = self.link.clone();
        let content = match state.mode {
            CapacityMode::Histogram => self.grid(state, kit, self.link.clone()),
            CapacityMode::Table => capacity_table::table(&self.link, state, kit, &self.name),
        };
        let keys_of = self.link.clone();
        let content = content.on_key(move |s: &mut S, event, tx| keys(&keys_of, s, event, tx));
        let below = details(&self.link, state, kit).unwrap_or_else(|| {
            words(kit, self.link.messages.capacity_choose.clone())
                .color(kit.c.text_muted)
                .key(format!("{}/choose", state.key))
        });
        root.on_key(move |s: &mut S, event, tx| {
            let take = event.key == Key::Escape && (escape.get)(s).selected;
            if take {
                clear(&escape, s, tx);
            }
            take
        })
        .child(
            words(kit, summary)
                .color(kit.c.text_muted)
                .key(format!("{}/summary", state.key)),
        )
        .children(above)
        .child(content)
        .child(below)
        .children(under)
    }

    /// The cells alone, without handlers, for a story whose host has no state.
    #[cfg(feature = "stories")]
    pub(super) fn picture(mut self, state: &CapacityState, kit: &Kit) -> El {
        self.link.dressed(kit);
        self.link.live = false;
        let link = self.link.clone();
        self.grid(state, kit, link)
    }

    fn grid(&self, state: &CapacityState, kit: &Kit, link: Ties<S>) -> El {
        let columns = state.columns(link.first);
        let top = (state.top.floor() as usize).min(state.count());
        let rows = top..(top + state.rows_in(link.high.resource)).min(state.count());
        let count = state.count().to_string();
        let mut summary = fill(&link.messages.capacity_rows, &[("count", &count)]);
        if link.editable {
            summary = format!("{summary}. {}", link.work.capacity_keys);
        }
        let mut room = el().grow(1.0).self_stretch().min_h(0.0).child(
            body(&link, state, kit, &columns, rows.clone())
                .absolute(0.0, 0.0)
                .w_full()
                .h_full(),
        );
        let measure = link.clone();
        room = handled(link.live, room, |room| {
            // The room of the cells is that of the body, without the names.
            room.on_layout_tx(move |s: &mut S, [_, _, width, height], _| {
                let state = (measure.get_mut)(s);
                state.first = measure.first;
                state.lay([width, height], measure.high.resource);
            })
        });
        // No higher than its rows, so that the causes stand right below them.
        let most = link.high.head + state.count() as f32 * link.high.resource;
        let mut grid = col()
            .key(format!("{}/grid", state.key))
            .role("grid")
            .label(self.name.clone())
            .description(summary)
            .row_count(state.count() + 1)
            .focusable(true)
            .grow(1.0)
            .self_stretch()
            .min_h(0.0)
            .max_h(most)
            .child(heads(&link, state, kit, &columns))
            .child(room);
        let from = state.bounds(state.day, link.first)[0];
        if rows.contains(&state.row) && columns.contains(&from) {
            grid = grid.active_descendant(format!("{}/cell/{}/{from}", state.key, state.row));
        }
        grid
    }
}
