//! A table whose cells are fields.

use rune::{Align, El, col, el, row};

use super::field::Field;
use super::rows::{Face, Rows};
use super::state::BlockEditorState;
use crate::model::editor::{BlockId, BlockTable, CellAlign};
use crate::view::messages::{EditorMessages, fill};
use crate::view::patterns::columns::{self, Edge};
use crate::view::tokens::{measures, text_roles};

/// The least width of a column, in rows. A table with more columns than fit scrolls.
const COLUMN: f32 = 3.0;

pub(super) fn table<S: 'static>(
    rows: &Rows<S>,
    state: &BlockEditorState,
    field: Field,
    cells: &BlockTable,
    room: f32,
) -> El {
    let kit = &rows.kit;
    let layout = measures(kit);
    let messages = kit.ext::<EditorMessages>();
    let roles = text_roles(kit);
    let line = kit.c.border_base;
    #[allow(clippy::cast_precision_loss, reason = "a table has few columns")]
    let even = room / cells.columns().max(1) as f32;
    let even = vec![even.max(layout.size.row * COLUMN); cells.columns()];
    let widths = state.tables.get(&field.block);
    let kept = widths.and_then(|widths| widths.kept(even.len()));
    let lines = (0..cells.rows()).map(|at| {
        let cell = |column: usize| {
            let mut style = roles.style(roles.body);
            if at == 0 {
                style.weight = kit.ty.ui_medium.weight;
            }
            let name = [
                ("row", (at + 1).to_string()),
                ("column", (column + 1).to_string()),
            ];
            let name = name.each_ref().map(|(key, value)| (*key, value.as_str()));
            let face = Face {
                style,
                name: fill(&messages.cell, &name),
                empty: String::new(),
                align: match cells.align(column) {
                    CellAlign::Center => Align::Center,
                    CellAlign::End => Align::End,
                    _ => Align::Start,
                },
            };
            let place = Field {
                cell: Some((at, column)),
                ..field
            };
            let wide = kept.map_or(even[column], |kept| kept[column]);
            let room = (wide - 2.0 * layout.space.group).max(1.0);
            let cell = col()
                .key(format!("column/{column}"))
                .role("cell")
                .self_stretch()
                .px(layout.space.group)
                .py(layout.space.related)
                .child(rows.field(state, place, face, room));
            let cell = match kept {
                Some(_) => cell.w(wide),
                None => cell.grow(1.0).w(0.0).min_w(layout.size.row * COLUMN),
            };
            if at == 0 && !rows.link.still {
                let wide = widths.map_or(wide, |widths| widths.now(column, wide));
                edged(rows, state, cell, (field.block, column), wide, &even)
            } else {
                cell
            }
        };
        let out = row()
            .role("row")
            .self_stretch()
            .children((0..cells.columns()).map(cell));
        if at == 0 {
            return col()
                .self_stretch()
                .child(out.fill(kit.c.layer_01).radius(layout.shape.control));
        }
        let rule = el().self_stretch().h(layout.shape.line).fill(line);
        col().self_stretch().child(rule).child(out)
    });
    let lines = col().w_full().children(lines);
    let lines = match kept {
        Some(kept) => lines.min_w(kept.iter().sum()),
        None => lines,
    };
    col().child(
        col()
            .key(format!("{}/table/{}", state.key, field.block.0))
            .role("table")
            .label(messages.table.clone())
            .self_stretch()
            .radius(layout.shape.control)
            .border(layout.shape.line, line)
            // The head stays inside the border.
            .padding(layout.shape.line)
            .scroll_x()
            .child(lines),
    )
}

/// A cell of the first row with the edge at its end, which changes the width of its column.
fn edged<S: 'static>(
    rows: &Rows<S>,
    state: &BlockEditorState,
    cell: El,
    (block, column): (BlockId, usize),
    width: f32,
    even: &[f32],
) -> El {
    let kit = &rows.kit;
    let edge = Edge {
        key: format!("{}/table/{}/edge/{column}", state.key, block.0),
        label: &(column + 1).to_string(),
        width,
        range: [measures(kit).size.row * COLUMN, columns::COLUMN[1]],
        ink: kit.c.border_base,
    };
    let (state_mut, count, even) = (rows.link.state_mut, even.len(), even.to_vec());
    let edge = edge.build(kit, move |s: &mut S, what, _| {
        let tables = &mut state_mut(s).tables;
        tables.entry(block).or_default().change(column, what, &even);
    });
    cell.child(edge)
        .on_layout_tx(move |s: &mut S, [_, _, width, _], tx| {
            let tables = &mut state_mut(s).tables;
            if !tables.entry(block).or_default().lay(column, count, width) {
                tx.live_only();
            }
        })
}
