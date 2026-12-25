//! What a key asks for, from the state alone (`PVT-023`, `PVT-024`).

use rune::{Key, KeyEvent};

use super::state::{PivotState, Spot};
use crate::model::grid::PivotAxis;

/// What the view has to do for a key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Ask {
    /// Move the cursor there.
    Move(Spot),
    /// Fold or open this member.
    Fold(PivotAxis, usize, bool),
    /// Give the rows behind the place of the cursor.
    Drill,
    /// Copy the shown pivot.
    Copy,
}

/// The lines that a page moves over, of those that the viewport holds.
fn page(state: &PivotState, row: f32) -> usize {
    let held = (state.viewport[1] / row.max(1.0)).floor();
    // The headers take room too; one line stays in view.
    let head = state.pivot().fields(PivotAxis::Columns).len() + 2;
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a count of lines on screen"
    )]
    #[expect(clippy::cast_sign_loss, reason = "a height is not negative")]
    let held = held as usize;
    held.saturating_sub(head).max(1)
}

fn levels(state: &PivotState) -> usize {
    state.pivot().fields(PivotAxis::Columns).len()
}

/// The next place to the left or right of a column header at its level.
fn beside(state: &PivotState, level: usize, line: usize, right: bool) -> Spot {
    let (start, end) = state.header(level, line).unwrap_or((line, line + 1));
    let mut at = if right {
        Some(end)
    } else {
        start.checked_sub(1)
    };
    // Lines of an outer member have no header at this level.
    while let Some(next) = at.filter(|&at| at < state.across.nodes.len()) {
        if let Some((start, _)) = state.header(level, next) {
            return Spot::Column { level, line: start };
        }
        at = if right {
            next.checked_add(1)
        } else {
            next.checked_sub(1)
        };
    }
    Spot::Column { level, line: start }
}

fn up(state: &PivotState, spot: Spot) -> Spot {
    // The nearest level above `below` that has a header over the line.
    let header = |below: usize, line: usize| {
        let level = (0..below)
            .rev()
            .find(|&l| state.header(l, line).is_some())?;
        let start = state.header(level, line)?.0;
        Some(Spot::Column { level, line: start })
    };
    match spot {
        Spot::Value { line: 0, column } => {
            let across = column.checked_div(state.pivot().measures()).unwrap_or(0);
            header(levels(state), across).unwrap_or(spot)
        }
        Spot::Value { line, column } => Spot::Value {
            line: line - 1,
            column,
        },
        Spot::Row { line } => Spot::Row {
            line: line.saturating_sub(1),
        },
        Spot::Column { level, line } => header(level, line).unwrap_or(spot),
    }
}

fn down(state: &PivotState, spot: Spot) -> Spot {
    match spot {
        Spot::Value { line, column } => Spot::Value {
            line: line + 1,
            column,
        },
        Spot::Row { line } => Spot::Row { line: line + 1 },
        Spot::Column { level, line } => {
            let next = (level + 1..levels(state)).find(|&l| state.header(l, line).is_some());
            next.map_or(
                Spot::Value {
                    line: 0,
                    column: line * state.pivot().measures(),
                },
                |level| Spot::Column { level, line },
            )
        }
    }
}

/// Left and Right.
fn sideways(state: &PivotState, spot: Spot, right: bool) -> Option<Ask> {
    let to = match spot {
        Spot::Value { line, column: 0 } if !right => Spot::Row { line },
        Spot::Value { line, column } => Spot::Value {
            line,
            column: if right { column + 1 } else { column - 1 },
        },
        Spot::Column { level, line } => beside(state, level, line, right),
        Spot::Row { line } => {
            let (axis, node) = state.member(spot)?;
            match (state.folding(axis, node), right) {
                (Some(false), false) => return Some(Ask::Fold(axis, node, true)),
                (Some(true), true) => return Some(Ask::Fold(axis, node, false)),
                (_, true) => Spot::Value { line, column: 0 },
                (_, false) => {
                    let parent = state.pivot().node(axis, node)?.parent.filter(|&p| p != 0)?;
                    let line = state.rows.nodes.iter().position(|&n| n == parent)?;
                    Spot::Row { line }
                }
            }
        }
    };
    Some(Ask::Move(to))
}

/// Home and End, within the line or, with Ctrl or Cmd, to a corner.
fn end(state: &PivotState, spot: Spot, last: bool, corner: bool) -> Spot {
    let column = if last {
        state.value_columns().saturating_sub(1)
    } else {
        0
    };
    let lines = state.rows.nodes.len().saturating_sub(1);
    match spot {
        _ if corner => Spot::Value {
            line: if last { lines } else { 0 },
            column,
        },
        Spot::Value { line, .. } | Spot::Row { line } => Spot::Value { line, column },
        Spot::Column { level, .. } => {
            let across = if last {
                state.across.nodes.len().saturating_sub(1)
            } else {
                0
            };
            if state.header(level, across).is_some() {
                Spot::Column {
                    level,
                    line: across,
                }
            } else {
                beside(state, level, across, !last)
            }
        }
    }
}

/// What the key asks for; `None` for a key that the pivot leaves alone. `row` is the height of a
/// line.
pub(super) fn ask(state: &PivotState, event: &KeyEvent, row: f32) -> Option<Ask> {
    let spot = state.cursor;
    if event.is_command('c') {
        return Some(Ask::Copy);
    }
    let command = event.mods.cmd || event.mods.ctrl;
    if event.mods.alt || (command && !matches!(event.key, Key::Home | Key::End)) {
        return None;
    }
    let by = |count: usize, forward: bool| match spot {
        Spot::Value { line, column } => Spot::Value {
            line: if forward {
                line + count
            } else {
                line.saturating_sub(count)
            },
            column,
        },
        Spot::Row { line } => Spot::Row {
            line: if forward {
                line + count
            } else {
                line.saturating_sub(count)
            },
        },
        Spot::Column { .. } => spot,
    };
    let fold_or_drill = |drill: bool| {
        let member = state.member(spot);
        let folding =
            member.and_then(|(axis, node)| Some((axis, node, state.folding(axis, node)?)));
        match folding {
            Some((axis, node, shut)) => Some(Ask::Fold(axis, node, !shut)),
            None => drill.then_some(Ask::Drill),
        }
    };
    let to = match &event.key {
        Key::Up => up(state, spot),
        Key::Down => down(state, spot),
        Key::Left => return sideways(state, spot, false),
        Key::Right => return sideways(state, spot, true),
        Key::Home => end(state, spot, false, command),
        Key::End => end(state, spot, true, command),
        Key::PageUp => by(page(state, row), false),
        Key::PageDown => by(page(state, row), true),
        Key::Enter => return fold_or_drill(true),
        Key::Text(text) if text == " " => return fold_or_drill(false),
        _ => return None,
    };
    Some(Ask::Move(to))
}
