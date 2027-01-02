//! What a board looks like: a column, its header and a card. Built from a `Kit` and plain values,
//! so that the stories draw the same parts.

use crate::view::tokens::Readable;
use rune::{Color, El, col, el, icon, row, text};
use rune_kit::{Kit, glyphs};

use super::model::{BoardCard, BoardColumn, Geometry};
use crate::model::base::effort;
use crate::view::messages::{Messages, fill};
use crate::view::tokens::{Design, caption, measures};

/// The width of a column that has no room to follow, in points.
pub(super) const COLUMN: f32 = 272.0;
/// The narrowest and the widest column of a board that shows all its columns.
pub(super) const COLUMNS: [f32; 2] = [216.0, 360.0];

/// The sizes of a board in a kit.
pub(super) fn geometry(kit: &Kit) -> Geometry {
    let layout = measures(kit);
    let (title, small) = (kit.ty.ui_medium.line_height, caption(kit).line_height);
    let inside = layout.space.related + layout.space.control;
    Geometry {
        column: COLUMN,
        between: layout.space.group,
        inside: layout.space.panel,
        header: layout.size.row,
        // Two lines of title and two of facts, so that every card has the same height.
        card: (2.0 * title + 2.0 * layout.space.related + 2.0 * small + 2.0 * inside)
            .max(layout.target),
        slot: layout.space.related,
        lane: layout.size.row.max(layout.target) + layout.space.group,
    }
}

/// The count of a column in words, and whether it is over its limit.
pub(super) fn count_text(messages: &Messages, count: usize, limit: Option<u32>) -> (String, bool) {
    let shown = count.to_string();
    let Some(limit) = limit else {
        if count == 1 {
            return (messages.kanban_one_card.clone(), false);
        }
        return (fill(&messages.kanban_count, &[("count", &shown)]), false);
    };
    let template = match count.cmp(&(limit as usize)) {
        std::cmp::Ordering::Less => &messages.kanban_of_limit,
        std::cmp::Ordering::Equal => &messages.kanban_full,
        std::cmp::Ordering::Greater => &messages.kanban_over,
    };
    let said = fill(
        template,
        &[("count", &shown), ("limit", &limit.to_string())],
    );
    (said, count > limit as usize)
}

/// How a column stands to the held card.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Stand {
    /// No card is held, or it would go elsewhere.
    #[default]
    Idle,
    /// The held card would go here.
    Target,
    /// It takes no card while one is held.
    Closed,
    /// The same with the pointer over it.
    Barred,
}

/// How much of the accent the ground of the target has.
const TARGET_TINT: f32 = 0.12;

impl Stand {
    /// The ground of the column.
    pub(super) fn ground(self, kit: &Kit) -> Color {
        match self {
            Stand::Target => tinted(kit, band(kit)),
            _ => band(kit),
        }
    }

    /// The opacity of its cards: a closed column steps back while a card is held.
    pub(super) fn opacity(self, kit: &Kit) -> f32 {
        match self {
            Stand::Closed | Stand::Barred => kit.ext::<Design>().state.disabled_opacity,
            _ => 1.0,
        }
    }
}

/// How far the ground of a column goes from the ground of the window at most, in OKLab lightness.
const BAND: f32 = 0.05;

/// The quiet ground of a column. It stands on the ground of the window, which some looks give the color
/// of the first layer; then it goes toward the second one, which can be as strong as a control.
fn band(kit: &Kit) -> Color {
    let (page, second) = (kit.c.page, kit.c.layer_02);
    if kit.c.layer_01 != page {
        return kit.c.layer_01;
    }
    let far = (page.to_oklab()[0] - second.to_oklab()[0]).abs();
    page.mix(second, (BAND / far.max(BAND)).min(1.0))
}

/// The color of what says that a card can go somewhere. Not the accent: that of a brand may be red,
/// which would say the opposite.
fn target_ink(kit: &Kit) -> Color {
    kit.c.info.icon
}

/// A ground with some of that color; less on a dark one, where the same share looks much brighter.
fn tinted(kit: &Kit, ground: Color) -> Color {
    let ink = target_ink(kit);
    let bright = |c: Color| c.r + c.g + c.b;
    let share = if bright(ground) < bright(ink) {
        TARGET_TINT / 2.0
    } else {
        TARGET_TINT
    };
    ground.mix(ink, share)
}

/// The room in front of a card where a dragged one would go, as large as a card.
pub(super) fn room(kit: &Kit) -> El {
    let layout = measures(kit);
    let geometry = geometry(kit);
    let place = el()
        .w_full()
        .h(geometry.card)
        .radius(layout.shape.control)
        .fill(tinted(kit, kit.c.layer_02))
        .border(layout.shape.line, target_ink(kit));
    col().w_full().child(slot(kit, false)).child(place)
}

/// The title of a column and, at the right, its count. A closed column has a lock before it; with
/// `closed` that text takes the place of the count.
pub(super) fn header(
    kit: &Kit,
    messages: &Messages,
    column: &BoardColumn,
    count: usize,
    (lock, closed): (bool, Option<&str>),
) -> El {
    let (said, over) = count_text(messages, count, column.limit);
    let ink = if over {
        kit.c.danger.fg
    } else {
        kit.c.text_muted
    };
    let layout = measures(kit);
    let said = closed.map_or(said, str::to_owned);
    let lock = lock.then(|| icon(&glyphs::LOCK, layout.icon.small).color(kit.c.icon_muted));
    let sign = over.then(|| icon(&glyphs::WARNING, layout.icon.small).color(kit.c.danger.icon));
    row()
        .h(geometry(kit).header)
        .w_full()
        .items_center()
        .px(layout.space.control)
        .gap(layout.space.related)
        .a11y_hidden()
        .child(
            text(effort::name(&column.title))
                .readable(kit)
                .font(kit.ty.ui_medium)
                .color(kit.c.text_base)
                .single_line()
                .truncate()
                .grow(1.0)
                .min_w(0.0),
        )
        .child(
            row()
                .items_center()
                .gap(layout.space.control)
                .children(lock)
                .children(sign)
                .child(
                    text(said)
                        .readable(kit)
                        .font(caption(kit))
                        .color(ink)
                        .single_line(),
                ),
        )
}

/// The box of a column around its header and list. Its ground alone sets it off; an edge says that
/// it holds too many cards, that the held card would go there or that it cannot.
pub(super) fn column_box(kit: &Kit, wide: f32, over: bool, stand: Stand) -> El {
    let layout = measures(kit);
    let (width, edge) = match stand {
        Stand::Target => (layout.shape.line_strong, target_ink(kit)),
        Stand::Barred => (layout.shape.line_strong, kit.c.icon_muted),
        _ if over => (layout.shape.line, kit.c.danger.icon),
        _ => (layout.shape.line, band(kit)),
    };
    col()
        .w(wide)
        .min_w(wide)
        .self_stretch()
        .min_h(0.0)
        .padding(layout.space.panel)
        .radius(layout.shape.panel)
        .fill(stand.ground(kit))
        .border(width, edge)
}

/// The room above a card, with the insertion mark in it if a held card would go there.
pub(super) fn slot(kit: &Kit, marked: bool) -> El {
    let layout = measures(kit);
    let room = col().w_full().h(geometry(kit).slot).justify_center();
    if !marked {
        return room;
    }
    room.child(
        el().w_full()
            .h(2.0 * layout.shape.line_strong)
            .radius(layout.shape.line_strong)
            .fill(target_ink(kit)),
    )
}

/// What a column says when it has no card.
pub(super) fn no_cards(kit: &Kit, messages: &Messages) -> El {
    text(messages.kanban_no_cards.clone())
        .readable(kit)
        .font(caption(kit))
        .color(kit.c.text_muted)
        .px(measures(kit).space.control)
}

/// How a card stands.
#[derive(Clone, Copy, Default)]
pub(super) struct Marks<'a> {
    pub(super) selected: bool,
    pub(super) held: bool,
    pub(super) locked: bool,
    /// The title of the column that an open proposal goes to.
    pub(super) waiting: Option<&'a str>,
    /// What is said about the others who are at it.
    pub(super) others: Option<&'a str>,
}

/// The assignee and the due text.
fn facts(messages: &Messages, card: &BoardCard) -> String {
    let due = card
        .due
        .as_ref()
        .map(|due| fill(&messages.kanban_due, &[("date", due)]));
    let all = card.assignee.iter().cloned().chain(due);
    all.collect::<Vec<_>>().join(" · ")
}

/// The labels of a card, each on a ground of its own.
fn tags(kit: &Kit, labels: &[String]) -> El {
    let layout = measures(kit);
    let style = caption(kit);
    let tags = labels.iter().map(|label| {
        row()
            .h(style.line_height)
            .items_center()
            .px(layout.space.control)
            .radius(layout.shape.small)
            .fill(kit.c.layer_02)
            .min_w(0.0)
            .child(
                text(effort::name(label))
                    .readable(kit)
                    .font(style)
                    .color(kit.c.text_muted)
                    .single_line()
                    .truncate()
                    .min_w(0.0),
            )
    });
    row()
        .h(style.line_height)
        .min_w(0.0)
        .gap(layout.space.control)
        .children(tags.collect::<Vec<_>>())
}

/// A card, without its key.
pub(super) fn card(kit: &Kit, messages: &Messages, card: &BoardCard, marks: Marks) -> El {
    let layout = measures(kit);
    let facts = facts(messages, card);
    let labels = card.labels.join(", ");
    // A waiting or locked card says so where its labels are, which are still read aloud.
    let state = match marks.waiting {
        Some(column) => Some((
            fill(&messages.kanban_waiting, &[("column", column)]),
            kit.c.warning.fg,
        )),
        None => marks
            .locked
            .then(|| (messages.kanban_locked.clone(), kit.c.text_muted)),
    };
    let said = [
        Some(facts.clone()),
        Some(labels.clone()),
        state.as_ref().map(|s| s.0.clone()),
        marks.others.map(str::to_owned),
    ];
    let said: Vec<_> = said
        .into_iter()
        .flatten()
        .filter(|s| !s.is_empty())
        .collect();
    let line = |value: String, color| {
        let line = text(effort::name(&value))
            .readable(kit)
            .font(caption(kit))
            .color(color)
            .single_line();
        line.truncate().min_w(0.0)
    };
    let last = match state {
        Some((said, ink)) => line(said, ink),
        None => tags(kit, &card.labels),
    };
    let (width, edge) = if marks.selected {
        (layout.shape.line_strong, kit.c.icon_accent)
    } else {
        (layout.shape.line, kit.c.border_base)
    };
    let inside = layout.space.related + layout.space.control;
    // The border belongs to the padding, so that the text stays where it is when it gets wider.
    let mut face = col()
        .w_full()
        .h(geometry(kit).card)
        .px(inside)
        .py(inside)
        .radius(layout.shape.control)
        .fill(kit.c.bg_base)
        .border(width, edge)
        .role("option")
        .label(card.title.clone())
        .description(said.join(", "))
        .focus_selected(marks.selected)
        .child(
            text(effort::name(&card.title))
                .readable(kit)
                .font(kit.ty.ui_medium)
                .color(kit.c.text_base)
                .wrap()
                .max_lines(2)
                .grow(1.0)
                .a11y_hidden(),
        )
        .child(
            col()
                .gap(layout.space.related)
                .a11y_hidden()
                .child(line(facts, kit.c.text_muted))
                .child(last),
        );
    if marks.held {
        face = face.opacity(kit.ext::<Design>().state.disabled_opacity);
    }
    face
}

/// The card that a pointer drags, above the board with its corner at `at`. The place that it came
/// from still names it, so assistive technology does not meet it twice.
pub(super) fn floating(
    kit: &Kit,
    geometry: Geometry,
    messages: &Messages,
    of: &BoardCard,
    at: [f32; 2],
) -> El {
    let edge = measures(kit).shape.line_strong;
    let shadow = &kit.ext::<Design>().level[2].shadow;
    let face = card(kit, messages, of, Marks::default()).border(edge, target_ink(kit));
    let face = kit.elevate(face, shadow);
    let width = geometry.column - 2.0 * geometry.inside;
    el().w(width)
        .h(geometry.card)
        .a11y_hidden()
        .child(face)
        .absolute(at[0], at[1])
}

/// A board that takes no input, for the stories.
#[cfg(feature = "stories")]
pub(in crate::view) fn story_board(kit: &Kit, board: &super::model::Board) -> El {
    let geometry = geometry(kit);
    // Read once: a kit without texts of its own makes them anew at each call.
    let messages = kit.ext::<Messages>();
    let columns = board.columns().iter().enumerate().map(|(number, column)| {
        let count = board.count(number);
        let (said, over) = count_text(&messages, count, column.limit);
        let cards = (0..count).filter_map(|at| {
            let found = board.card_in(number, at)?;
            let marks = Marks {
                selected: number == 0 && at == 0,
                ..Marks::default()
            };
            Some(col().children([slot(kit, false), card(kit, &messages, found, marks)]))
        });
        let list = col()
            .role("listbox")
            .label(format!("{}, {said}", column.title))
            .children(cards.collect::<Vec<_>>());
        let empty = (count == 0).then(|| no_cards(kit, &messages));
        column_box(kit, COLUMN, over, Stand::Idle)
            .child(header(kit, &messages, column, count, (false, None)))
            .child(list)
            .children(empty)
    });
    // A story may be narrower than its columns.
    row()
        .w_full()
        .scroll_x()
        .gap(geometry.between)
        .items_start()
        .children(columns.collect::<Vec<_>>())
}
