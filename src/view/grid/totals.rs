//! The totals that stay below the table.

use crate::view::tokens::Readable;
use rune::{El, TextStyle, row, text};
use rune_kit::{Kit, TableStyle};

use super::state::DataGridState;
use super::words::{Format, Words};
use crate::model::base::Id;
use crate::model::base::effort::Room;
use crate::model::grid::{Aggregate, CellValue};
use crate::view::messages::{Messages, fill};
use crate::view::tokens::GridTokens;
use crate::view::tokens::measures;

fn name(messages: &Messages, aggregate: Aggregate) -> &str {
    match aggregate {
        Aggregate::Count => &messages.grid_count,
        Aggregate::Sum => &messages.grid_sum,
        Aggregate::Min => &messages.grid_min,
        Aggregate::Max => &messages.grid_max,
        Aggregate::Mean => &messages.grid_mean,
    }
}

/// The total of each shown column that has an aggregate, in the order of the columns; `None` where
/// there is none, such as for the rows of a provider.
pub(super) fn band(state: &DataGridState, kit: &Kit, format: Option<&Format>) -> Option<El> {
    let messages = kit.ext::<Messages>();
    let tokens = kit.ext::<GridTokens>();
    let words = Words::of(kit);
    let font = TextStyle {
        weight: 600.0,
        ..kit.ty.ui
    };
    let room = Room::new();
    let entry = |id: &Id| {
        let (_, value) = state.plan().totals.iter().find(|(total, _)| total == id)?;
        let spec = state.column_spec(id)?;
        let value = match value {
            CellValue::Missing => messages.grid_missing.clone(),
            value => room.line(words.total(format, id, spec.aggregate, value)),
        };
        let all = fill(
            &messages.grid_total,
            &[
                ("label", &spec.title),
                ("aggregate", name(&messages, spec.aggregate?)),
                ("value", &value),
            ],
        );
        let entry = text(all)
            .readable_by(tokens.total_text)
            .key(format!("{}/total/{}", state.key, id.key_part()))
            .font(font)
            .color(tokens.total_text)
            .single_line();
        Some(entry)
    };
    let views = state.arrangement().iter().filter(|v| v.visible);
    let entries: Vec<El> = views.filter_map(|v| entry(&v.id)).collect();
    if entries.is_empty() {
        return None;
    }
    let count = words.count(state.plan().count);
    let title = fill(&messages.grid_totals, &[("count", &count)]);
    let layout = measures(kit);
    let band = row()
        .key(format!("{}/totals", state.key))
        .role("group")
        .label(title.clone())
        .flex_wrap()
        .gap(layout.space.group)
        .px(TableStyle::from_kit(kit).cell_pad)
        .py(layout.space.related)
        .self_stretch()
        .fill(tokens.total_bg)
        // A line, not a heavy color, parts the totals from the rows.
        .border_sides([layout.shape.line, 0.0, 0.0, 0.0], tokens.line)
        .child(
            text(title)
                .readable(kit)
                .font(kit.ty.ui)
                .color(tokens.header_text),
        )
        .children(entries);
    Some(band)
}
