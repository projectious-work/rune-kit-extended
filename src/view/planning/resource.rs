//! `ResourceView`: resources against their capacity (`PLV-020` to `PLV-023`).

use std::borrow::Cow;
use std::collections::BTreeSet;

use rune::{Color, El, Key, KeyEvent, Tx, TxHandler, col, el, row};
use rune_kit::Kit;

use super::common::{
    Emit, Entry, Heights, Link, ListAction, PAGE, amount, choice, grouped_toolbar, handled, say,
    shell, some_titles, task_list, waiting_outline, way, with_edge, with_pending,
    with_pending_count,
};
use super::desk::Shift;
use super::desk_line::goes;
use super::parts::words;
use super::resource_state::{BucketSize, ResourceEvent, ResourceState};
use super::staff::{WorkProposal, hand_of};
use super::text::Dates;
use crate::model::base::{Id, Loadable, effort};
use crate::model::plan::{Bucket, Cause};
use crate::model::time::Date;
use crate::view::messages::{Messages, fill};
use crate::view::patterns::loadable;
use crate::view::render::{clip, pulled, scroll_beside};
use crate::view::tokens::{ChartTokens, PlanningTokens, measures, overline};

/// The widths of a column of time and of the names.
pub(super) const COLUMN: f32 = 108.0;
pub(super) const NAMES: f32 = 168.0;
/// Where the capacity stands on the bar of a cell, as a share of its width.
pub(super) const LIMIT: f32 = 0.7;

type Ties<S> = Link<S, ResourceState, ResourceEvent>;

/// Resources with their work against their capacity, day by day or week by week.
///
/// Give it room to grow into: it takes the size its parent gives it.
#[must_use = "build gives the element"]
pub struct ResourceView<S> {
    name: String,
    link: Ties<S>,
    data: Loadable<()>,
}

/// What a build of the view draws from.
struct Draw<'a> {
    state: &'a ResourceState,
    kit: &'a Kit,
    /// The first day of each shown column and the shown resources.
    columns: Vec<i64>,
    rows: std::ops::Range<usize>,
}

/// The title of the task at a position.
fn title(state: &ResourceState, task: usize) -> Cow<'_, str> {
    effort::name(state.plan().tasks()[task].title())
}

/// The name of the resource at a position.
fn who(state: &ResourceState, resource: usize) -> Cow<'_, str> {
    effort::name(state.plan().resources()[resource].name())
}

/// How many tasks of a cell of a resource wait for an answer.
fn waiting(state: &ResourceState, pending: &BTreeSet<Id>, resource: usize, from: i64) -> usize {
    if pending.is_empty() && state.proposals().is_empty() {
        return 0;
    }
    let to = from + state.step();
    let (plan, loads) = state.drawn();
    let causes = loads.causes(plan, resource, from, to);
    let tasks: BTreeSet<&Id> = causes
        .iter()
        .map(|c| state.plan().tasks()[c.task].id())
        .filter(|id| pending.contains(id) || state.desk.waiting(id))
        .collect();
    tasks.len()
}

/// The name of the cell of a resource from a day.
fn cell_name(
    state: &ResourceState,
    (messages, dates, pending): (&Messages, &Dates, &BTreeSet<Id>),
    at: (usize, i64),
) -> String {
    let (resource, from) = at;
    let to = from + state.step();
    let (plan, loads) = state.drawn();
    let sums = loads.bucket(plan, resource, from, to);
    let date = Date::from_day_number(from).map_or_else(String::new, |d| dates(d));
    let when = match state.bucket() {
        BucketSize::Day => date,
        BucketSize::Week => fill(&messages.plan_week_of, &[("date", &date)]),
    };
    let mut name = fill(
        &messages.plan_cell,
        &[
            ("name", &who(state, resource)),
            ("when", &when),
            ("load", &amount(sums.load, messages)),
            ("capacity", &amount(sums.capacity, messages)),
        ],
    );
    if sums.is_over() {
        let over = match state.bucket() {
            BucketSize::Day => {
                let more = amount(sums.load - sums.capacity, messages);
                fill(&messages.plan_over, &[("amount", &more)])
            }
            BucketSize::Week => {
                let days = sums.over_days.to_string();
                fill(&messages.plan_over_days, &[("count", &days)])
            }
        };
        let causes = loads.causes(plan, resource, from, to);
        let titles = causes.iter();
        let titles = titles.map(|c| state.plan().tasks()[c.task].title());
        let list = some_titles(titles, messages);
        let from = fill(&messages.plan_from, &[("list", &list)]);
        name = format!("{name}, {over}, {from}");
    }
    with_pending_count(name, waiting(state, pending, resource, from), messages)
}

/// Moves the cursor, keeps it shown, says where it is and reports it.
fn move_to<S: 'static>(link: &Ties<S>, s: &mut S, row: usize, day: i64, tx: &mut Tx) {
    let state = (link.get_mut)(s);
    state.row_height = link.high.resource;
    let row = row.min(state.count().saturating_sub(1));
    if state.count() == 0 || (row == state.row && day == state.day) {
        return;
    }
    act(link, s, tx, |state| {
        (state.row, state.day, state.page) = (row, day, 0);
        state.keep_dated();
        state.reveal(link.first);
    });
    let state = (link.get)(s);
    let from = state.column_start(state.day, link.first);
    say(
        tx,
        cell_name(
            state,
            (&link.messages, &link.dates, &link.pending),
            (state.row, from),
        ),
    );
}

/// Takes a step and reports what it did to the cursor and to the shown part (`RKA-065`).
fn act<S: 'static>(link: &Ties<S>, s: &mut S, tx: &mut Tx, step: impl FnOnce(&mut ResourceState)) {
    let state = (link.get_mut)(s);
    let cursor = (state.row, state.day);
    let shown = [state.left.floor(), state.top.floor()];
    step(state);
    let moved = (state.row, state.day) != cursor;
    let scrolled_away = [state.left.floor(), state.top.floor()] != shown;
    if let Some((resource, date)) = state.cursor().filter(|_| moved) {
        let resource = resource.clone();
        link.send(s, ResourceEvent::CursorMoved { resource, date }, tx);
    }
    if scrolled_away {
        scrolled(link, s, tx);
    }
}

/// Shows the shown time `columns` columns later, the cursor with it.
fn pan<S: 'static>(link: &Ties<S>, s: &mut S, columns: i64, tx: &mut Tx) {
    act(link, s, tx, |state| {
        let by = columns * state.step();
        state.left += by as f64;
        state.day += by;
        state.page = 0;
        state.keep_dated();
    });
}

fn scrolled<S: 'static>(link: &Ties<S>, s: &mut S, tx: &mut Tx) {
    let state = (link.get_mut)(s);
    if let Some(date) = Date::from_day_number(state.left.floor() as i64) {
        link.send(s, ResourceEvent::Scrolled(date), tx);
    }
}

fn set_bucket<S: 'static>(link: &Ties<S>, s: &mut S, bucket: BucketSize, tx: &mut Tx) {
    let state = (link.get_mut)(s);
    if state.bucket == bucket {
        return;
    }
    state.bucket = bucket;
    link.send(s, ResourceEvent::BucketChanged(bucket), tx);
    act(link, s, tx, |state| {
        state.left = state.day as f64;
        state.keep_dated();
    });
}

fn go_today<S: 'static>(link: &Ties<S>, s: &mut S, tx: &mut Tx) {
    let Some(today) = link.today else { return };
    act(link, s, tx, |state| state.show(today));
}

/// Lists the tasks of the cursor's cell and, by keyboard, puts the focus on the first.
fn open<S: 'static>(link: &Ties<S>, s: &mut S, focus: bool, tx: &mut Tx) {
    let state = (link.get_mut)(s);
    (state.open, state.page) = (true, 0);
    if focus {
        tx.focus(format!("{}/list/item/0", state.key), true);
    }
    if let Some((resource, date)) = state.cursor() {
        let resource = resource.clone();
        link.send(s, ResourceEvent::Opened { resource, date }, tx);
    }
}

fn close<S: 'static>(link: &Ties<S>, s: &mut S, tx: &mut Tx) {
    let state = (link.get_mut)(s);
    state.open = false;
    tx.focus(format!("{}/grid", state.key), true);
    link.send(s, ResourceEvent::Closed, tx);
}

fn list_action<S: 'static>(link: &Ties<S>, s: &mut S, action: ListAction, tx: &mut Tx) {
    let state = (link.get_mut)(s);
    match action {
        ListAction::Close => close(link, s, tx),
        ListAction::Page(page) => state.page = page,
        ListAction::Task(task) => {
            if state.current.as_ref() == Some(&task) {
                link.send(s, ResourceEvent::Activated(task), tx);
            } else {
                state.current = Some(task.clone());
                link.send(s, ResourceEvent::CurrentChanged(task), tx);
            }
        }
    }
}

/// The keys of the cells.
fn keys<S: 'static>(link: &Ties<S>, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
    let mods = event.mods;
    if mods.cmd || mods.ctrl || mods.alt {
        return false;
    }
    if link.edit_key(s, event, "m", tx) {
        return true;
    }
    let state = (link.get)(s);
    let (row, day, step) = (state.row, state.day, state.step());
    let columns = state.columns_shown().max(1) as i64;
    let left = state.column_start(state.left.floor() as i64, link.first);
    let page = state.rows_shown().max(1);
    match &event.key {
        Key::Left if mods.shift => pan(link, s, -columns, tx),
        Key::Right if mods.shift => pan(link, s, columns, tx),
        Key::Left => move_to(link, s, row, day - step, tx),
        Key::Right => move_to(link, s, row, day + step, tx),
        Key::Up => move_to(link, s, row.saturating_sub(1), day, tx),
        Key::Down => move_to(link, s, row + 1, day, tx),
        Key::PageUp => move_to(link, s, row.saturating_sub(page), day, tx),
        Key::PageDown => move_to(link, s, row + page, day, tx),
        Key::Home => move_to(link, s, row, left, tx),
        Key::End => move_to(link, s, row, left + (columns - 1) * step, tx),
        Key::Enter => open(link, s, true, tx),
        Key::Text(c) if c == "+" || c == "=" => set_bucket(link, s, BucketSize::Day, tx),
        Key::Text(c) if c == "-" => set_bucket(link, s, BucketSize::Week, tx),
        Key::Text(c) if c.eq_ignore_ascii_case("t") && link.today.is_some() => {
            go_today(link, s, tx);
        }
        _ => return false,
    }
    true
}

/// The wheel: rows downwards, time sideways.
fn wheel<S: 'static>(link: &Ties<S>, s: &mut S, dx: f32, dy: f32, tx: &mut Tx) {
    let state = (link.get_mut)(s);
    state.row_height = link.high.resource;
    let before = (state.left.floor(), state.top.floor());
    state.left -= f64::from(dx / COLUMN) * state.step() as f64;
    state.keep_dated();
    let most = state.count().saturating_sub(state.rows_shown().max(1)) as f64;
    state.top = (state.top - f64::from(dy / link.high.resource)).clamp(0.0, most);
    if (state.left.floor(), state.top.floor()) != before {
        scrolled(link, s, tx);
    }
}

fn buttons<S: 'static>(link: &Ties<S>, state: &ResourceState, kit: &Kit, live: bool) -> Vec<El> {
    const SIZES: [BucketSize; 2] = [BucketSize::Day, BucketSize::Week];
    let messages = kit.ext::<Messages>();
    let key = |name: &str| format!("{}/toolbar/{name}", state.key);
    let chosen = SIZES.iter().position(|&b| b == state.bucket()).unwrap_or(0);
    let labels = [
        ("day", messages.gantt_day.as_str()),
        ("week", &messages.gantt_week),
    ];
    let picked = link.clone();
    let pick = live.then_some(move |s: &mut S, at: usize, tx: &mut Tx| {
        set_bucket(&picked, s, SIZES[at], tx);
    });
    let paged = link.clone();
    let today = link.today.map(|_| {
        let link = link.clone();
        move |s: &mut S, tx: &mut Tx| go_today(&link, s, tx)
    });
    let page = move |s: &mut S, by: i8, tx: &mut Tx| {
        let columns = (paged.get)(s).columns_shown().max(1) as i64;
        pan(&paged, s, i64::from(by) * columns, tx);
    };
    vec![
        choice(kit, &messages.gantt_zoom, key, &labels, chosen, pick),
        way(kit, key, live, page, today),
    ]
}

/// The dates above the columns.
fn heads<S: 'static>(link: &Ties<S>, draw: &Draw<'_>) -> El {
    let kit = draw.kit;
    let messages = kit.ext::<Messages>();
    let space = measures(kit).space;
    let head = |seen: String, said: String, width: f32, color: Color| {
        col()
            .w(width)
            .h(link.high.head)
            .justify_center()
            .px(space.control)
            .role("columnheader")
            .label(said)
            .child(words(kit, seen).color(color).a11y_hidden())
    };
    let title = messages.plan_resource.clone();
    let wide = draw.state.beside();
    let mut names = head(title.clone(), title.clone(), wide, kit.c.text_muted);
    if link.live {
        let (get_mut, range) = (link.get_mut, draw.state.names.range(NAMES, COLUMN));
        let place = (draw.state.key.as_str(), title.as_str());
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
    for &from in &draw.columns {
        let date = link.date(from);
        let seen = link.short_date(from);
        let today = link.today.map(Date::day_number);
        let here = today.is_some_and(|t| t >= from && t < from + draw.state.step());
        if !here {
            out.push(head(seen, date, COLUMN, kit.c.text_muted));
            continue;
        }
        // To the eye a dot in the accent, as in the calendar: red means too much work.
        let seen = format!("● {seen}");
        let said = format!("{date} · {}", messages.gantt_today);
        let cell = head(seen, said, COLUMN, kit.c.text_accent);
        out.push(cell.key(format!("{}/today", draw.state.key)));
    }
    row().role("row").self_stretch().children(out)
}

/// The bar of a cell: the load from the left against the mark of the capacity.
fn meter(kit: &Kit, sums: Bucket) -> El {
    let high = Heights::of(kit).strip;
    let tokens = kit.ext::<PlanningTokens>();
    let layout = measures(kit);
    let width = COLUMN - 2.0 * layout.space.control;
    let share = if sums.capacity > 0 {
        sums.load as f32 / sums.capacity as f32
    } else if sums.load > 0 {
        f32::INFINITY
    } else {
        0.0
    };
    let long = (share * LIMIT).min(1.0) * width;
    let color = if sums.is_over() {
        tokens.conflict
    } else {
        tokens.task
    };
    el().w(width)
        .h(high)
        .fill(kit.c.layer_02)
        .radius(layout.shape.small)
        .child(el().w(long).h(high).fill(color).absolute(0.0, 0.0))
        .child(
            el().w(layout.shape.line_strong)
                .h(high)
                .fill(kit.c.text_base)
                .absolute(LIMIT * width, 0.0),
        )
}

/// One cell.
fn cell<S: 'static>(link: &Ties<S>, draw: &Draw<'_>, resource: usize, from: i64) -> El {
    let (state, kit) = (draw.state, draw.kit);
    let messages = &link.messages;
    let layout = measures(kit);
    let tokens = kit.ext::<PlanningTokens>();
    let to = from + state.step();
    let (plan, loads) = state.drawn();
    let sums = loads.bucket(plan, resource, from, to);
    let cursor = state.row == resource && state.column_start(state.day, link.first) == from;
    let mut inside = Vec::new();
    if sums.load > 0 || sums.capacity > 0 {
        let values = [
            ("load", amount(sums.load, messages)),
            ("capacity", amount(sums.capacity, messages)),
        ];
        let values = values.each_ref().map(|(n, v)| (*n, v.as_str()));
        let mut line = fill(&messages.plan_load, &values);
        if sums.is_over() {
            line = format!("▲ {line}");
        }
        let mut shown = words(kit, line);
        if sums.is_over() {
            shown = shown.font(overline(kit));
        }
        inside.push(
            shown
                .truncate()
                .max_w(COLUMN - layout.space.control)
                .a11y_hidden(),
        );
        inside.push(meter(kit, sums).a11y_hidden());
    }
    let ground = if sums.capacity == 0 {
        tokens.non_working
    } else {
        tokens.working
    };
    let id = state.plan().resources()[resource].id().clone();
    let own = format!("{}/cell/{id}/{from}", state.key);
    let press = link.clone();
    let offered = offered(state, (resource, from));
    let mut out = col()
        .key(own)
        .role("gridcell")
        .label(cell_name(
            state,
            (messages, &link.dates, &link.pending),
            (resource, from),
        ))
        .a11y_selected(cursor)
        .focusable(false)
        .w(COLUMN)
        .h(link.high.resource)
        .justify_center()
        .items_center()
        .gap(layout.space.control)
        .fill(ground)
        .children(inside);
    out = handled(link.live, out, |out| {
        out.on_press(TxHandler::new(move |s: &mut S, tx| {
            let state = (press.get_mut)(s);
            tx.focus(format!("{}/grid", state.key), false);
            if state.row == resource && state.column_start(state.day, press.first) == from {
                open(&press, s, false, tx);
            } else {
                move_to(&press, s, resource, from, tx);
            }
            press.choose(s, offered.as_ref(), tx);
        }))
    });
    out = pulled_cell(link, draw, out, (resource, from));
    let causes = loads.causes(plan, resource, from, to);
    let holds = |task: &Id| causes.iter().any(|c| plan.tasks()[c.task].id() == task);
    let shift = state.desk.shift.as_ref();
    let here = shift.is_some_and(|shift| goes_here(state, shift, resource) && holds(&shift.task));
    if here {
        let goes = goes(kit).key(format!("{}/goes/{id}/{from}", state.key));
        out = out.child(goes.w(COLUMN).h(link.high.resource).absolute(0.0, 0.0));
    }
    if state.current().is_some_and(holds) {
        let selection = kit.ext::<ChartTokens>().selection;
        out = out.fill(selection.alpha(selection.a * 0.2));
    }
    if waiting(state, &link.pending, resource, from) > 0 {
        out = out.child(waiting_outline(kit));
    }
    if cursor {
        out.border(layout.shape.line_strong, kit.c.border_focus)
    } else if sums.is_over() && !here {
        out.border(layout.shape.line_strong, tokens.conflict)
    } else {
        // Each cell draws two of its edges, so that no line is drawn twice.
        let line = layout.shape.line;
        out.border_sides([line, 0.0, 0.0, line], kit.c.border_muted)
    }
}

/// Whether the preview is about the work of this resource.
fn goes_here(state: &ResourceState, shift: &Shift, resource: usize) -> bool {
    let work = shift.work.as_ref();
    let hand = work.and_then(|work| hand_of(state.plan(), work));
    shift.lane.or(hand) == Some(resource)
}

/// The task that a cell offers to change: the current one, else the one that loads it most. It is of
/// the plan itself, so that the cell keeps its handler while the preview empties it.
fn offered(state: &ResourceState, (resource, from): (usize, i64)) -> Option<Id> {
    let causes = state
        .loads()
        .causes(state.plan(), resource, from, from + state.step());
    let id = |cause: &Cause| state.plan().tasks()[cause.task].id();
    let current = causes.iter().find(|&c| Some(id(c)) == state.current());
    let found = current.or(causes.iter().max_by_key(|c| c.load));
    found.map(|cause| id(cause).clone())
}

/// The cell with a pointer that pulls the work of the task that it offers. A finger pulls only the current task; elsewhere it scrolls.
fn pulled_cell<S: 'static>(
    link: &Ties<S>,
    draw: &Draw<'_>,
    cell: El,
    (resource, from): (usize, i64),
) -> El {
    let state = draw.state;
    if !link.live || !link.editable {
        return cell;
    }
    let task = offered(state, (resource, from));
    let Some(task) = task.filter(|t| !link.touch || state.current() == Some(t)) else {
        return cell;
    };
    let link = link.clone();
    let shown = resource - draw.rows.start;
    let corner = [0.0, shown as f32 * link.high.resource];
    pulled(cell, link.touch, move |s: &mut S, pull, tx| {
        link.pull_work(s, &task, (resource, corner), pull, tx);
    })
}

/// The name of a resource with its capacity.
fn name_cell(draw: &Draw<'_>, resource: usize) -> El {
    let high = Heights::of(draw.kit).resource;
    let (state, kit) = (draw.state, draw.kit);
    let messages = kit.ext::<Messages>();
    let space = measures(kit).space;
    let who = &state.plan().resources()[resource];
    let capacity = amount(i64::from(who.capacity()) * 1_000, &messages);
    let mut under = fill(&messages.plan_per_day, &[("amount", &capacity)]);
    let without = state.drawn().1.without_days(resource);
    if without > 0 {
        let count = without.to_string();
        let without = fill(&messages.plan_without_days, &[("count", &count)]);
        under = format!("{under}, {without}");
    }
    col()
        .w(state.beside())
        .h(high)
        .justify_center()
        .px(space.control)
        .role("rowheader")
        .label(format!("{}, {under}", effort::name(who.name())))
        .child(words(kit, who.name()).truncate().a11y_hidden())
        .child(
            words(kit, under)
                .color(kit.c.text_muted)
                .truncate()
                .a11y_hidden(),
        )
}

/// The shown resources with their cells.
fn body<S: 'static>(link: &Ties<S>, draw: &Draw<'_>) -> El {
    let rows = draw.rows.clone().map(|resource| {
        let cells = draw
            .columns
            .iter()
            .map(|&from| cell(link, draw, resource, from));
        row()
            .key(format!("{}/row/{resource}", draw.state.key))
            .role("row")
            .row_index(resource + 2)
            .h(link.high.resource)
            .child(name_cell(draw, resource))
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

/// The tasks of the cursor's cell.
fn list<S: 'static>(link: &Ties<S>, state: &ResourceState, kit: &Kit) -> Option<El> {
    state.cursor().filter(|_| state.open)?;
    let messages = &link.messages;
    let from = state.column_start(state.day, link.first);
    let (plan, loads) = state.drawn();
    let causes = loads.causes(plan, state.row, from, from + state.step());
    let page = state.page.min(causes.len().saturating_sub(1) / PAGE);
    let entries = causes.iter().skip(page * PAGE).take(PAGE).map(|cause| {
        let task = state.plan().tasks()[cause.task].id().clone();
        let values = [
            ("title", title(state, cause.task).into_owned()),
            ("amount", amount(cause.load, messages)),
        ];
        let values = values.each_ref().map(|(n, v)| (*n, v.as_str()));
        Entry {
            current: state.current() == Some(&task),
            text: with_pending(
                fill(&messages.plan_cause, &values),
                link.pending.contains(&task) || state.desk.waiting(&task),
                messages,
            ),
            task,
        }
    });
    let name = who(state, state.row);
    let heading = format!("{name}, {}", link.date(from));
    let act = link.clone();
    Some(task_list(
        &format!("{}/list", state.key),
        kit,
        (heading, page, causes.len()),
        Vec::new(),
        entries.collect(),
        move |s: &mut S, action, tx| list_action(&act, s, action, tx),
    ))
}

impl<S: 'static> ResourceView<S> {
    /// The view named `name` to assistive technology. `get` and `get_mut` find its state.
    pub fn new(
        name: impl Into<String>,
        get: fn(&S) -> &ResourceState,
        get_mut: fn(&mut S) -> &mut ResourceState,
    ) -> ResourceView<S> {
        ResourceView {
            name: name.into(),
            link: Link::new(get, get_mut),
            data: Loadable::Ready(()),
        }
    }

    /// Marks this day and offers to go there. The view reads no clock.
    pub fn today(mut self, today: Date) -> ResourceView<S> {
        self.link.today = Some(today);
        self
    }

    /// Marks the tasks whose change the host has not decided yet (`RKA-085`).
    pub fn pending(mut self, tasks: impl IntoIterator<Item = Id>) -> ResourceView<S> {
        self.link.pending = std::rc::Rc::new(tasks.into_iter().collect());
        self
    }

    /// Shows the preset of this state instead of the resources.
    pub fn data(mut self, data: Loadable<()>) -> ResourceView<S> {
        self.data = data;
        self
    }

    /// Writes dates in the host's way instead of `2 Mar 2026`.
    pub fn format_date(mut self, format: impl Fn(Date) -> String + 'static) -> ResourceView<S> {
        self.link.dated(format);
        self
    }

    /// Lets the user change the plan: move the work of a task to other days, give it to someone else,
    /// change its amount, add and remove people. Each step asks
    /// [`ResourceView::on_proposal`] once; the plan stays until the host sets another one. Off unless
    /// turned on.
    pub fn editable(mut self, editable: bool) -> ResourceView<S> {
        self.link.editable = editable;
        self.link.structured = editable;
        self
    }

    /// The tasks that the user cannot change.
    pub fn locked(mut self, tasks: impl IntoIterator<Item = Id>) -> ResourceView<S> {
        self.link.locked = std::rc::Rc::new(tasks.into_iter().collect());
        self
    }

    /// Reports each change that the user asks for. The host answers with [`ResourceState::accept`] or
    /// [`ResourceState::reject`].
    pub fn on_proposal(
        mut self,
        f: impl Fn(&mut S, WorkProposal, &mut Tx) + 'static,
    ) -> ResourceView<S> {
        self.link.asks = Some(std::rc::Rc::new(f));
        self
    }

    /// Reports each completed action.
    pub fn on_event(
        mut self,
        f: impl Fn(&mut S, ResourceEvent, &mut Tx) + 'static,
    ) -> ResourceView<S> {
        let emit: Emit<S, ResourceEvent> = std::rc::Rc::new(f);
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
        let link = self.link.clone();
        let escape = self.link.clone();
        root.on_key(move |s: &mut S, event, tx| {
            let take = event.key == Key::Escape && (escape.get)(s).open;
            if take {
                close(&escape, s, tx);
            }
            take
        })
        .children(above)
        .child(self.grid(state, kit, link))
        .children(list(&self.link, state, kit))
        .children(below)
        .children(layer)
    }

    /// The cells alone, without handlers, for a story whose host has no state.
    #[cfg(feature = "stories")]
    pub(super) fn picture(mut self, state: &ResourceState, kit: &Kit) -> El {
        self.link.dressed(kit);
        self.link.live = false;
        let link = self.link.clone();
        self.grid(state, kit, link)
    }

    fn grid(&self, state: &ResourceState, kit: &Kit, link: Ties<S>) -> El {
        let step = state.step();
        let left = state.column_start(state.left.floor() as i64, link.first);
        let top = (state.top.floor() as usize).min(state.count());
        let draw = Draw {
            state,
            kit,
            columns: (0..state.columns_shown() as i64)
                .map(|i| left + i * step)
                .collect(),
            rows: top..(top + state.rows_in(link.high.resource)).min(state.count()),
        };
        let count = state.count().to_string();
        let mut summary = fill(&link.messages.plan_resources, &[("count", &count)]);
        if link.editable {
            summary = format!("{summary}. {}", link.work.resource_keys);
        }
        let mut room = el()
            .grow(1.0)
            .self_stretch()
            .min_h(0.0)
            .child(body(&link, &draw).absolute(0.0, 0.0).w_full().h_full());
        let measure = link.clone();
        room = handled(link.live, room, |room| {
            // The room of the cells is that of the body, without the names.
            room.on_layout_tx(move |s: &mut S, [_, _, width, height], _| {
                let state = (measure.get_mut)(s);
                state.first = measure.first;
                state.lay([width, height], measure.high.resource);
            })
        });
        // No higher than its rows, so that the list of a cell stands right below them.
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
            .child(heads(&link, &draw))
            .child(room);
        let keys_of = link.clone();
        grid = handled(link.live, grid, |grid| {
            grid.on_key(move |s: &mut S, event, tx| keys(&keys_of, s, event, tx))
        });
        let from = state.column_start(state.day, link.first);
        if draw.rows.contains(&state.row)
            && draw.columns.contains(&from)
            && let Some((id, _)) = state.cursor()
        {
            grid = grid.active_descendant(format!("{}/cell/{id}/{from}", state.key));
        }
        grid
    }
}
