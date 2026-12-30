//! Formulas in the block editor (`formula-input`): one in a sentence stands between dollar signs,
//! one of its own is a block.

use std::ops::Range;

use rune::{El, Tx};

use super::super::formula::{self, FormulaBox, Writing};
use super::super::{icons, tools::tool};
use super::act::{Link, replace};
use super::field::{Field, text_of};
use super::state::BlockEditorState;
use super::tools::Bar;
use crate::model::editor::{BlockDocument, BlockKind, BlockPlace, RichText};
use crate::model::math::{MathPart, MathStyle, math_parts};
use crate::view::messages::MathInputMessages;

fn is_own(state: &BlockEditorState, field: Field) -> bool {
    let block = state.document.get(field.block);
    field.cell.is_none() && block.is_some_and(|block| block.kind == BlockKind::Formula)
}

/// Whether a formula can stand where the caret is.
fn takes(state: &BlockEditorState) -> bool {
    state.active.is_some_and(|field| {
        let edit = state.fields.get(&field);
        // Dollar signs in code are dollar signs.
        let words =
            |edit: &rune::TextEdit| edit.is_rich() && !edit.has_mark(&rune::edit::Mark::Code);
        is_own(state, field) || edit.is_some_and(words)
    })
}

/// The button for a formula, which opens the box to write it.
pub(super) fn button<S: 'static>(bar: &Bar<'_, S>, layer: &mut Vec<El>) -> El {
    let (link, state, kit) = (bar.link, bar.state, bar.kit);
    let texts = kit.ext::<MathInputMessages>();
    let own = link.clone();
    let press = link.press(move |s, tx| open((own.state_mut)(s), tx));
    let on = [None, Some(link.still || takes(state))];
    let key = bar.key("tools/formula");
    let trigger = tool(kit, key, &icons::FORMULA, &texts.formula, on, press);
    if link.still {
        return trigger;
    }
    let (state_mut, own) = (link.state_mut, link.clone());
    FormulaBox {
        editor: &state.key,
        writing: state.formula.as_ref(),
        of: formula::finder(move |s: &mut S| &mut state_mut(s).formula),
        insert: move |s: &mut S, tx: &mut Tx| insert(&own, s, tx),
        back: state.active.map(|field| field.key(&state.key)),
    }
    .build(kit, trigger, layer)
}

/// Opens the box for the formula at the caret, the selected words, or a new one.
fn open(state: &mut BlockEditorState, tx: &mut Tx) {
    if !takes(state) {
        return;
    }
    let field = state.active;
    let Some((field, edit)) = field.and_then(|field| Some((field, state.fields.get(&field)?)))
    else {
        return;
    };
    let (text, (from, to)) = (edit.text.as_str(), edit.range());
    let writing = if is_own(state, field) {
        Writing::again(MathStyle::Display, text, 0..text.len(), text)
    } else if let Some((range, tex, style)) = at(&text_of(edit), &(from..to)) {
        Writing::again(style, &tex, range.clone(), &text[range])
    } else {
        let alone = text.trim().is_empty() && field.cell.is_none();
        let style = if alone {
            MathStyle::Display
        } else {
            MathStyle::Text
        };
        Writing::fresh(style, from..to, &text[from..to])
    };
    state.menu = None;
    state.formula = Some(writing);
    // A text that still says that it has the focus would take it back.
    for edit in state.fields.values_mut() {
        edit.focused = false;
    }
    tx.focus(formula::field(&state.key), false);
}

/// The formula around the selection: its place, its text and how it stands.
fn at(text: &RichText, selection: &Range<usize>) -> Option<(Range<usize>, String, MathStyle)> {
    let mut all = text.formulas().into_iter();
    let range = all.find(|f| f.start <= selection.start && selection.end <= f.end)?;
    let source = &text.text()[range.clone()];
    match math_parts(source)[..] {
        [MathPart::Formula { tex, style, .. }] => Some((range, tex.trim().to_owned(), style)),
        _ => None,
    }
}

/// Puts the formula in the document and closes the box.
fn insert<S: 'static>(link: &Link<S>, s: &mut S, tx: &mut Tx) {
    let state = (link.state_mut)(s);
    let written = state.formula.as_ref().and_then(Writing::tex);
    let Some((tex, style)) = written else {
        return;
    };
    let old = state.formula.take().and_then(|writing| writing.old);
    let Some(field) = state.active else {
        // Someone else took the block away; what was written here stays.
        let last = state.document.blocks().last().map(|block| block.id);
        if let Some(block) = last {
            link.act(s, tx, |document| {
                below(document, Field { block, cell: None }, &tex)
            });
        }
        return;
    };
    let whole = is_own(state, field);
    let Some(edit) = state.fields.get(&field) else {
        return;
    };
    // The host may have changed the document since the box opened.
    let there = |(range, words): &(Range<usize>, String)| {
        edit.text.get(range.clone()) == Some(words.as_str())
    };
    let caret = edit.range().1;
    let same = old.as_ref().is_some_and(|(_, words)| *words == edit.text);
    let range = old.filter(there).map_or(caret..caret, |(range, _)| range);
    let done = link.act(s, tx, |document| {
        if whole && !same {
            return below(document, field, &tex);
        }
        write(document, field, &range, whole, &tex, style)
    });
    if !done && let Some(place) = (link.state)(s).place() {
        // Nothing changed; the caret goes back to where it was.
        (link.state_mut)(s).go(place, tx);
    }
}

/// Writes a formula in place of a part of a field; `whole` if the field is that of a formula.
fn write(
    document: &mut BlockDocument,
    field: Field,
    range: &Range<usize>,
    whole: bool,
    tex: &str,
    style: MathStyle,
) -> Option<BlockPlace> {
    let line = formula::in_line(tex).filter(|_| style == MathStyle::Text);
    if whole {
        if let Some(line) = line {
            document.set_kind(field.block, BlockKind::Paragraph)?;
            document.set_text(field.block, line.as_str().into());
            return Some(field.at(line.len()));
        }
        document.set_text(field.block, tex.into());
        return Some(field.at(tex.len()));
    }
    if let Some(line) = line {
        let block = document.get(field.block)?;
        let words = match (&block.kind, field.cell) {
            (BlockKind::Table(table), Some((row, column))) => table.cell(row, column)?,
            _ => &block.text,
        };
        let (before, after) = formula::gaps(words.text(), range);
        let line = RichText::new(format!("{before}{line}"));
        return replace(document, field, range, &line, after);
    }
    if field.cell.is_none() {
        let new = BlockDocument::new([(BlockKind::Formula, 0, RichText::new(tex))]);
        return document.paste(field.block, range.start, range.end, &new);
    }
    // A cell holds one line, so the formula stands below the table.
    below(document, field, tex)
}

/// Writes a formula of its own below the block of a field, which stays as it is.
fn below(document: &mut BlockDocument, field: Field, tex: &str) -> Option<BlockPlace> {
    let place = document.insert_below(field.block, BlockKind::Formula)?;
    document.set_text(place.block, tex.into());
    Some(BlockPlace::new(place.block, tex.len()))
}
