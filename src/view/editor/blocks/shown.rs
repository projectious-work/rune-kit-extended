//! The formulas of fields that are not written in: they are set, and the field with their source
//! lies unseen above them, so that a press, the keys and a screen reader find it as before.

use std::ops::Range;

use rune::{El, Span, col, rich};

use super::field::Field;
use super::rows::{Face, Rows};
use super::state::BlockEditorState;
use crate::model::editor::{DocumentBlock, RichText, TextStyle};
use crate::model::math::{Formula, MathPart, MathStyle, math_parts};
use crate::view::document::formula_in_text;
use crate::view::math::{MathView, math};
use crate::view::messages::MathMessages;
use crate::view::tokens::{caption, measures, text_roles};

/// The most formulas of one text that are set; those after them stay as they are written.
const MOST: usize = 200;

/// A text without the source of its formulas.
struct Line {
    words: String,
    /// The parts of the text that are not in `words`.
    gone: Vec<Range<usize>>,
    /// The formulas with their places in `words`.
    formulas: Vec<(usize, Formula)>,
}

impl Line {
    /// `None` if there is nothing to set.
    fn new(text: &RichText) -> Option<Line> {
        let mut line = Line {
            words: String::new(),
            gone: Vec::new(),
            formulas: Vec::new(),
        };
        let mut from = 0;
        for range in text.formulas().into_iter().take(MOST) {
            let source = text.text().get(range.clone())?;
            let Some(MathPart::Formula { tex, style, .. }) = math_parts(source).first().copied()
            else {
                continue;
            };
            if let Ok(formula) = math(tex, style) {
                line.words.push_str(&text.text()[from..range.start]);
                line.formulas.push((line.words.len(), formula));
                from = range.end;
                line.gone.push(range);
            }
        }
        line.words.push_str(&text.text()[from..]);
        (!line.formulas.is_empty()).then_some(line)
    }

    /// Where a place of the text stands in the words. The parts that are gone lie apart, in order.
    fn at(&self, at: usize) -> usize {
        let before = self.gone.iter().take_while(|gone| gone.start < at);
        at - before
            .map(|gone| gone.end.min(at) - gone.start)
            .sum::<usize>()
    }

    fn range(&self, range: &Range<usize>) -> Range<usize> {
        self.at(range.start)..self.at(range.end)
    }
}

impl<S: 'static> Rows<S> {
    /// The words of a field with their formulas set; `None` where the field itself shows.
    pub(super) fn set_words(
        &self,
        state: &BlockEditorState,
        field: Field,
        text: &RichText,
        face: &Face,
        room: f32,
    ) -> Option<El> {
        let block = state.document.get(field.block)?;
        if state.active == Some(field) || block.kind.is_plain() {
            return None;
        }
        let line = Line::new(text)?;
        let c = &self.kit.c;
        let mut strikes = Vec::new();
        let mut spans = Vec::new();
        for style in text.styles() {
            let range = line.range(&style.range);
            let span = Span::new(range.start, range.end);
            spans.push(match &style.style {
                TextStyle::Bold => span.bold(),
                TextStyle::Italic => span.italic(),
                TextStyle::Strikethrough => {
                    strikes.push((range.start, range.end, None));
                    continue;
                }
                TextStyle::Code => span.mono().bg(c.layer_01, 0.0),
                TextStyle::Link(_) | TextStyle::Mention(_) => span.color(c.text_accent),
            });
        }
        let places = super::super::places::highlights(
            &state.marks,
            Some((field.block, field.cell)),
            &state.key,
            &self.kit,
            |range| line.range(range),
        );
        let key = field.key(&state.key);
        let look = (face.style.size, c.text_base);
        let words = rich(line.words.clone(), spans)
            .font(face.style)
            .color(c.text_base)
            .align(face.align)
            .strikes(strikes)
            .text_highlights(places)
            .wrap_anywhere()
            .min_h(face.style.line_height);
        let formulas = line.formulas.iter().enumerate();
        let words = formulas.fold(words, |words, (n, (at, formula))| {
            let key = format!("{key}/formula/{n}");
            let (slot, child) = formula_in_text(formula, &key, look, room, &self.kit);
            words.inline(*at, slot, child)
        });
        Some(words)
    }

    /// Lays the field unseen above what is set from its words.
    pub(super) fn layered(shown: El, field: El) -> El {
        let above = col()
            .key("source")
            .absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .clip_soft(0.0)
            .child(field.dim(0.0));
        col()
            .self_stretch()
            .min_w(0.0)
            .child(
                shown
                    .key("set")
                    .self_stretch()
                    .min_w(0.0)
                    .a11y_hidden()
                    .inert(),
            )
            .child(above)
    }

    /// A formula on a line of its own: set, and while it is written its source above it.
    pub(super) fn formula(&self, state: &BlockEditorState, block: &DocumentBlock) -> El {
        let kit = &self.kit;
        let layout = measures(kit);
        let field = Field {
            block: block.id,
            cell: None,
        };
        let words = self.words(state, field, &block.kind, f32::MAX);
        let source = block.text.text();
        let set = math(source, MathStyle::Display);
        let view = |formula: &Formula| {
            let key = format!("{}/formula", field.key(&state.key));
            let view = MathView::new(formula)
                .size(text_roles(kit).body.size)
                .color(kit.c.text_base)
                .build(key, kit);
            col().items_center().child(view)
        };
        let active = state.active == Some(field);
        if let (Ok(formula), false) = (&set, active) {
            let shown = view(formula).py(layout.space.group);
            return Self::layered(shown, words);
        }
        let below = match &set {
            Ok(formula) => Some(view(formula)),
            Err(error) if active && !source.trim().is_empty() => Some(
                col().child(
                    rune::text(kit.ext::<MathMessages>().fault(error))
                        .font(caption(kit))
                        .color(kit.c.text_muted)
                        .wrap(),
                ),
            ),
            Err(_) => None,
        };
        col()
            .gap(layout.space.group)
            .padding(layout.space.group)
            .radius(layout.shape.control)
            .fill(kit.c.layer_01)
            .border(layout.shape.line, kit.c.border_base)
            .child(words)
            .children(below)
    }
}
