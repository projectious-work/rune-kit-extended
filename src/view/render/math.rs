//! The drawing of a formula: the outlines of its letters, its lines and its areas.

use crate::view::tokens::Readable;
use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::Hash;
use std::rc::Rc;

use rune::shape::{PathBudget, PathCommand};
use rune::{
    Color, DiagramPathSpec, El, InlineBox, LineCap, Path, Shape, StrokeStyle, TextStyle, canvas,
};
use rune_font::{FontRef, GlyphScratch, OutlineSink};

use crate::model::math::{Formula, MathFont, MathInk, MathMark, MathStep, MathStyle};

/// The width of a line that follows an outline, in the size of the letters.
const LINE: f32 = 0.04;
/// How long the parts of a line with gaps are, and the gaps, in the size of the letters.
const DASH: [f32; 2] = [0.2, 0.2];
/// How many drawings are kept at least.
const KEPT: usize = 256;

/// The outline of a letter, in the size of the font, from its baseline downwards.
type Letter = Rc<[MathStep]>;
/// The areas of a formula of one size: their outline, their place and their color.
type Areas = Rc<[(DiagramPathSpec, [f32; 2], MathInk)]>;

/// What was made lately. The last `most` entries that were used stay, and no more than twice as
/// many; so a view with a few more of them than that does not make all of them again.
pub(crate) struct Lately<K, V> {
    most: usize,
    new: HashMap<K, V>,
    old: HashMap<K, V>,
}

impl<K: Eq + Hash, V: Clone> Lately<K, V> {
    pub(crate) fn new(most: usize) -> Self {
        Lately {
            most,
            new: HashMap::new(),
            old: HashMap::new(),
        }
    }

    pub(crate) fn get(&mut self, key: &K) -> Option<V> {
        if let Some(found) = self.new.get(key) {
            return Some(found.clone());
        }
        let (key, found) = self.old.remove_entry(key)?;
        self.insert(key, found.clone());
        Some(found)
    }

    pub(crate) fn insert(&mut self, key: K, value: V) {
        if self.new.len() >= self.most {
            self.old = std::mem::take(&mut self.new);
        }
        self.new.insert(key, value);
    }
}

/// A text, its style, the size of its letters and how large it is: letters of the font around it
/// can make one text more than one size.
type Key = (String, MathStyle, u32, [u32; 3]);

struct Kept {
    letters: HashMap<(&'static str, char), Option<Letter>>,
    areas: Lately<Key, Areas>,
}

thread_local! {
    static KEPT_DRAWINGS: RefCell<Kept> = RefCell::new(Kept {
 letters: HashMap::new(),
 areas: Lately::new(KEPT),
 });
}

struct Outline {
    steps: Vec<MathStep>,
    unit: f32,
}

impl Outline {
    fn at(&self, x: f32, y: f32) -> [f32; 2] {
        [x * self.unit, -y * self.unit]
    }
}

impl OutlineSink for Outline {
    fn move_to(&mut self, x: f32, y: f32) {
        self.steps.push(MathStep::Move(self.at(x, y)));
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.steps.push(MathStep::Line(self.at(x, y)));
    }
    fn quad_to(&mut self, ax: f32, ay: f32, x: f32, y: f32) {
        self.steps
            .push(MathStep::Quad(self.at(ax, ay), self.at(x, y)));
    }
    fn curve_to(&mut self, ax: f32, ay: f32, bx: f32, by: f32, x: f32, y: f32) {
        self.steps.push(MathStep::Cubic(
            self.at(ax, ay),
            self.at(bx, by),
            self.at(x, y),
        ));
    }
    fn close(&mut self) {
        self.steps.push(MathStep::Close);
    }
}

fn read(file: &str, sign: char) -> Option<Letter> {
    let bytes = ratex_katex_fonts::ttf_bytes(file)?;
    let font = FontRef::from_index(&bytes, 0).ok()?;
    let glyph = font.cmap().ok()?.map(sign)?;
    let mut outline = Outline {
        steps: Vec::new(),
        unit: 1.0 / f32::from(font.head().ok()?.units_per_em),
    };
    font.outline_glyph(glyph, &[], &mut GlyphScratch::new(), &mut outline)
        .ok()?;
    Some(outline.steps.into())
}

/// The outline of a sign, or none if the font lacks it.
fn letter(kept: &mut Kept, file: &'static str, sign: char) -> Option<Letter> {
    let letters = &mut kept.letters;
    let letter = letters
        .entry((file, sign))
        .or_insert_with(|| read(file, sign));
    letter.clone()
}

fn path(steps: &[MathStep], place: impl Fn([f32; 2]) -> [f32; 2]) -> Path {
    steps.iter().fold(Path::new(), |path, step| match *step {
        MathStep::Move(a) => path.move_to(place(a)),
        MathStep::Line(a) => path.line_to(place(a)),
        MathStep::Quad(a, b) => path.quad_to(place(a), place(b)),
        MathStep::Cubic(a, b, c) => path.cubic_to(place(a), place(b), place(c)),
        MathStep::Close => path.close(),
    })
}

/// An outline that Rune fills from its curves, as it does with letters. Triangles would show at
/// the size of small print, where thin parts of a letter fill up.
fn curves(steps: &[MathStep], scale: f32) -> DiagramPathSpec {
    let sized = |p: [f32; 2]| p.map(|v| v * scale);
    let commands = steps.iter().map(|step| match *step {
        MathStep::Move(a) => PathCommand::MoveTo(sized(a)),
        MathStep::Line(a) => PathCommand::LineTo(sized(a)),
        MathStep::Quad(a, b) => PathCommand::QuadTo(sized(a), sized(b)),
        MathStep::Cubic(a, b, c) => PathCommand::CubicTo(sized(a), sized(b), sized(c)),
        MathStep::Close => PathCommand::Close,
    });
    DiagramPathSpec::new(commands.collect())
}

/// The letters and filled outlines of a formula whose letters have this size.
fn areas(formula: &Formula, em: f32) -> Areas {
    let extent = formula.extent();
    let sides = [extent.width, extent.height, extent.depth].map(f32::to_bits);
    let key = (
        formula.tex().to_owned(),
        formula.style(),
        em.to_bits(),
        sides,
    );
    KEPT_DRAWINGS.with_borrow_mut(|kept| {
        if let Some(areas) = kept.areas.get(&key) {
            return areas;
        }
        let mut out = Vec::new();
        for mark in formula.marks() {
            match mark {
                MathMark::Letter {
                    font: MathFont::Own(file),
                    sign,
                    at,
                    size,
                    ink,
                } => {
                    let Some(steps) = letter(kept, file, *sign) else {
                        continue;
                    };
                    out.push((curves(&steps, size * em), at.map(|v| v * em), *ink));
                }
                MathMark::Outline {
                    steps,
                    filled: true,
                    ink,
                } => {
                    out.push((curves(steps, em), [0.0; 2], *ink));
                }
                _ => {}
            }
        }
        let out: Areas = out.into();
        kept.areas.insert(key, Rc::clone(&out));
        out
    })
}

fn color(ink: MathInk, around: Color) -> Color {
    ink.map_or(around, |[r, g, b, a]| Color {
        r,
        g,
        b,
        a: a * around.a,
    })
}

/// Lines and rectangles. A thin line keeps the width of a pixel, so that it never fades.
fn lines(mut shape: Shape, formula: &Formula, em: f32, around: Color) -> Shape {
    for mark in formula.marks() {
        shape = match mark {
            MathMark::Area([left, top, width, height], ink) => {
                let high = (height * em).max(1.0);
                let top = top * em - (high - height * em) / 2.0;
                shape.rect([left * em, top, width * em, high], color(*ink, around))
            }
            MathMark::Dashes([left, middle], width, thick, ink) => {
                let ends = [*left, left + width].map(|x| [x * em, middle * em]);
                let style = StrokeStyle::new()
                    .with_cap(LineCap::Butt)
                    .with_dash_array(DASH.map(|part| part * em));
                let thick = (thick * em).max(1.0);
                shape.stroke_styled(ends.to_vec(), false, thick, style, color(*ink, around))
            }
            MathMark::Outline {
                steps,
                filled: false,
                ink,
            } => {
                let path = path(steps, |p| p.map(|v| v * em));
                let width = (LINE * em).max(1.0);
                shape.stroke_path(&path, width, LineCap::Butt, color(*ink, around))
            }
            _ => shape,
        };
    }
    shape
}

/// The signs that none of the fonts has, as text: the sign, its place, its size and its color.
fn strangers(formula: &Formula) -> impl Iterator<Item = (char, [f32; 2], f32, MathInk)> + '_ {
    let known = |file: &'static str, sign| {
        KEPT_DRAWINGS.with_borrow_mut(|kept| letter(kept, file, sign).is_some())
    };
    formula.marks().iter().filter_map(move |mark| match mark {
        MathMark::Letter {
            font,
            sign,
            at,
            size,
            ink,
        } => {
            let missing = match font {
                MathFont::Around => true,
                MathFont::Own(file) => !known(file, *sign),
            };
            (missing && !sign.is_whitespace()).then_some((*sign, *at, *size, *ink))
        }
        _ => None,
    })
}

/// A formula whose letters have the size `em` in points. It is as large as the formula.
pub(crate) fn formula_drawing(formula: &Formula, em: f32, around: Color, font: TextStyle) -> El {
    let filled = areas(formula, em);
    let shape = (filled.iter()).fold(Shape::new(), |shape, (curves, at, ink)| {
        let color = color(*ink, around);
        shape.fill_diagram_path_at(curves.clone(), *at, color, PathBudget::DEFAULT)
    });
    let extent = formula.extent();
    let drawing = canvas(lines(shape, formula, em, around));
    let signs = strangers(formula).map(|(sign, [x, y], size, ink)| {
        let size = size * em;
        let style = TextStyle {
            size,
            line_height: size,
            ..font
        };
        // The baseline of one line of text lies at about four fifths of its height.
        rune::text(sign.to_string())
            .readable_by(color(ink, around))
            .font(style)
            .color(color(ink, around))
            .absolute(x * em, y * em - 0.8 * size)
    });
    drawing
        .w(extent.width * em)
        .h((extent.height + extent.depth) * em)
        .children(signs.collect::<Vec<_>>())
}

/// The width and height of one line of text with boxes in it.
pub(crate) fn text_with_boxes(
    text: &str,
    boxes: &[(usize, InlineBox)],
    style: TextStyle,
) -> [f32; 2] {
    let (width, height) = rune::text::measure_inline(text, &[], boxes, style, None);
    [width, height]
}

/// The width, height and depth of a letter of the text font, in its size.
pub(crate) fn letter_size(sign: char) -> [f32; 3] {
    /// Large enough that no rounding to pixels counts.
    const SIZE: f32 = 100.0;
    let style = TextStyle::new(SIZE, 400.0);
    let (width, _) = rune::text::measure(&sign.to_string(), &[], style, None);
    [width / SIZE, 0.75, 0.2]
}

#[cfg(test)]
mod tests {
    use super::Lately;

    #[test]
    fn what_was_used_lately_stays() {
        let mut kept = Lately::new(2);
        for at in 0..3 {
            kept.insert(at, at);
        }
        assert_eq!(kept.get(&0), Some(0));
        kept.insert(3, 3);
        assert_eq!((kept.get(&0), kept.get(&1)), (Some(0), None));
    }
}
