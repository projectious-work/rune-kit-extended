//! The source of the document: a code editor of Rune Kit with the keys of Markdown.

use rune::{Color, El, Key, KeyEvent, ScrollSpec, Span, Tx, col, el};
use rune_kit::{CodeEditor, Kit};

use super::places::highlights;
use super::state::MarkdownEditorState;
use super::view::{Link, MarkdownEditorEvent};
use crate::model::editor::{
    MarkdownFormat, SourceSign, apply_format, continue_line, indent_lines, source_signs,
};
use crate::view::messages::EditorMessages;
use crate::view::tokens::{EditorTokens, measures};

/// The key of the field.
pub(super) fn key(state: &MarkdownEditorState) -> String {
    format!("{}/source", state.key)
}

/// The field with the source, which scrolls in the size that its place has.
pub(super) fn pane<S: 'static>(link: &Link<S>, state: &MarkdownEditorState, kit: &Kit) -> El {
    let messages = kit.ext::<EditorMessages>();
    let tokens = kit.ext::<EditorTokens>().into_owned();
    // A theme with other colors must not get the spans of the last one.
    let colors = format!("{tokens:?}");
    let paint = move |text: &str| {
        let span = |mark: &crate::model::editor::SourceMark| {
            let span = Span::new(mark.range.start, mark.range.end);
            match mark.sign {
                SourceSign::Heading => span.bold().color(tokens.source_heading),
                SourceSign::Marker => span.color(tokens.source_marker),
                SourceSign::Code => span.color(tokens.source_code),
            }
        };
        source_signs(text).iter().map(span).collect()
    };
    let mut marks = highlights(&state.marks, None, &state.key, kit, Clone::clone);
    marks.extend(state.carets(kit));
    let mut field = CodeEditor::new(&state.edit)
        .key(key(state))
        .label(messages.source.clone())
        .placeholder(messages.placeholder.clone())
        .plain()
        .wrap(true)
        .line_numbers(true)
        .highlight_active_line(false)
        .highlight_matching_brackets(false)
        .internal_scroll(false)
        .handle_enter(false)
        .auto_indent(false)
        .auto_close_pairs(false)
        .indent_with_tab(false)
        .highlight_spans(paint)
        .highlight_key(colors)
        .text_highlights(marks);
    if link.emit.is_some() {
        field = wired(field, link);
    } else {
        field = field.read_only(true);
    }
    // The numbers stand on the ground of the text, without a strip that ends with it.
    let mut own = kit.clone();
    own.c.layer_01 = kit.c.bg_base;
    own.c.border_muted = Color::TRANSPARENT;
    // The empty place below the last line belongs to the text.
    let focus = key(state);
    let below = link.press(move |_, tx| tx.focus(focus.clone(), false));
    let below = el().grow(1.0).self_stretch().a11y_hidden().on_press(below);
    col()
        .key(format!("{}/source-scroll", state.key))
        .grow(1.0)
        .w(0.0)
        .min_w(0.0)
        .min_h(0.0)
        .self_stretch()
        .fill(kit.c.bg_base)
        .scroll(ScrollSpec::default())
        .child(
            col()
                .w_full()
                .grow(1.0)
                .padding(measures(kit).space.group)
                .child(field.build(&own))
                .child(below),
        )
}

fn wired<S: 'static>(field: CodeEditor, link: &Link<S>) -> CodeEditor {
    let state_mut = link.state_mut;
    let [typed, moved, keys, left] = std::array::from_fn(|_| link.clone());
    field
        .on_edit(move |s: &mut S| &mut state_mut(s).edit)
        .on_change(move |s: &mut S, tx| {
            let state = (typed.state_mut)(s);
            if state.typed() {
                state.moved(tx);
                typed.emit(s, MarkdownEditorEvent::Changed, tx);
            }
        })
        .on_input_selection(move |s: &mut S, tx| moved.moved(s, tx))
        .on_focus_change(move |s: &mut S, _, tx| {
            if (left.state)(s).shared.is_some() {
                left.emit(s, MarkdownEditorEvent::Moved, tx);
            }
        })
        .on_key(move |s: &mut S, event, tx| pressed(&keys, s, event, tx))
}

/// The keys that the editor has besides those of every field; `true` for one of them.
fn pressed<S: 'static>(link: &Link<S>, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
    let mods = event.mods;
    let format = |format| {
        move |state: &MarkdownEditorState| apply_format(state.text(), state.selection(), format)
    };
    if mods.alt || mods.logo {
        return false;
    }
    if mods.cmd {
        let chosen = match (&event.key, mods.shift) {
            (Key::Command('b' | 'B'), false) => MarkdownFormat::Bold,
            (Key::Command('i' | 'I'), false) => MarkdownFormat::Italic,
            (Key::Command('e' | 'E'), false) => MarkdownFormat::Code,
            (Key::Command('x' | 'X'), true) => MarkdownFormat::Strikethrough,
            (Key::Command('k' | 'K'), false) => {
                super::link::open((link.state_mut)(s), tx);
                return true;
            }
            (Key::Command('s' | 'S'), false) => {
                link.save(s, tx);
                return true;
            }
            // The steps of a shared text are not those of the field.
            (Key::Command('z' | 'Z'), again) if (link.state)(s).shared.is_some() => {
                link.step(s, !again, tx);
                return true;
            }
            (Key::Command('y' | 'Y'), false) if (link.state)(s).shared.is_some() => {
                link.step(s, false, tx);
                return true;
            }
            _ => return false,
        };
        link.act(s, tx, format(chosen));
        return true;
    }
    if mods.ctrl || (link.state)(s).edit.is_composing() {
        return false;
    }
    match event.key {
        Key::Enter if !mods.shift => link.act(s, tx, |state| {
            continue_line(state.text(), state.selection())
        }),
        // Without a list in the selection the key moves the focus on, as everywhere.
        Key::Tab => link.act(s, tx, |state| {
            indent_lines(state.text(), state.selection(), mods.shift)
        }),
        _ => false,
    }
}
