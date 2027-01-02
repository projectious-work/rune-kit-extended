//! The formulas of fields that are not written in: they are set, and the field with their source
//! lies unseen above them, so that a press, the keys and a screen reader find it as before.

use crate::view::tokens::Readable;
use std::ops::Range;

use rune::{El, Span, col, rich};

use super::field::Field;
use super::rows::{Face, Rows};
use super::state::BlockEditorState;
use crate::model::editor::{DocumentBlock, RichText, TextStyle};
use crate::model::math::{Formula, MathPart, MathStyle, math_parts};
use crate::model::references::{ReferenceKind, TextSigns, bare_tex};
use crate::view::document::{formula_in_text, numbered};
use crate::view::math::{MathView, math};
use crate::view::messages::MathMessages;
use crate::view::tokens::{caption, measures, text_roles};

/// The most formulas of one text that are set; those after them stay as they are written.
const MOST: usize = 200;

/// A text without the source of its formulas, and with words in place of its other signs.
struct Line {
    words: String,
    /// The parts of the text that are not in `words`, and the bytes of what stands there instead.
    gone: Vec<(Range<usize>, usize)>,
    /// The formulas with their places in `words`.
    formulas: Vec<(usize, Formula)>,
}

/// The formula at a place of the text, with the numbers that it refers to.
fn formula_at(text: &str, range: &Range<usize>, signs: &TextSigns) -> Option<Formula> {
    let mut source = text.get(range.clone())?.to_owned();
    for (sign, words) in signs.signs.iter().rev() {
        if range.start < sign.start && sign.end < range.end && text[sign.clone()].starts_with('\\')
        {
            let within = sign.start - range.start..sign.end - range.start;
            source.replace_range(within, &format!("\\text{{{words}}}"));
        }
    }
    match math_parts(&source).first() {
        Some(MathPart::Formula { tex, style, .. }) => math(tex, *style).ok(),
        _ => None,
    }
}

impl Line {
    /// `None` if there is nothing to set.
    fn new(text: &RichText, signs: &TextSigns) -> Option<Line> {
        let flat = text.text();
        let mut parts: Vec<(Range<usize>, Result<Formula, &str>)> = Vec::new();
        for range in text.formulas().into_iter().take(MOST) {
            if let Some(formula) = formula_at(flat, &range, signs) {
                parts.push((range, Ok(formula)));
            }
        }
        let set = parts.len();
        for (range, words) in &signs.signs {
            // The formulas come first and stand in their order.
            let next = parts[..set].partition_point(|(f, _)| f.end <= range.start);
            if next == set || parts[next].0.start >= range.end {
                parts.push((range.clone(), Err(words)));
            }
        }
        parts.sort_by_key(|(range, _)| (range.start, range.end));
        let mut line = Line {
            words: String::new(),
            gone: Vec::new(),
            formulas: Vec::new(),
        };
        let mut from = 0;
        for (range, part) in parts {
            line.words.push_str(&flat[from..range.start]);
            from = range.end;
            match part {
                Ok(formula) => {
                    line.formulas.push((line.words.len(), formula));
                    line.gone.push((range, 0));
                }
                Err(words) => {
                    line.words.push_str(words);
                    line.gone.push((range, words.len()));
                }
            }
        }
        line.words.push_str(&flat[from..]);
        (!line.gone.is_empty()).then_some(line)
    }

    /// Where a place of the text stands in the words. The parts that are gone lie apart, in order.
    /// What is put in at the place counts if a range ends there.
    fn at(&self, at: usize, ends: bool) -> usize {
        let before =
            |gone: &Range<usize>| gone.start < at || (ends && gone.end == at && gone.is_empty());
        let (mut taken, mut put) = (0, 0);
        for (gone, words) in self.gone.iter().take_while(|(gone, _)| before(gone)) {
            taken += gone.end.min(at) - gone.start;
            put += if gone.end <= at { *words } else { 0 };
        }
        at - taken + put
    }

    fn range(&self, range: &Range<usize>) -> Range<usize> {
        self.at(range.start, false)..self.at(range.end, true)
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
        let numbered = state.numbered();
        let signs = numbered.zip(state.rules.as_ref()).map(|(all, rules)| {
            all.signs(field.cell.is_none().then_some(field.block), text, rules)
        });
        let signs = signs.unwrap_or_default();
        let line = Line::new(text, &signs)?;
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
        let strong = line.range(&signs.strong);
        if !strong.is_empty() {
            let span = Span::new(strong.start, strong.end);
            let proof = signs.head == Some(ReferenceKind::Proof);
            spans.push(if proof { span.italic() } else { span.bold() });
        }
        let mut places = super::super::places::highlights(
            &state.marks,
            Some((field.block, field.cell)),
            &state.key,
            &self.kit,
            |range| line.range(range),
        );
        places.extend(state.carets(field, &self.kit, |range| line.range(range)));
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
        let (bare, tag) = bare_tex(source).unzip();
        let set = math(bare.as_deref().unwrap_or(source), MathStyle::Display);
        let numbers = state.numbered();
        let number = numbers.and_then(|all| all.formula(block.id).map(String::from));
        let number = number.or(tag.flatten());
        let view = |formula: &Formula| {
            let key = format!("{}/formula", field.key(&state.key));
            let view = MathView::new(formula)
                .size(text_roles(kit).body.size)
                .color(kit.c.text_base)
                .build(key, kit);
            match &number {
                Some(number) => col().child(numbered(view, number.clone(), kit.c.text_base, kit)),
                None => col().items_center().child(view),
            }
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
                        .readable(kit)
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

#[cfg(test)]
mod tests {
    use super::super::read_blocks;
    use super::*;
    use crate::model::editor::{BlockKind, BlockReferences};
    use crate::model::references::ReferenceRules;
    use crate::view::messages::ReferenceMessages;

    #[test]
    fn xrf070_words_stand_for_the_signs_of_a_field() {
        let rules = ReferenceRules::new(ReferenceMessages::default().words());
        let markdown = "> [!theorem] Big $n$ {#thm:a}\n> **All** is $x$.\n\n\
            > [!proof] @thm:a\n> See [@thm:a].\n>\n> So *it* is `@thm:a`.\n\n\
            $$\na \\label{eq:a}\n$$\n\n$b \\overset{\\ref{eq:a}}{=} c$ and @thm:a, @thm:b";
        let document = read_blocks(markdown).document;
        let all = BlockReferences::new(&document, &rules);
        let lines = document
            .blocks()
            .iter()
            .filter(|b| b.kind != BlockKind::Formula);
        let lines = lines.map(|block| {
            let signs = all.signs(Some(block.id), &block.text, &rules);
            let line = Line::new(&block.text, &signs).unwrap();
            let styled = block
                .text
                .styles()
                .iter()
                .map(|s| line.words[line.range(&s.range)].to_owned());
            let strong = line.words[line.range(&signs.strong)].trim_end().to_owned();
            (line.words.clone(), strong, styled.collect::<Vec<_>>())
        });
        let lines: Vec<_> = lines.collect();
        let theorem = "Theorem\u{a0}1";
        let is = |n: usize, words: &str, strong: &str, styled: &[&str]| {
            assert_eq!(lines[n].0, words);
            assert_eq!(lines[n].1, strong);
            assert_eq!(lines[n].2, styled);
        };
        is(
            0,
            &format!("{theorem} (Big ). All is ."),
            &format!("{theorem} (Big )."),
            &["All"],
        );
        let proof = format!("Proof of {theorem}.");
        is(1, &format!("{proof} See {theorem}."), &proof, &[]);
        is(2, "So it is @thm:a.\u{a0}\u{25a1}", "", &["it", "@thm:a"]);
        is(3, &format!(" and {theorem}, @thm:b"), "", &[]);
        assert_eq!(all.formula(document.blocks()[3].id), Some("(1)"));
    }
}
