//! The keys of a field that do more than write.

use rune::edit::Mark;
use rune::{Key, KeyEvent, Tx};

use super::act::Link;
use super::field::Field;
use super::state::BlockEditorState;
use crate::model::editor::{BlockId, BlockKind, BlockPlace};
use crate::view::messages::EditorMessages;

/// What a key does; `true` if the field must not see it. `messages` name the blocks of the list.
pub(super) fn pressed<S: 'static>(
    link: &Link<S>,
    messages: &EditorMessages,
    s: &mut S,
    field: Field,
    event: &KeyEvent,
    tx: &mut Tx,
) -> bool {
    let state = (link.state_mut)(s);
    if state
        .fields
        .get(&field)
        .is_none_or(|edit| edit.is_composing())
    {
        return false;
    }
    state.active = Some(field);
    let mods = event.mods;
    if state.choice.is_some() && in_list(link, messages, s, event, tx) {
        return true;
    }
    if mods.cmd {
        return !mods.alt && !mods.logo && chord(link, s, field.block, event, tx);
    }
    if mods.alt && mods.shift && matches!(event.key, Key::Up | Key::Down) {
        let up = event.key == Key::Up;
        link.act_on(s, tx, |document| document.shift(field.block, up));
        return true;
    }
    if mods.alt || mods.ctrl || mods.logo {
        return false;
    }
    match event.key {
        Key::Enter => enter(link, s, field, mods.shift, tx),
        Key::Tab => tab(link, s, field, mods.shift, tx),
        Key::Backspace if at_edge(s, link, field, true) => {
            if field.cell.is_none() {
                link.act(s, tx, |document| document.join_back(field.block));
            }
            true
        }
        Key::Delete if at_edge(s, link, field, false) => {
            if field.cell.is_none() {
                link.act(s, tx, |document| document.join_next(field.block));
            }
            true
        }
        Key::Up | Key::Down if !mods.shift => line(link, s, field, event.key == Key::Up, tx),
        Key::Left | Key::Right if !mods.shift => {
            let back = event.key == Key::Left;
            at_edge(s, link, field, back) && {
                let state = (link.state_mut)(s);
                let place = beside(state, field, back);
                leave(link, s, place, tx)
            }
        }
        _ => false,
    }
}

/// The keys of the open list.
fn in_list<S: 'static>(
    link: &Link<S>,
    messages: &EditorMessages,
    s: &mut S,
    event: &KeyEvent,
    tx: &mut Tx,
) -> bool {
    let state = (link.state)(s);
    let mods = event.mods;
    if mods.cmd || mods.alt || mods.ctrl || mods.logo {
        return false;
    }
    let mut entries = state.entries(messages, link.images, link.mentions);
    let count = entries.len();
    let active = state.choice.map_or(0, |choice| choice.active);
    let next = match event.key {
        Key::Escape => {
            link.close_choice(s, tx);
            return true;
        }
        Key::Down if count > 0 => (active + 1) % count,
        Key::Up if count > 0 => (active + count - 1) % count,
        Key::Enter | Key::Tab if active < count && !mods.shift => {
            let entry = entries.swap_remove(active).entry;
            link.choose(s, entry, tx);
            return true;
        }
        _ => return false,
    };
    if let Some(choice) = &mut (link.state_mut)(s).choice {
        choice.active = next;
    }
    true
}

fn chord<S: 'static>(
    link: &Link<S>,
    s: &mut S,
    block: BlockId,
    event: &KeyEvent,
    tx: &mut Tx,
) -> bool {
    let shift = event.mods.shift;
    match &event.key {
        Key::Command('z' | 'Z') => link.step(s, !shift, tx),
        Key::Command('y' | 'Y') if !shift => link.step(s, false, tx),
        Key::Command('b' | 'B') if !shift => link.mark(s, Mark::Bold, tx),
        Key::Command('i' | 'I') if !shift => link.mark(s, Mark::Italic, tx),
        Key::Command('e' | 'E') if !shift => link.mark(s, Mark::Code, tx),
        Key::Command('x' | 'X') if shift => link.mark(s, Mark::Strike, tx),
        Key::Command('k' | 'K') if !shift => link.open_link(s, tx),
        Key::Command('s' | 'S') if !shift => link.save(s, tx),
        Key::Enter => return link.tick(s, block, tx),
        _ => return false,
    }
    true
}

/// Whether the caret stands at the start (`back`) or end of a field, with nothing selected.
fn at_edge<S>(s: &S, link: &Link<S>, field: Field, back: bool) -> bool {
    let edit = (link.state)(s).fields.get(&field);
    edit.is_some_and(|edit| {
        let edge = if back { 0 } else { edit.text.len() };
        edit.range() == (edge, edge)
    })
}

fn enter<S: 'static>(link: &Link<S>, s: &mut S, field: Field, shift: bool, tx: &mut Tx) -> bool {
    let state = (link.state)(s);
    let (Some(edit), Some(block)) = (state.fields.get(&field), state.document.get(field.block))
    else {
        return false;
    };
    let (from, to) = edit.range();
    let text = &edit.text;
    let below = |link: &Link<S>, s: &mut S, tx: &mut Tx| {
        link.act(s, tx, |document| {
            document.insert_below(field.block, BlockKind::Paragraph)
        });
    };
    match &block.kind {
        BlockKind::Table(table) => {
            let (row, column) = field.cell.unwrap_or_default();
            if row + 1 < table.rows() {
                let next = Field {
                    cell: Some((row + 1, column)),
                    ..field
                };
                let end = state.fields.get(&next).map_or(0, |e| e.text.len());
                return leave(link, s, Some(next.at(end)), tx);
            }
            let next = state.document.neighbour(field.block, false);
            if !leave(link, s, next, tx) {
                below(link, s, tx);
            }
        }
        BlockKind::Image { .. } => below(link, s, tx),
        BlockKind::Code { .. } | BlockKind::Formula => {
            // An empty last line leaves the code.
            let last = from == to && to == text.len() && (text.ends_with('\n') || text.is_empty());
            if last && !shift {
                let end = text.trim_end_matches('\n').len();
                link.act(s, tx, |document| {
                    let words = document.get(field.block)?.text.slice(0..end);
                    document.set_text(field.block, words);
                    document.insert_below(field.block, BlockKind::Paragraph)
                });
                return true;
            }
            let line = text[..from].rfind('\n').map_or(0, |at| at + 1);
            let line = &text[line..from];
            let indent = &line[..line.len() - line.trim_start().len()];
            let words = format!("\n{indent}");
            link.write(s, field, &words, tx);
        }
        BlockKind::Heading(_) => {
            link.act(s, tx, |document| document.split(field.block, from, to));
        }
        _ if shift => link.write(s, field, "\n", tx),
        BlockKind::Paragraph if from == to && to == text.len() && text.starts_with("```") => {
            let language = text[3..].trim().to_owned();
            if language.contains(char::is_whitespace) || language.contains('`') {
                link.act(s, tx, |document| document.split(field.block, from, to));
                return true;
            }
            link.act(s, tx, |document| {
                document.set_text(field.block, "".into());
                document.set_kind(field.block, code_of(language))
            });
        }
        #[cfg(feature = "formulas")]
        BlockKind::Paragraph if from == to && &**text == "$$" => {
            link.act(s, tx, |document| {
                document.set_text(field.block, "".into());
                document.set_kind(field.block, BlockKind::Formula)
            });
        }
        BlockKind::Paragraph if from == to && matches!(&**text, "---" | "***") => {
            link.act(s, tx, |document| {
                document.set_text(field.block, "".into());
                document.set_kind(field.block, BlockKind::Divider)
            });
        }
        _ => {
            link.act(s, tx, |document| document.split(field.block, from, to));
        }
    }
    true
}

/// Tab changes the level of an item and walks through cells. Where it can do neither, it moves the
/// focus on, as everywhere.
fn tab<S: 'static>(link: &Link<S>, s: &mut S, field: Field, back: bool, tx: &mut Tx) -> bool {
    if field.cell.is_none() {
        return link.act_on(s, tx, |document| {
            let item = document.get(field.block)?.kind.is_item();
            item.then(|| document.indent(field.block, back)).flatten()
        });
    }
    let place = next_cell((link.state)(s), field, back);
    leave(link, s, place, tx)
}

/// The end of the next cell in the order of reading, or of the one before.
fn next_cell(state: &BlockEditorState, field: Field, back: bool) -> Option<BlockPlace> {
    let (row, column) = field.cell?;
    let BlockKind::Table(table) = &state.document.get(field.block)?.kind else {
        return None;
    };
    let at = row * table.columns() + column;
    let to = if back { at.checked_sub(1)? } else { at + 1 };
    let cell = (to / table.columns(), to % table.columns());
    let end = table.cell(cell.0, cell.1)?.text().len();
    let next = Field {
        cell: Some(cell),
        ..field
    };
    Some(next.at(end))
}

/// The place before the start of a field, or behind its end.
pub(super) fn beside(state: &BlockEditorState, field: Field, back: bool) -> Option<BlockPlace> {
    if field.cell.is_some()
        && let Some(mut place) = next_cell(state, field, back)
    {
        if !back {
            place.at = 0;
        }
        return Some(place);
    }
    next(state, field.block, back)
}

/// The nearest place above (`back`) or below a block. A divider has no words, but the keys stop at
/// it.
fn next(state: &BlockEditorState, block: BlockId, back: bool) -> Option<BlockPlace> {
    let document = &state.document;
    let at = document.position(block)?;
    let at = if back { at.checked_sub(1)? } else { at + 1 };
    let beside = document.blocks().get(at)?;
    if beside.kind == BlockKind::Divider {
        return Some(BlockPlace::new(beside.id, 0));
    }
    document.neighbour(block, back)
}

/// The field above or below, which a caret in the first or last line goes to.
fn across(state: &BlockEditorState, field: Field, up: bool) -> Option<Field> {
    if let Some((row, column)) = field.cell {
        let row = if up {
            row.checked_sub(1)
        } else {
            Some(row + 1)
        };
        let next = row.map(|row| Field {
            cell: Some((row, column)),
            ..field
        });
        if let Some(next) = next.filter(|next| state.text(*next).is_some()) {
            return Some(next);
        }
    }
    let mut next = Field::of(next(state, field.block, up)?);
    // From above one comes into the first column of a table, and from below too.
    next.cell = next.cell.map(|(row, _)| (row, 0));
    Some(next)
}

/// Up and Down at the edge of a field go on in the next one, at the same distance from the side.
fn line<S: 'static>(link: &Link<S>, s: &mut S, field: Field, up: bool, tx: &mut Tx) -> bool {
    let state = (link.state)(s);
    let key = field.key(&state.key);
    if tx.input_at_visual_edge(&key, up) != Some(true) {
        return false;
    }
    let Some(next) = across(state, field, up) else {
        return false;
    };
    let end = state.fields.get(&next).map_or(0, |edit| edit.text.len());
    let place = next.at(if up { end } else { 0 });
    let x = tx.input_caret(&key).map(|[x, ..]| x);
    let key = next.key(&state.key);
    leave(link, s, Some(place), tx);
    // A divider has no letters to look for.
    let words = (link.state)(s).fields.contains_key(&next);
    if let Some(x) = x.filter(|_| words) {
        let state_mut = link.state_mut;
        tx.text_offset_on_edge_line(key, !up, x, move |s: &mut S, at, _| {
            let state = state_mut(s);
            if let Some(at) = at.filter(|_| state.active == Some(next)) {
                state.put(next.at(at));
            }
        });
    }
    true
}

/// Moves the caret to another field.
pub(super) fn leave<S: 'static>(
    link: &Link<S>,
    s: &mut S,
    place: Option<BlockPlace>,
    tx: &mut Tx,
) -> bool {
    let Some(place) = place else { return false };
    link.close_choice(s, tx);
    (link.state_mut)(s).go(place, tx);
    true
}

/// What a fence with this name begins.
pub(super) fn code_of(language: String) -> BlockKind {
    if cfg!(feature = "formulas") && language.eq_ignore_ascii_case("math") {
        BlockKind::Formula
    } else {
        BlockKind::Code { language }
    }
}
