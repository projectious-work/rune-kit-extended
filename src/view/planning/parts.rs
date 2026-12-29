//! The parts of the view: toolbar, column and calendar headers, tree rows and the thumb.

use rune::{El, TxHandler, col, el, icon, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit, glyphs};

use super::link::Link;
use super::state::{GanttState, Zoom};
use super::text::{columns, number};
use super::words::locked_name;
use crate::model::base::Id;
use crate::model::plan::{Frame, Kind, is_off};
use crate::model::time::{DAY_MS, Date, Unit, ticks, ticks_from};
use crate::view::messages::{Locale, Messages, fill};
use crate::view::render::{clip, scroll_beside};
use crate::view::tokens::{ChartTokens, PlanningTokens};
use crate::view::tokens::{caption, measures, overline};

/// The width of the columns of the dates, and the room for a level of the tree.
const DATE: f32 = 84.0;
/// The least width of the tree that has room for the dates.
const DATED: f32 = 280.0;
/// The height of one of the two lines of the calendar header.
const LINE: f32 = 18.0;
/// The width of the thumb and its least height.
const THUMB: f32 = 10.0;
const LEAST_THUMB: f32 = 24.0;
/// The room a label of the upper line needs.
const MAJOR: f32 = 68.0;
/// The room a name of a month or quarter needs.
const MINOR: f32 = 32.0;

pub(super) fn button<S: 'static>(
    kit: &Kit,
    label: &str,
    key: String,
    pressed: Option<bool>,
    live: bool,
    press: impl Fn(&mut S, &mut rune::Tx) + 'static,
) -> El {
    let button = Button::new(label)
        .control_size(ControlSize::Small)
        .press_on_return(true)
        .disabled(!live)
        .on_press(TxHandler::new(press));
    // The chosen level also stands out to the eye: a pressed button alone hardly does.
    let button = match pressed {
        Some(true) => button.pressed(true).variant(ButtonVariant::Contrast),
        Some(false) => button.pressed(false),
        None => button,
    };
    button.build(kit).key(key)
}

/// The zoom levels, "go to task", where the host gives today "today" and, with a baseline or rules
/// for the critical path, the switches that show them.
pub(super) fn toolbar<S: 'static>(link: &Link<S>, state: &GanttState, kit: &Kit, live: bool) -> El {
    let messages = kit.ext::<Messages>();
    let key = |name: &str| format!("{}/toolbar/{name}", state.key);
    let levels = Zoom::ALL.map(|zoom| {
        let (label, name) = match zoom {
            Zoom::Day => (&messages.gantt_day, "day"),
            Zoom::Week => (&messages.gantt_week, "week"),
            Zoom::Month => (&messages.gantt_month, "month"),
            Zoom::Quarter => (&messages.gantt_quarter, "quarter"),
        };
        let link = link.clone();
        let on = state.zoom() == zoom;
        button(
            kit,
            label,
            key(name),
            Some(on),
            live,
            move |s: &mut S, tx| {
                link.zoom(s, zoom, tx);
            },
        )
    });
    let go = link.clone();
    let go = button(
        kit,
        &messages.gantt_go_to,
        key("go"),
        None,
        live && state.current().is_some(),
        move |s: &mut S, tx| go.go_to_current(s, tx),
    );
    let today = link.today.map(|_| {
        let link = link.clone();
        button(
            kit,
            &messages.gantt_today,
            key("today"),
            None,
            live,
            move |s: &mut S, tx| link.go_to_today(s, tx),
        )
    });
    let baseline = state.baseline().map(|_| {
        let link = link.clone();
        let shown = state.baseline_shown();
        button(
            kit,
            &messages.gantt_baseline,
            key("baseline"),
            Some(shown),
            live,
            move |s: &mut S, tx| link.baseline(s, !shown, tx),
        )
    });
    let critical = state.critical_path().map(|_| {
        let link = link.clone();
        let shown = state.critical_shown();
        button(
            kit,
            &link.details.critical.clone(),
            key("critical"),
            Some(shown),
            live,
            move |s: &mut S, tx| link.critical(s, !shown, tx),
        )
    });
    row()
        .key(format!("{}/toolbar", state.key))
        .role("toolbar")
        .label(messages.gantt_toolbar.clone())
        .flex_wrap()
        .gap(measures(kit).space.related)
        .children(
            levels
                .into_iter()
                .chain([go])
                .chain(today)
                .chain(baseline)
                .chain(critical)
                .collect::<Vec<_>>(),
        )
}

/// Why there is no critical path, where the host asks for one that this plan does not have.
pub(super) fn no_critical<S>(link: &Link<S>, state: &GanttState, kit: &Kit) -> Option<El> {
    let failed = state.critical_shown() && matches!(state.critical_path(), Some(Err(_)));
    failed.then(|| {
        text(link.details.no_critical.clone())
            .key(format!("{}/critical", state.key))
            .role("status")
            .font(caption(kit))
            .color(kit.c.text_muted)
            .wrap()
    })
}

/// A line of text in the small style.
pub(super) fn words(kit: &Kit, value: impl Into<String>) -> El {
    text(value.into())
        .font(caption(kit))
        .color(kit.ext::<PlanningTokens>().label)
        .single_line()
}

/// The widths of the title and of each date column within the width of the tree.
fn widths(tree: f32) -> (f32, Option<f32>) {
    if tree < DATED {
        (tree, None)
    } else {
        (tree - 2.0 * DATE, Some(DATE))
    }
}

/// The headers of the columns of the tree.
pub(super) fn column_heads(kit: &Kit, tree: f32) -> El {
    let messages = kit.ext::<Messages>();
    let (title, date) = widths(tree);
    let space = measures(kit).space;
    let head = |label: &str, width: f32| {
        col()
            .w(width)
            .h_full()
            .justify_end()
            .px(space.control)
            .pb(space.hairline)
            .role("columnheader")
            .label(label.to_string())
            .child(words(kit, label).color(kit.c.text_muted).a11y_hidden())
    };
    let mut heads = vec![head(&messages.gantt_task_column, title)];
    if let Some(date) = date {
        heads.push(head(&messages.gantt_start_column, date));
        heads.push(head(&messages.gantt_end_column, date));
    }
    row().w(tree).h_full().children(heads)
}

pub(super) fn month_name(messages: &Messages, month: i8) -> String {
    let names = messages.gantt_months.split_whitespace();
    let at = usize::from(month.unsigned_abs()).saturating_sub(1);
    names.clone().nth(at).unwrap_or_default().to_owned()
}

fn label(messages: &Messages, unit: Unit, day: Date) -> String {
    match unit {
        Unit::Day | Unit::Week => day.day().to_string(),
        Unit::Month => month_name(messages, day.month()),
        Unit::Quarter => {
            let quarter = ((day.month() - 1) / 3 + 1).to_string();
            fill(&messages.gantt_quarter_label, &[("quarter", &quarter)])
        }
        Unit::Year => day.year().to_string(),
    }
}

/// The two lines of calendar units above the axis.
pub(super) fn calendar_heads(state: &GanttState, kit: &Kit, frame: &Frame) -> El {
    let first_day = kit.ext::<Locale>().first_day_of_week as u8;
    let messages = kit.ext::<Messages>();
    let space = measures(kit).space;
    let (minor, major) = state.zoom().units();
    let mut out = Vec::new();
    if let Some((from, to)) = frame.days() {
        let x = |day: Date| frame.x(day.day_number() * DAY_MS);
        let upper = ticks(major, from, to);
        for (i, &day) in upper.iter().enumerate() {
            // The first unit keeps its label at the edge until the next one pushes it out.
            let at = x(day).max(0.0);
            let next = upper.get(i + 1).map_or(f32::INFINITY, |&next| x(next));
            if next - at < MAJOR {
                continue;
            }
            let text = match major {
                Unit::Month => format!("{} {}", month_name(&messages, day.month()), day.year()),
                _ => label(&messages, major, day),
            };
            out.push(words(kit, text).absolute(at + space.control, space.hairline));
        }
        let lower = ticks_from(minor, from, to, first_day);
        for (i, &day) in lower.iter().enumerate() {
            let mut at = x(day);
            // A wide column that began left of the axis keeps its name at the edge.
            let next = lower.get(i + 1).map_or(f32::INFINITY, |&next| x(next));
            if matches!(minor, Unit::Month | Unit::Quarter) && at < 0.0 && next >= MINOR {
                at = 0.0;
            }
            let text = words(kit, label(&messages, minor, day)).color(kit.c.text_muted);
            out.push(text.absolute(at + space.control, LINE + space.hairline));
        }
    }
    clip(
        el().grow(1.0)
            .min_w(0.0)
            .h_full()
            .a11y_hidden()
            .children(out),
    )
}

/// The sign that folds and unfolds, or the room for it.
fn fold<S: 'static>(link: &Link<S>, state: &GanttState, kit: &Kit, at: usize) -> El {
    let task = &state.drawn().tasks()[at];
    let layout = measures(kit);
    // A finger needs a wider place to hit than a sign.
    let room = el().w(layout.icon.regular.max(layout.target)).h_full();
    if state.drawn().children_of(at).is_empty() {
        return room;
    }
    let folded = state.is_folded(task.id());
    let link = link.clone();
    let id: Id = task.id().clone();
    let sign = if folded { "▸" } else { "▾" };
    room.key(format!("{}/fold/{id}", state.key))
        .focusable(false)
        .justify_center()
        .child(words(kit, sign))
        .on_press(TxHandler::new(move |s: &mut S, tx| {
            let folded = !(link.get)(s).is_folded(&id);
            link.fold(s, &id, folded, tx);
        }))
}

/// One row of the tree.
fn tree_row<S: 'static>(
    link: &Link<S>,
    state: &GanttState,
    kit: &Kit,
    (at, tree): (usize, f32),
    pending: bool,
) -> El {
    let messages = kit.ext::<Messages>();
    let plan = state.drawn();
    let task = &plan.tasks()[at];
    let scheduled = &state.schedule()[at];
    let (title, date) = widths(tree);
    let layout = measures(kit);
    let space = layout.space;
    let marks = state.critical_marks();
    let critical = marks.is_some_and(|c| c.tasks.contains(task.id()));
    let indent = (plan.depth_of(at) as f32 * space.group).min(title / 2.0);
    let named = match link.outline.then(|| number(state, at)).flatten() {
        Some(number) => format!("{number}  {}", task.title()),
        None => task.title().to_owned(),
    };
    let mut name = words(kit, named).truncate().grow(1.0).min_w(0.0);
    if scheduled.kind == Kind::Summary {
        name = name.font(overline(kit));
    }
    let head = row()
        .w(title)
        .h_full()
        .items_center()
        .pl(indent)
        .pr(space.control)
        .a11y_hidden()
        .child(fold(link, state, kit, at))
        .child(name)
        .children(is_off(task, scheduled).then(|| {
            icon(&glyphs::CLOCK, layout.icon.small).color(kit.ext::<PlanningTokens>().conflict)
        }))
        .children(critical.then(|| {
            icon(&glyphs::WARNING, layout.icon.small).color(kit.ext::<PlanningTokens>().conflict)
        }));
    let mut cells = vec![head];
    if let Some(width) = date {
        for value in columns(scheduled, &link.dates) {
            let cell = row()
                .w(width)
                .h_full()
                .items_center()
                .px(space.control)
                .a11y_hidden();
            cells.push(cell.child(words(kit, value)));
        }
    }
    let id = task.id().clone();
    let link_row = link.clone();
    let mut spoken = link.name_of(state, at, pending, &messages);
    if link.editable {
        spoken = locked_name(spoken, &id, state, &link.locked, &messages);
    }
    let mut line = row()
        .key(format!("{}/row/{id}", state.key))
        .w(tree)
        .h(layout.size.row)
        .role("row")
        .label(spoken)
        .level(u32::try_from(plan.depth_of(at) + 1).unwrap_or(u32::MAX))
        .focusable(false)
        .on_press(TxHandler::new(move |s: &mut S, tx| {
            link_row.press_row(s, &id, tx);
        }))
        .children(cells);
    if !plan.children_of(at).is_empty() {
        line = line.expanded(!state.is_folded(task.id()));
    }
    line
}

/// The shown rows of the tree, each at its place; the wheel over them scrolls the axis too.
pub(super) fn tree<S: 'static>(
    link: &Link<S>,
    state: &GanttState,
    kit: &Kit,
    (frame, tree): (&Frame, f32),
    pending: impl Fn(&Id) -> bool,
) -> El {
    let current = state.current_row();
    let selection = kit.ext::<ChartTokens>().selection;
    let rows = frame.rows(state.rows().len()).filter_map(|number| {
        let &at = state.rows().get(number)?;
        let id = state.drawn().tasks()[at].id();
        let mut line = tree_row(link, state, kit, (at, tree), pending(id))
            .row_index(number + 2)
            .a11y_selected(current == Some(number));
        if current == Some(number) {
            // As the engine paints a selection on the axis.
            line = line.fill(selection.alpha(selection.a * 0.2));
        }
        Some(line.absolute(0.0, frame.y(number)))
    });
    let body = clip(el().w(tree).h_full().children(rows.collect::<Vec<_>>()));
    let link = link.clone();
    let within = link.fit.map(|_| state.key.clone());
    scroll_beside(
        body,
        move |s: &mut S, input, tx| link.input(s, input, tx),
        within,
    )
}

/// The width of the place of the thumb.
pub(super) fn thumb_width(kit: &Kit) -> f32 {
    THUMB.max(measures(kit).target)
}

/// The thumb beside the axis, which a pointer drags to scroll; the keys scroll as they move.
pub(super) fn thumb<S: 'static>(link: &Link<S>, state: &GanttState, kit: &Kit) -> El {
    let count = state.rows().len() as f64;
    let height = state.size()[1];
    let shown = f64::from(height / measures(kit).size.row);
    let wide = thumb_width(kit);
    let room = col().w(wide).h_full().a11y_hidden();
    if height <= 0.0 || count <= shown {
        return room;
    }
    let long = ((shown / count) as f32 * height)
        .max(LEAST_THUMB)
        .min(height);
    let way = (state.top() / (count - shown)) as f32;
    let measures = measures(kit);
    let bar = el()
        .w(THUMB - 2.0 * measures.space.hairline)
        .h(long)
        .radius(measures.shape.full)
        .fill(kit.c.icon_faint)
        .absolute(
            measures.space.hairline,
            way.clamp(0.0, 1.0) * (height - long),
        );
    let link = link.clone();
    room.key(format!("{}/thumb", state.key))
        .child(bar)
        .on_drag(move |s: &mut S, drag, tx| {
            // The pointer holds the middle of the thumb.
            let along = f64::from((drag.y - long / 2.0) / (height - long).max(1.0));
            let keep = !drag.cancelled();
            link.drag_thumb(s, along.clamp(0.0, 1.0), drag.phase, keep, tx);
        })
}

/// The time of one point and the window of the state, as the layout takes them.
pub(super) fn frame(state: &GanttState, kit: &Kit) -> Frame {
    let [width, height] = state.size();
    Frame {
        left_ms: state.left(),
        ms_per_point: state.ms_per_point(),
        width,
        height,
        top: state.top(),
        row_height: measures(kit).size.row,
        bar_height: kit.ext::<PlanningTokens>().bar_height,
    }
}
