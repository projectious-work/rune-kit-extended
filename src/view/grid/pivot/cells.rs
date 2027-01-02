//! The words of a pivot and the boxes of its table.

use crate::view::tokens::Readable;
use rune::{El, TextStyle, col, el, icon, row, text};
use rune_kit::{Kit, glyphs};

use super::super::words::{Format, Words};
use crate::model::base::Id;
use crate::model::base::effort::Room;
use crate::model::grid::{CellValue, PivotAggregate, PivotWords};
use crate::view::messages::{Messages, fill};
use crate::view::tokens::{GridTokens, caption, measures};

/// The name of an aggregate.
pub(super) fn summary(messages: &Messages, aggregate: PivotAggregate) -> &str {
    match aggregate {
        PivotAggregate::Count => &messages.grid_count,
        PivotAggregate::Sum => &messages.grid_sum,
        PivotAggregate::Min => &messages.grid_min,
        PivotAggregate::Max => &messages.grid_max,
        PivotAggregate::Mean => &messages.grid_mean,
        PivotAggregate::Distinct => &messages.pivot_distinct,
    }
}

/// The words with a large first letter, where they stand alone.
pub(super) fn capital(words: &str) -> String {
    let mut letters = words.chars();
    let first = letters.next();
    first.map_or_else(String::new, |c| c.to_uppercase().chain(letters).collect())
}

/// The title of a measure, such as "Amount, sum".
pub(super) fn measure_title(messages: &Messages, label: &str, aggregate: PivotAggregate) -> String {
    let values = [
        ("label", label),
        ("aggregate", summary(messages, aggregate)),
    ];
    fill(&messages.pivot_measure, &values)
}

/// The text of a member of a field.
pub(super) fn member(
    messages: &Messages,
    (words, format): (&Words, Option<&Format>),
    column: &Id,
    value: &CellValue,
) -> String {
    match value {
        CellValue::Missing => messages.grid_missing.clone(),
        value => words.of_column(format, column, value),
    }
}

/// The text of a value of a measure. A count is no value of its column, so the host does not write
/// it; a mean is shown with at most two decimals.
pub(super) fn amount(
    (words, format): (&Words, Option<&Format>),
    column: &Id,
    aggregate: PivotAggregate,
    value: &CellValue,
) -> String {
    let counted = matches!(aggregate, PivotAggregate::Count | PivotAggregate::Distinct);
    match (format, value) {
        (_, CellValue::Missing) => String::new(),
        (Some(_), value) if !counted => words.of_column(format, column, value),
        (_, CellValue::Float(mean)) if aggregate == PivotAggregate::Mean => {
            let text = format!("{:.2}", mean.get());
            words.amount(text.trim_end_matches('0').trim_end_matches('.'))
        }
        // The smallest and the largest value can be a year.
        (_, value) if matches!(aggregate, PivotAggregate::Min | PivotAggregate::Max) => {
            words.value(value)
        }
        (_, value) => words.sum(value),
    }
}

/// The words of the copied text.
pub(super) fn words(messages: &Messages, measures: Vec<String>) -> PivotWords {
    PivotWords {
        total: messages.pivot_total.clone(),
        missing: messages.grid_missing.clone(),
        measures,
    }
}

/// How the sizes of a table come from the design layer.
#[derive(Clone, Copy)]
pub(super) struct Sizes {
    /// Height of a line.
    pub(super) line: f32,
    /// Height of the lowest line of headers, with the measures and their functions.
    pub(super) title: f32,
    /// Width of a column of values.
    pub(super) value: f32,
    /// Width of a column of row headers.
    pub(super) side: f32,
    /// How far a level stands in where all share one column.
    pub(super) indent: f32,
    /// Below this width of the view the levels share one column; 0 where they never do.
    pub(super) shared_below: f32,
}

pub(super) fn sizes(kit: &Kit) -> Sizes {
    let (size, space) = (measures(kit).size, measures(kit).space);
    // Wide enough for a number of ten digits or a short name.
    let across = size.touch * 3.0;
    let line = kit.text_size(size.row);
    Sizes {
        line,
        // The name and the function below it, which is smaller.
        title: line * 1.5,
        value: kit.text_size(across),
        side: kit.text_size(across),
        indent: space.group,
        shared_below: 0.0,
    }
}

/// What a box of the table is.
#[derive(Clone, Copy, Default)]
pub(super) struct Look {
    pub(super) header: bool,
    pub(super) total: bool,
    pub(super) current: bool,
    pub(super) end: bool,
}

/// A box of the table at its place, with its words, which the name of the box says already.
pub(super) fn boxed(
    kit: &Kit,
    room: &Room,
    words: String,
    look: Look,
    at: [f32; 4],
    chevron: Option<bool>,
) -> El {
    let layout = measures(kit);
    let tokens = kit.ext::<GridTokens>();
    let font = TextStyle {
        weight: if look.header || look.total {
            600.0
        } else {
            kit.ty.ui.weight
        },
        ..kit.ty.ui
    };
    let color = if look.header {
        tokens.header_text
    } else {
        tokens.total_text
    };
    let fill = match (look.total, look.header) {
        (true, _) => tokens.total_bg,
        (false, true) => tokens.header_bg,
        (false, false) => kit.c.bg_base,
    };
    let label = text(room.line(words))
        .readable_by(color)
        .font(font)
        .color(color)
        .single_line()
        .truncate()
        .min_w(0.0)
        .shrink()
        .a11y_hidden();
    let mut content = row()
        .items_center()
        .gap(layout.space.hairline)
        .px(layout.space.control)
        .w(at[2])
        .h(at[3]);
    if let Some(shut) = chevron {
        let glyph = if shut {
            &glyphs::CHEVRON_RIGHT
        } else {
            &glyphs::CHEVRON_DOWN
        };
        content = content.child(icon(glyph, layout.icon.small).color(color));
    }
    if look.end {
        content = content.child(el().grow(1.0));
    }
    let cell = content
        .child(label)
        .focusable(false)
        .fill(fill)
        .absolute(at[0], at[1]);
    if look.current {
        cell.border(layout.shape.line_strong, tokens.focus)
    } else {
        // Each cell draws two of its edges, so that no line is drawn twice.
        let line = layout.shape.line;
        cell.border_sides([0.0, line, line, 0.0], tokens.line)
    }
}

/// The header of a measure with the element key `key`: its name, and small below it the function.
pub(super) fn measure_box(
    kit: &Kit,
    room: &Room,
    key: &str,
    (label, function): (String, String),
    at: [f32; 4],
) -> El {
    let layout = measures(kit);
    let tokens = kit.ext::<GridTokens>();
    let name = TextStyle {
        weight: 600.0,
        ..kit.ty.ui
    };
    let line = |part: &str, words: String, font: TextStyle| {
        text(room.line(words))
            .readable_by(tokens.header_text)
            .key(format!("{key}/{part}"))
            .font(font)
            .color(tokens.header_text)
            .single_line()
            .truncate()
            .max_w((at[2] - 2.0 * layout.space.control).max(0.0))
            .a11y_hidden()
    };
    let edge = layout.shape.line;
    col()
        .key(key.to_owned())
        .items_end()
        .justify_center()
        .px(layout.space.control)
        .w(at[2])
        .h(at[3])
        .child(line("name", label, name))
        .child(line("function", function, caption(kit)))
        .focusable(false)
        .fill(tokens.header_bg)
        .absolute(at[0], at[1])
        .border_sides([0.0, edge, edge, 0.0], tokens.line)
}
