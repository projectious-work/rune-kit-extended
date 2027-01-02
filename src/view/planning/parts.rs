//! The parts of the view: toolbar, column and calendar headers, tree rows and the thumb.

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{El, Key, KeyEvent, Tx, TxHandler, col, el, icon, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit, TextInput, glyphs};

use super::arranging::{Aim, Carried, Naming};
use super::common::{choice, head_line, is_narrow, wide_choice, with_edge};
use super::edit::{Action, Draft};
use super::link::Link;
use super::state::{GanttState, Zoom};
use super::text::{columns, number};
use super::words::locked_name;
use crate::model::base::Id;
use crate::model::base::effort::{self, Room};
use crate::model::plan::{Frame, Kind, is_off};
use crate::model::plot::{PaintRole, Primitive};
use crate::model::time::{DAY_MS, Date, Unit, ticks, ticks_from};
use crate::view::messages::{Locale, Messages, fill};
use crate::view::patterns::columns::COLUMN;
use crate::view::patterns::{FoldedToolbar, ToolItem, people};
use crate::view::render::{clip, plan_picture, pulled, scroll_beside};
use crate::view::tokens::{ChartTokens, Design, PlanningTokens};
use crate::view::tokens::{caption, measures, overline};

/// The width of the columns of the dates, and the room for a level of the tree.
const DATE: f32 = 88.0;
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
/// How much of its color a row keeps while a pointer holds it.
const FADED: f32 = 0.45;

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

/// The zoom levels and, as far as there is room, "today" where the host gives it, "go to task" and,
/// with a baseline or rules for the critical path, the switches that show them. The rest is in a
/// menu; in a narrow view all but the zoom levels is, so that the plan begins high up.
pub(super) fn toolbar<S: 'static>(
    link: &Link<S>,
    state: &GanttState,
    kit: &Kit,
    live: bool,
    layer: &mut Vec<El>,
) -> El {
    let messages = kit.ext::<Messages>();
    let narrow = is_narrow(state.wide, kit);
    let key = |name: &str| format!("{}/toolbar/{name}", state.key);
    let levels = [
        ("day", messages.gantt_day.as_str()),
        ("week", &messages.gantt_week),
        ("month", &messages.gantt_month),
        ("quarter", &messages.gantt_quarter),
    ];
    let chosen = state.zoom() as usize;
    let zoomed = link.clone();
    let pick = (live && !link.still).then_some(move |s: &mut S, at: usize, tx: &mut rune::Tx| {
        zoomed.zoom(s, Zoom::ALL[at], tx);
    });
    let levels = if narrow {
        wide_choice(
            kit,
            &messages.gantt_zoom,
            key,
            &levels,
            chosen,
            (state.wide, pick),
        )
    } else {
        choice(kit, &messages.gantt_zoom, key, &levels, chosen, pick)
    };
    let (get, get_mut) = (Rc::clone(&link.get), Rc::clone(&link.get_mut));
    let mut tools = FoldedToolbar::new(
        messages.gantt_toolbar.clone(),
        move |s: &S| &get(s).tools,
        move |s: &mut S| &mut get_mut(s).tools,
    );
    let mut items = Vec::new();
    if link.today.is_some() {
        let today = ToolItem::action(Id::new("today"), messages.gantt_today.clone());
        items.push(today.keep(3));
    }
    let go = ToolItem::action(Id::new("go"), messages.gantt_go_to.clone());
    items.push(go.keep(1).disabled(state.current().is_none()));
    if state.baseline().is_some() {
        let (label, on) = (messages.gantt_baseline.clone(), state.baseline_shown());
        items.push(ToolItem::switch(Id::new("baseline"), label, on).keep(2));
    }
    if state.critical_path().is_some() {
        let (label, on) = (link.details.critical.clone(), state.critical_shown());
        items.push(ToolItem::switch(Id::new("critical"), label, on).keep(2));
    }
    for item in items {
        let item = if live { item } else { item.disabled(true) };
        tools = tools.item(if narrow { item.in_menu() } else { item });
    }
    let link = link.clone();
    #[cfg(feature = "stories")]
    let tools = if link.still { tools.still() } else { tools };
    let tools = tools.on_choose(move |s: &mut S, id, tx| match id.as_str() {
        "today" => link.go_to_today(s, tx),
        "go" => link.go_to_current(s, tx),
        "baseline" => {
            let shown = (link.get)(s).baseline_shown();
            link.baseline(s, !shown, tx);
        }
        "critical" => {
            let shown = (link.get)(s).critical_shown();
            link.critical(s, !shown, tx);
        }
        _ => {}
    });
    let tools = tools.build_of(&state.tools, kit, layer);
    let tools = if narrow { tools } else { tools.grow(1.0) };
    head_line(kit, narrow, [levels, tools])
}

/// Why there is no critical path, where the host asks for one that this plan does not have.
pub(super) fn no_critical<S>(link: &Link<S>, state: &GanttState, kit: &Kit) -> Option<El> {
    let failed = state.critical_shown() && matches!(state.critical_path(), Some(Err(_)));
    failed.then(|| {
        text(link.details.no_critical.clone())
            .readable(kit)
            .key(format!("{}/critical", state.key))
            .role("status")
            .font(caption(kit))
            .color(kit.c.text_muted)
            .wrap()
    })
}

/// A line of text in the small style.
pub(super) fn words(kit: &Kit, value: impl Into<String>) -> El {
    text(effort::name(&value.into()))
        .readable(kit)
        .font(caption(kit))
        .color(kit.ext::<PlanningTokens>().label)
        .single_line()
}

/// The columns of the tree: the titles of the tasks and, with enough room, two columns of dates.
pub(super) struct Tree {
    widths: Vec<f32>,
    /// The widths until the user changes one.
    given: Vec<f32>,
    /// How wide the tree can get.
    most: f32,
}

impl Tree {
    /// The least width of the axis beside the tree.
    const AXIS: f32 = 120.0;

    /// The columns in a tree that the host and the window give the width `tree`. What the user chose
    /// holds as long as the axis keeps some room.
    pub(super) fn of(tree: f32, state: &GanttState, thumb: f32) -> Tree {
        let given = if tree < DATED {
            vec![tree]
        } else {
            vec![tree - 2.0 * DATE, DATE, DATE]
        };
        let most = if state.wide > 0.0 {
            (state.wide - thumb - Tree::AXIS).max(tree)
        } else {
            f32::INFINITY
        };
        let kept = state.widths.kept(given.len());
        let kept = kept.filter(|kept| kept.iter().sum::<f32>() <= most);
        Tree {
            widths: kept.unwrap_or(&given).to_vec(),
            given,
            most,
        }
    }

    pub(super) fn wide(&self) -> f32 {
        self.widths.iter().sum()
    }

    fn title(&self) -> f32 {
        self.widths[0]
    }

    fn dates(&self) -> &[f32] {
        &self.widths[1..]
    }

    /// How narrow and how wide a column can get beside the others.
    fn range(&self, at: usize) -> [f32; 2] {
        let others = self.wide() - self.widths[at];
        let [least, most] = COLUMN;
        // Below the title stand the sign that folds and the room of the levels.
        let least = if at == 0 { 2.0 * least } else { least };
        [least, (self.most - others).clamp(least, most)]
    }
}

/// The headers of the columns of the tree, with the edges that change their widths.
pub(super) fn column_heads<S: 'static>(
    link: &Link<S>,
    state: &GanttState,
    kit: &Kit,
    tree: &Tree,
) -> El {
    let messages = kit.ext::<Messages>();
    let space = measures(kit).space;
    let labels = [
        &messages.gantt_task_column,
        &messages.gantt_start_column,
        &messages.gantt_end_column,
    ];
    let heads = tree.widths.iter().zip(labels).enumerate();
    let heads = heads.map(|(at, (&width, label))| {
        let said = words(kit, label.as_str()).color(kit.c.text_muted);
        let head = col()
            .w(width)
            .h_full()
            .justify_end()
            .px(space.control)
            .pb(space.hairline)
            .role("columnheader")
            .label(label.clone())
            .child(said.truncate().min_w(0.0).a11y_hidden());
        #[cfg(feature = "stories")]
        if link.still {
            return head;
        }
        let (link, given) = (link.clone(), tree.given.clone());
        let place = (format!("{}/column/{at}", state.key), label.as_str());
        let wide = (width, tree.range(at));
        with_edge(
            kit,
            head,
            (&place.0, place.1),
            wide,
            move |s: &mut S, what, _| {
                link.state(s).widths.change(at, what, &given);
            },
        )
    });
    let heads: Vec<El> = heads.collect();
    row().w(tree.wide()).h_full().children(heads)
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
    let ink = kit.ext::<ChartTokens>().grid_line;
    let width = measures(kit).shape.line;
    // Both lines of units have edges where their units begin, in line with those of the axis.
    let edge = |x: f32, top: f32| {
        let line = el().w(width).h(LINE + space.hairline).fill(ink);
        (x >= 0.0).then(|| line.absolute(x - width / 2.0, top))
    };
    if let Some((from, to)) = frame.days() {
        let x = |day: Date| frame.x(day.day_number() * DAY_MS);
        let upper = ticks(major, from, to);
        for (i, &day) in upper.iter().enumerate() {
            out.extend(edge(x(day), 0.0));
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
            out.extend(edge(at, LINE + space.hairline));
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
    let room = row().w(layout.icon.regular.max(layout.target)).h_full();
    if state.drawn().children_of(at).is_empty() {
        return room;
    }
    let folded = state.is_folded(task.id());
    let link = link.clone();
    let id: Id = task.id().clone();
    let sign = if folded {
        &glyphs::CHEVRON_RIGHT
    } else {
        &glyphs::CHEVRON_DOWN
    };
    room.key(format!("{}/fold/{id}", state.key))
        .focusable(false)
        .items_center()
        .justify_center()
        .child(icon(sign, layout.icon.small).color(kit.c.icon_muted))
        .on_press(TxHandler::new(move |s: &mut S, tx| {
            let folded = !(link.get)(s).is_folded(&id);
            link.fold(s, &id, folded, tx);
        }))
}

/// The field in the row of a task whose title is being written.
fn title_field<S: 'static>(link: &Link<S>, kit: &Kit, naming: &Naming, key: String) -> El {
    let layout = measures(kit);
    let (edits, writes, keys) = (link.clone(), link.clone(), link.clone());
    let height = layout.size.row - 2.0 * layout.space.hairline;
    let field = TextInput::new(&naming.edit)
        .plain()
        .text_style(caption(kit))
        .height(height)
        .width(None)
        .label(link.tree.title.clone())
        .placeholder(link.tree.title.clone())
        .on_edit_opt(move |s: &mut S| match &mut edits.state(s).draft {
            Some(Draft::Name(naming)) => Some(&mut naming.edit),
            _ => None,
        })
        .on_change(move |s: &mut S, _: &mut Tx| {
            // A change that would stop the application is taken back.
            if let Some(Draft::Name(naming)) = &mut writes.state(s).draft
                && !Room::new().takes(&naming.edit.text)
            {
                naming.edit.undo();
            }
        })
        .on_key_preview(move |s: &mut S, event: &KeyEvent, tx: &mut Tx| {
            match event.key {
                Key::Enter => keys.apply(s, tx),
                Key::Escape => return keys.cancel(s, tx),
                _ => return false,
            }
            true
        })
        .build(kit)
        .key(key);
    // The edge shows that the row takes text.
    row()
        .grow(1.0)
        .min_w(0.0)
        .h(height)
        .items_center()
        .pl(layout.space.related)
        .fill(kit.c.bg_base)
        .radius(layout.shape.small)
        .border(layout.shape.line_strong, kit.c.border_focus)
        .child(field)
}

/// Where a held row would be dropped: a line between two rows, or an edge around the task that it
/// becomes a part of, and the title at the pointer.
fn drop_marks(
    state: &GanttState,
    kit: &Kit,
    frame: &Frame,
    tree: &Tree,
    held: &Carried,
) -> Vec<El> {
    let (tree, title) = (tree.wide(), tree.title());
    let layout = measures(kit);
    let ink = kit.ext::<PlanningTokens>().preview;
    let strong = layout.shape.line_strong;
    let mut out = Vec::new();
    match held.aim {
        Some(Aim::Above { row, depth }) => {
            let left = (depth as f32 * layout.space.group).min(title / 2.0) + layout.space.control;
            // The line begins at the level that the task would have.
            let y = (frame.y(row) - strong / 2.0).max(0.0);
            let line = el().w(tree - left).h(strong).fill(ink).a11y_hidden();
            out.push(line.absolute(left, y));
        }
        Some(Aim::Into(row)) => {
            let edge = el().w(tree).h(frame.row_height).a11y_hidden();
            let edge = edge.radius(layout.shape.small).border(strong, ink);
            out.push(edge.absolute(0.0, frame.y(row)));
        }
        None => {}
    }
    let title = super::words::title(state, &held.task).into_owned();
    let name = words(kit, title).truncate().min_w(0.0);
    let card = row()
        .items_center()
        .max_w(tree * 0.75)
        .h(frame.row_height)
        .px(layout.space.control)
        .radius(layout.shape.small)
        .fill(kit.ext::<Design>().level[2].surface)
        .border(layout.shape.line, kit.c.border_muted)
        .a11y_hidden()
        .child(name);
    let card = kit.elevate(card, &kit.ext::<Design>().level[2].shadow);
    let [x, y] = held.at;
    // Beside the pointer, so that the place under it stays to be seen.
    let x = (x + layout.space.group).clamp(0.0, tree * 0.25);
    out.push(card.absolute(x, y + layout.space.related));
    out
}

/// One row of the tree.
fn tree_row<S: 'static>(
    link: &Link<S>,
    state: &GanttState,
    kit: &Kit,
    (at, tree): (usize, &Tree),
    pending: bool,
) -> El {
    let messages = kit.ext::<Messages>();
    let plan = state.drawn();
    let task = &plan.tasks()[at];
    let scheduled = &state.schedule()[at];
    let title = tree.title();
    let layout = measures(kit);
    let space = layout.space;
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
        .child(fold(link, state, kit, at));
    let naming = state.naming().filter(|naming| naming.task == *task.id());
    let head = match naming {
        // The field has a name of its own; the words of a row are those of the row.
        Some(naming) => head.child(title_field(link, kit, naming, link.field_of(state))),
        None => head.a11y_hidden().child(name),
    };
    let head = head.children(is_off(task, scheduled).then(|| {
        icon(&glyphs::CLOCK, layout.icon.small).color(kit.ext::<PlanningTokens>().conflict)
    }));
    let (signs, edge) = people::inline(kit, state.presence().at(task.id())).unzip();
    let mut cells = vec![head.children(signs)];
    if !tree.dates().is_empty() {
        for (value, &width) in columns(scheduled, &link.dates)
            .into_iter()
            .zip(tree.dates())
        {
            let cell = row()
                .w(width)
                .h_full()
                .items_center()
                .px(space.control)
                .a11y_hidden();
            let value = words(kit, value).color(kit.c.text_muted);
            cells.push(cell.child(value.truncate().min_w(0.0).shrink()));
        }
    }
    let others = people::said(kit, state.presence().at(task.id()));
    let id = task.id().clone();
    let link_row = link.clone();
    let mut spoken = link.name_of(state, at, pending, &messages);
    if link.editable {
        spoken = locked_name(spoken, &id, state, &link.locked, &messages);
    }
    let mut line = row()
        .key(format!("{}/row/{id}", state.key))
        .w(tree.wide())
        .h(layout.size.row)
        .role("row")
        .label(people::described(spoken, others))
        .level(u32::try_from(plan.depth_of(at) + 1).unwrap_or(u32::MAX))
        .focusable(false)
        .on_press(TxHandler::new(move |s: &mut S, tx| {
            let twice = tx.press_clicks() == 2;
            link_row.press_row(s, &id, tx);
            if twice && link_row.editable && link_row.structured {
                link_row.begin(s, Action::Rename, tx);
            }
        }))
        .children(cells);
    let here = state.current() == Some(task.id());
    // A finger scrolls the rows; it moves only the one that it chose before.
    if link.editable && link.structured && naming.is_none() && (here || !link.touch) {
        let (link, id) = (link.clone(), task.id().clone());
        let finger = link.touch;
        line = pulled(line, finger, move |s: &mut S, pull, tx| {
            link.carry(s, &id, pull, tx)
        });
    }
    if state.carried().is_some_and(|held| held.task == *task.id()) {
        line = line.opacity(FADED);
    }
    if let Some(edge) = edge {
        line = line.border(layout.shape.line_strong, edge);
    }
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
    (frame, tree): (&Frame, &Tree),
    pending: impl Fn(&Id) -> bool,
) -> El {
    let current = state.current_row();
    let selection = kit.ext::<ChartTokens>().selection;
    let window = frame.rows(state.rows().len());
    // A row that a pointer holds stays, also while the others scroll past it.
    let held = state.held_row().filter(|row| !window.contains(row));
    let rows = window.chain(held).filter_map(|number| {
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
    // The lines below the rows go on where those of the axis end.
    let width = measures(kit).shape.line;
    let ink = kit.ext::<ChartTokens>().grid_line;
    let lines = frame.rows(state.rows().len()).map(|number| {
        let line = el().w(tree.wide()).h(width).fill(ink).a11y_hidden();
        line.absolute(0.0, frame.y(number + 1) - width)
    });
    let drop = state
        .carried()
        .map(|held| drop_marks(state, kit, frame, tree, held));
    let shown: Vec<El> = rows
        .chain(lines)
        .chain(drop.into_iter().flatten())
        .collect();
    let body = clip(el().w(tree.wide()).h_full().children(shown));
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

/// The part of its height that a bar keeps where the planned dates are shown around it.
const BESIDE_PLANNED: f32 = 0.7;

/// The height of a bar: less where the planned dates are shown behind it.
pub(super) fn bar_height(state: &GanttState, kit: &Kit) -> f32 {
    let high = kit.ext::<PlanningTokens>().bar_height;
    if state.baseline_shown() {
        (high * BESIDE_PLANNED).round()
    } else {
        high
    }
}

/// What the pale bars behind the others are, while they are shown: the name of the baseline.
pub(super) fn legend(state: &GanttState, kit: &Kit) -> Option<El> {
    let baseline = state.baseline().filter(|_| state.baseline_shown())?;
    let layout = measures(kit);
    let (wide, high) = (layout.space.section, bar_height(state, kit));
    // The same as around the bars.
    let bar = Primitive::Rect {
        rect: [0.0, 0.0, wide, high],
        role: PaintRole::Baseline,
    };
    let sign = format!("{}/legend/sign", state.key);
    let sign = el().w(wide).h(high).child(plan_picture(sign, kit, &[bar]));
    let name = text(effort::name(baseline.name()))
        .readable(kit)
        .font(caption(kit))
        .color(kit.c.text_muted)
        .truncate();
    // The rows say the name, too.
    let legend = row()
        .key(format!("{}/legend", state.key))
        .items_center()
        .min_w(0.0)
        .gap(layout.space.related)
        .a11y_hidden();
    Some(legend.child(sign).child(name))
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
        bar_height: bar_height(state, kit),
    }
}
