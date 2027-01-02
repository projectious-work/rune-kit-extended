//! The field of a [`SourceEditor`] as an editor for code: with the numbers of the lines, signs beside
//! those that something is known about, and a place of its own that scrolls.

use std::rc::Rc;

use rune::{El, KeyEvent, ScrollPos, ScrollSpec, Span, TextEdit, TextHighlight, Tx, col, el};
use rune_kit::{CodeEditor, CodeLayoutHandle, GutterMarker, Kit, MarkerTone, glyphs};

use super::{Changed, INPUT, Link, MARKED, SourceEditor};
use crate::model::base::SourceMistake;
use crate::model::base::effort::brief;
use crate::view::messages::SourceMessages;
use crate::view::tokens::{measures, text_roles};

/// How many lines show above one that comes into view.
const ABOVE: f32 = 3.0;

/// A line of which something is known.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::view) struct LineNote {
    /// The line, counted from one.
    pub(in crate::view) line: usize,
    /// Whether it is an error.
    pub(in crate::view) error: bool,
    pub(in crate::view) words: String,
}

type Keys<S> = Rc<dyn Fn(&mut S, &KeyEvent, &mut Tx) -> bool>;

/// What the field has besides the text.
pub(in crate::view) struct Code<S> {
    /// What is known about lines, in their order, each once.
    pub(in crate::view) notes: Vec<LineNote>,
    /// What is wrong in the text now.
    pub(in crate::view) wrong: Option<SourceMistake>,
    /// What the line below says if nothing is.
    pub(in crate::view) fine: String,
    /// The colors of the text.
    pub(in crate::view) paint: fn(&str, &Kit) -> Vec<Span>,
    /// Keys that the host has; they come before those of the field.
    pub(in crate::view) keys: Keys<S>,
    /// After the caret has moved.
    pub(in crate::view) moved: Changed<S>,
}

/// Where the lines are, and which one is to come into view. A copy of a draft has places of its own.
#[derive(Default)]
pub(super) struct Lines {
    layout: CodeLayoutHandle,
    /// How often a line was to come into view, and its first byte until it has.
    asked: u64,
    to: Option<usize>,
}

impl Clone for Lines {
    fn clone(&self) -> Lines {
        Lines {
            layout: CodeLayoutHandle::new(),
            asked: self.asked,
            to: self.to,
        }
    }
}

impl Lines {
    pub(super) fn show(&mut self, byte: usize) {
        self.asked += 1;
        self.to = Some(byte);
    }
}

impl<S: 'static> SourceEditor<'_, S> {
    /// The field as an editor for code. It fills its place.
    pub(in crate::view) fn code(mut self, code: Code<S>) -> Self {
        self.code = Some(code);
        self
    }

    fn scroll_key(&self) -> String {
        format!("{}/lines", self.key)
    }

    pub(super) fn numbered(
        &self,
        code: &Code<S>,
        link: Option<&Link<S>>,
        texts: &SourceMessages,
        kit: &Kit,
    ) -> El {
        let layout = measures(kit);
        let roles = text_roles(kit);
        let lines = self.draft.lines.layout.clone();
        let part = self
            .draft
            .is_slow()
            .then(|| TextEdit::new(brief(self.draft.text().to_owned())));
        let wrong = self.draft.marked(self.wrong()).filter(|_| part.is_none());
        let danger = kit.c.danger.fg;
        let wrong = wrong.map(|at| {
            TextHighlight::new(at, kit.alpha(danger, 2.0 * MARKED)).radius(layout.shape.small)
        });
        let paint = code.paint;
        let colors = kit.clone();
        let marks = code.notes.iter().map(|note| {
            let words = brief(note.words.clone());
            let (glyph, tone) = if note.error {
                (&glyphs::CIRCLE_X, MarkerTone::Danger)
            } else {
                (&glyphs::WARNING, MarkerTone::Warning)
            };
            GutterMarker::new(note.line.to_string(), note.line.saturating_sub(1), glyph)
                .tone(tone)
                .label(words.clone())
                .help(words)
        });
        let mut field = CodeEditor::new(part.as_ref().unwrap_or(&self.draft.edit))
            .key(self.field_key())
            .label(self.label.clone())
            .style(roles.style(roles.code))
            .plain()
            .wrap(true)
            .line_numbers(true)
            .highlight_active_line(true)
            .internal_scroll(false)
            .indent_with_tab(false)
            .highlight_spans(move |text| paint(text, &colors))
            .highlight_key(format!("{:?}", kit.c.text_accent))
            .text_highlights(wrong)
            .gutter_marker_lanes(1)
            .markers(marks)
            .layout_handle(&lines);
        if let Some(mistake) = self.mistake(texts) {
            field = field.description(mistake);
        }
        // Without a host there is nobody who could take a press, as in a story.
        let hosted = link.is_some();
        let link = link.filter(|_| !self.draft.is_slow());
        field = match link {
            Some(link) => wired(field, code, link),
            None => field.read_only(true),
        };
        let focus = self.field_key();
        let below = el().grow(1.0).self_stretch().a11y_hidden();
        let below = if hosted {
            below.on_press(move |_: &mut S, tx: &mut Tx| tx.focus_in(focus.clone(), INPUT, false))
        } else {
            below
        };
        col()
            .key(self.scroll_key())
            .grow(1.0)
            .min_h(0.0)
            .self_stretch()
            .radius(layout.shape.control)
            .border(layout.shape.line, kit.c.border_base)
            .fill(kit.c.bg_base)
            .padding(layout.shape.line)
            .scroll(ScrollSpec::default())
            .on_scroll_offset(move |at: ScrollPos| lines.set_scroll_offset(at.offset))
            .child(
                col()
                    .w_full()
                    .grow(1.0)
                    .child(field.build(kit))
                    .child(below),
            )
            .children(link.and_then(|link| self.arrives(link, roles.style(roles.code).line_px())))
    }

    /// Brings the line into view that was asked for, once the field is laid out.
    fn arrives(&self, link: &Link<S>, high: f32) -> Option<El> {
        let lines = &self.draft.lines;
        lines.to?;
        let (link, scroll, asked) = (link.clone(), self.scroll_key(), lines.asked);
        let goes = move |s: &mut S, tx: &mut Tx| {
            let Some(draft) = (link.draft)(s) else {
                return;
            };
            let Some(to) = draft.lines.to.take() else {
                return;
            };
            if let Some(y) = draft.lines.layout.y_for_byte(to) {
                tx.scroll_to_instant(scroll.clone(), 0.0, (y - ABOVE * high).max(0.0));
            }
            link.focus(tx, tx.by_keys());
        };
        Some(
            el().key(format!("{}/goes/{asked}", self.key))
                .absolute(0.0, 0.0)
                .on_mount(goes),
        )
    }
}

fn wired<S: 'static>(field: CodeEditor, code: &Code<S>, link: &Link<S>) -> CodeEditor {
    let [edits, types, presses, marks] = std::array::from_fn(|_| link.clone());
    let (keys, moved) = (Rc::clone(&code.keys), Rc::clone(&code.moved));
    field
        .on_edit_opt(move |s: &mut S| (edits.draft)(s).map(|draft| &mut draft.edit))
        .on_change(move |s: &mut S, tx| types.typed(s, tx))
        .on_input_selection(move |s: &mut S, tx| moved(s, tx))
        .on_key(move |s: &mut S, event, tx| keys(s, event, tx) || presses.key(s, event, tx))
        .on_marker_press(move |s: &mut S, event, _| {
            if let Some(draft) = (marks.draft)(s) {
                draft.go_to_line(event.line + 1);
            }
        })
}
