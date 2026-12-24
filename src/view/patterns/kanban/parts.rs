//! What a board looks like: a column, its header and a card. Built from a `Kit` and plain values,
//! so that the stories draw the same parts.

use rune::{El, col, el, icon, row, text};
use rune_kit::{Kit, glyphs};

use super::model::{BoardCard, BoardColumn, Geometry};
use crate::view::messages::{Messages, fill};
use crate::view::tokens::{Design, measures};

/// The width of a column, in points.
const COLUMN: f32 = 272.0;

/// The sizes of a board in a kit.
pub(super) fn geometry(kit: &Kit) -> Geometry {
    let layout = measures(kit);
    let (body, small) = (kit.ty.body.line_height, kit.ty.small.line_height);
    Geometry {
        column: COLUMN,
        between: layout.space.related,
        inside: layout.space.panel,
        header: body + small + layout.space.control,
        // Two lines of title and two of facts, so that every card has the same height.
        card: (2.0 * body + 2.0 * small + 2.0 * layout.space.panel).max(layout.target),
        slot: layout.space.related,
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

/// The title of a column above its count.
pub(super) fn header(kit: &Kit, messages: &Messages, column: &BoardColumn, count: usize) -> El {
    let (said, over) = count_text(messages, count, column.limit);
    let ink = if over {
        kit.c.danger.fg
    } else {
        kit.c.text_muted
    };
    let layout = measures(kit);
    let sign = over.then(|| icon(&glyphs::WARNING, layout.icon.small).color(kit.c.danger.icon));
    col()
        .h(geometry(kit).header)
        .w_full()
        .gap(layout.space.control)
        .a11y_hidden()
        .child(
            text(column.title.clone())
                .font(kit.ty.ui_medium)
                .color(kit.c.text_base)
                .truncate(),
        )
        .child(
            row()
                .items_center()
                .gap(layout.space.control)
                .children(sign)
                .child(text(said).font(kit.ty.small).color(ink)),
        )
}

/// The box of a column around its header and list.
pub(super) fn column_box(kit: &Kit, over: bool) -> El {
    let layout = measures(kit);
    let edge = if over {
        kit.c.danger.icon
    } else {
        kit.c.border_base
    };
    col()
        .w(COLUMN)
        .min_w(COLUMN)
        .self_stretch()
        .min_h(0.0)
        .padding(layout.space.panel)
        .radius(layout.shape.panel)
        .fill(kit.c.layer_01)
        .border(layout.shape.line, edge)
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
            .h(layout.shape.line_strong)
            .fill(kit.c.icon_accent),
    )
}

/// What a column says when it has no card.
pub(super) fn no_cards(kit: &Kit, messages: &Messages) -> El {
    text(messages.kanban_no_cards.clone())
        .font(kit.ty.small)
        .color(kit.c.text_muted)
}

/// How a card stands.
#[derive(Clone, Copy, Default)]
pub(super) struct Marks<'a> {
    pub(super) selected: bool,
    pub(super) held: bool,
    pub(super) locked: bool,
    /// The title of the column that an open proposal goes to.
    pub(super) waiting: Option<&'a str>,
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
    ];
    let said: Vec<_> = said
        .into_iter()
        .flatten()
        .filter(|s| !s.is_empty())
        .collect();
    let (last, ink) = state.unwrap_or((labels, kit.c.text_muted));
    let line = |value: String, color| text(value).font(kit.ty.small).color(color).truncate();
    let (width, edge) = if marks.selected {
        (layout.shape.line_strong, kit.c.icon_accent)
    } else {
        (layout.shape.line, kit.c.border_base)
    };
    let mut face = col()
        .w_full()
        .h(geometry(kit).card)
        .padding(layout.space.panel)
        .radius(layout.shape.control)
        .fill(kit.c.bg_base)
        .border(width, edge)
        .role("option")
        .label(card.title.clone())
        .description(said.join(", "))
        .focus_selected(marks.selected)
        .child(
            text(card.title.clone())
                .font(kit.ty.body)
                .color(kit.c.text_base)
                .wrap()
                .max_lines(2)
                .h(2.0 * kit.ty.body.line_height)
                .a11y_hidden(),
        )
        .child(line(facts, kit.c.text_muted).a11y_hidden())
        .child(line(last, ink).a11y_hidden());
    if marks.held {
        face = face.opacity(kit.ext::<Design>().state.disabled_opacity);
    }
    face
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
        column_box(kit, over)
            .child(header(kit, &messages, column, count))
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
