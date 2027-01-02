//! Formulas on paper: within the lines of a text, and on a line of their own.

use crate::view::tokens::Readable;
use rune::{Color, El, text};
use rune_kit::Kit;

use super::layout::{Face, Flow, Piece, Row, style};
use crate::model::base::ModelError;
use crate::model::math::{Formula, MathPart, MathStyle, math_parts};
use crate::model::references::bare_tex;
use crate::view::math::{math, math_inline, math_words};
use crate::view::render::text_with_boxes;

/// The most formulas of a document that are set; those after them stay as they are written.
const MOST: usize = 2_000;

/// The signs that stand for the formulas of a text while it is broken into lines. Nothing breaks
/// within one, and no writing uses them.
const SIGNS: std::ops::RangeInclusive<u32> = 0xE000..=0xF8FF;

/// How much larger a formula of its own is than one in a line, as in `view::math`.
const OWN: f32 = 1.1;

/// A line with formulas in it.
#[derive(Clone)]
pub(super) struct SetLine {
    /// Its words without them.
    pub(super) words: String,
    /// The formulas with their places in the words.
    pub(super) formulas: Vec<(usize, Formula)>,
    /// The size of its letters.
    pub(super) size: f32,
}

impl SetLine {
    /// Its width and height in this style.
    fn measure(&self, kit: &Kit, face: Face) -> [f32; 2] {
        let slot = |formula| math_inline(formula, self.size, Color::BLACK, kit).0;
        let slots = self.formulas.iter().map(|(at, f)| (*at, slot(f)));
        text_with_boxes(
            &self.words,
            &slots.collect::<Vec<_>>(),
            self.style(kit, face),
        )
    }

    fn style(&self, kit: &Kit, face: Face) -> rune::TextStyle {
        rune::TextStyle {
            size: self.size,
            ..style(kit, face)
        }
    }

    pub(super) fn draw(&self, kit: &Kit, face: Face, color: Color) -> El {
        let mut said = self.words.clone();
        for (at, formula) in self.formulas.iter().rev() {
            said.insert_str(*at, &math_words(formula, kit));
        }
        let words = text(self.words.clone())
            .readable(kit)
            .font(self.style(kit, face))
            .color(color)
            .single_line()
            .label(said);
        self.formulas.iter().fold(words, |words, (at, formula)| {
            let (slot, drawing) = math_inline(formula, self.size, color, kit);
            words.inline(*at, slot, drawing.a11y_hidden())
        })
    }
}

impl Flow<'_> {
    /// The text in lines of this width with its formulas set; `None` if it has none.
    pub(super) fn set_rows(&mut self, text: &str, width: f32, face: Face) -> Option<Vec<Row>> {
        if !text.contains(['$', '\\']) || text.chars().any(|c| SIGNS.contains(&u32::from(c))) {
            return None;
        }
        let kit = self.kit;
        let font = style(kit, face);
        let mut formulas = Vec::new();
        let mut signed = String::with_capacity(text.len());
        let mut signs = SIGNS.filter_map(char::from_u32);
        for part in math_parts(text) {
            let (tex, style, source) = match part {
                MathPart::Words(words) => {
                    signed.push_str(words);
                    continue;
                }
                MathPart::Formula { tex, style, source } => (tex, style, source),
            };
            let room = self.formulas < MOST;
            let formula = room.then(|| math(tex, style).ok()).flatten();
            let set = formula.and_then(|formula| {
                let slot = math_inline(&formula, font.size, Color::BLACK, kit).0;
                let wide = slot.width();
                // One that is wider than a line, or with its line higher than a page, is broken
                // as it is written.
                let high = slot.height() + self.line_height(face);
                (wide <= width - 1.0 && high <= self.room[1])
                    .then_some((formula, wide))
                    .zip(signs.next())
            });
            if let Some((set, sign)) = set {
                signed.push(sign);
                formulas.push(set);
                self.formulas += 1;
            } else {
                signed.push_str(source);
            }
        }
        if formulas.is_empty() {
            // The backslash of `\$` is gone.
            return (signed != text).then(|| self.plain_rows(&signed, width, face));
        }
        let first = *SIGNS.start();
        let which = |c: char| {
            let at = u32::from(c).checked_sub(first)?;
            formulas.get(usize::try_from(at).ok()?)
        };
        let lines = self.wrap_with(&signed, width, face, &|c| Some(which(c)?.1));
        let height = self.line_height(face);
        let rows = lines.into_iter().map(|line| {
            let mut set = SetLine {
                words: String::with_capacity(line.len()),
                formulas: Vec::new(),
                size: font.size,
            };
            for c in line.chars() {
                match which(c) {
                    Some((formula, _)) => set.formulas.push((set.words.len(), formula.clone())),
                    None => set.words.push(c),
                }
            }
            let tall = if set.formulas.is_empty() {
                height
            } else {
                set.measure(kit, face)[1].max(height)
            };
            Row {
                height: tall,
                set: (!set.formulas.is_empty()).then(|| set.clone()),
                text: set.words,
            }
        });
        Some(rows.collect())
    }

    /// A formula on a line of its own, in the middle and no wider than the page. One that cannot
    /// be read stands there as it is written.
    pub(super) fn formula(&mut self, tex: &str) -> Result<(), ModelError> {
        let face = Face::Body;
        let room = self.formulas < MOST;
        let written = tex;
        let (bare, number) = bare_tex(tex).unzip();
        let tex = bare.as_deref().unwrap_or(tex);
        let number = number.flatten();
        let Some(Ok(formula)) = room.then(|| math(tex, MathStyle::Display)) else {
            let rows = self.plain_rows(written, self.room[0], face);
            return self.paragraph(rows, 0.0, face);
        };
        self.formulas += 1;
        let mut line = SetLine {
            words: String::new(),
            formulas: vec![(0, formula)],
            size: style(self.kit, face).size * OWN,
        };
        let [width, height] = line.measure(self.kit, face);
        let size = style(self.kit, face).size;
        // The number stands at the end of the line; the formula keeps a letter of space from it, and the
        // same on its other side, so that it stays in the middle.
        let number = number.map(|words| SetLine {
            words,
            formulas: Vec::new(),
            size,
        });
        let beside = number
            .as_ref()
            .map_or(0.0, |n| n.measure(self.kit, face)[0]);
        let room = (self.room[0]
            - if beside > 0.0 {
                2.0 * (beside + size)
            } else {
                0.0
            })
        .max(size);
        let scale = (room / width.max(1.0)).min(self.room[1] / height.max(1.0));
        line.size *= scale.min(1.0);
        let [width, height] = line.measure(self.kit, face);
        let number = number.map(|number| (number.measure(self.kit, face)[1], number));
        let height = number.as_ref().map_or(height, |(own, _)| height.max(*own));
        self.need(height)?;
        if let Some((own, line)) = number {
            let at = [self.room[0] - beside, ((height - own) / 2.0).max(0.0)];
            self.put(Piece::Set { at, line, face });
        }
        self.put(Piece::Set {
            at: [((self.room[0] - width) / 2.0).max(0.0), 0.0],
            line,
            face,
        });
        self.down(height);
        Ok(())
    }
}
