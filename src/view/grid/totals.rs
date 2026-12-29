//! The totals that stay below the table.

use rune::{El, TextStyle, row, text};
use rune_kit::Kit;

use super::state::DataGridState;
use super::surface::Format;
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
            value => {
                room.text(format.map_or_else(|| value.to_string(), |format| format(id, value)))
            }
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
    let count = state.plan().count.to_string();
    let title = fill(&messages.grid_totals, &[("count", &count)]);
    let layout = measures(kit);
    let band = row()
        .key(format!("{}/totals", state.key))
        .role("group")
        .label(title.clone())
        .flex_wrap()
        .gap(layout.space.group)
        .padding(layout.space.panel)
        .self_stretch()
        .fill(tokens.total_bg)
        .child(text(title).font(kit.ty.ui).color(tokens.header_text))
        .children(entries);
    Some(band)
}
