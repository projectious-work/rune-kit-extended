//! Module `model.math`: formulas in the notation of TeX, set as TeX sets them
//! (`math-typesetting`).
//!
//! RaTeX, a port of KaTeX, reads the text and finds the place of every sign. Its fonts lie in the
//! program, so nothing is loaded. What a text may ask for is limited before it is read: texts come
//! from others, and none may stop the window.

use std::fmt;
use std::ops::Range;
use std::sync::Arc;

use ratex_layout::{
    FallbackGlyphMetrics, LayoutOptions, layout_with_fallback_metrics, to_display_list,
    validate_layout,
};
use ratex_types::{DisplayItem, PathCommand};

pub(crate) mod aid;
mod check;
mod parts;
mod roots;
mod speech;
#[cfg(test)]
mod tests;

pub use parts::{MathPart, math_parts};
pub use speech::{MathSaid, MathWord};

/// The most bytes of one formula.
pub const MOST_BYTES: usize = 4_000;
/// The most signs, lines and areas of one formula.
const MOST_MARKS: usize = 4_000;
/// The longest side of a formula, in the size of its letters.
const MOST_SIDE: f64 = 1_000.0;

/// How a formula stands in its surroundings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MathStyle {
    /// Within a line of text: fractions are small and limits stand beside the sign of a sum.
    #[default]
    Text,
    /// On a line of its own: fractions are large and limits stand above and below.
    Display,
}

/// The size of a formula, in the size of its letters (em).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MathExtent {
    /// From the left to the right edge.
    pub width: f32,
    /// How far it reaches above the baseline.
    pub height: f32,
    /// How far it reaches below the baseline.
    pub depth: f32,
}

/// Why a text is no formula.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum MathErrorKind {
    /// There is no sign in it.
    Empty,
    /// It has more than [`MOST_BYTES`] bytes.
    TooLong,
    /// Its parts lie too deep in each other.
    TooDeep,
    /// It makes too many signs, or is larger than a page.
    TooLarge,
    /// It wants to define a command of its own.
    Definition,
    /// It uses a command that is not known.
    UnknownCommand,
    /// A brace, a bracket or an environment has no partner.
    MissingBrace,
    /// A command or an index stands without what it applies to.
    MissingArgument,
    /// Two exponents or two indices stand at the same place.
    DoubleScript,
    /// It breaks another rule of the notation.
    Syntax,
}

/// A text that is no formula, and where it goes wrong.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MathError {
    kind: MathErrorKind,
    at: Option<Range<usize>>,
    command: Option<String>,
}

impl MathError {
    fn new(kind: MathErrorKind) -> MathError {
        MathError {
            kind,
            at: None,
            command: None,
        }
    }

    fn placed(kind: MathErrorKind, at: Range<usize>, tex: &str) -> MathError {
        let command = tex.get(at.clone()).filter(|c| c.starts_with('\\'));
        MathError {
            kind,
            command: command.map(str::to_owned),
            at: Some(at),
        }
    }

    /// What is wrong.
    pub fn kind(&self) -> MathErrorKind {
        self.kind
    }

    /// Where, in bytes of the text, if it is known: always between whole letters, and empty at the
    /// end of a text that goes on.
    pub fn at(&self) -> Option<Range<usize>> {
        self.at.clone()
    }

    /// The command that is wrong, with its backslash.
    pub fn command(&self) -> Option<&str> {
        self.command.as_deref()
    }
}

impl fmt::Display for MathError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self.kind {
            MathErrorKind::Empty => "the formula is empty",
            MathErrorKind::TooLong => "the formula is too long",
            MathErrorKind::TooDeep => "the parts of the formula lie too deep in each other",
            MathErrorKind::TooLarge => "the formula is too large",
            MathErrorKind::Definition => "a formula cannot define commands",
            MathErrorKind::UnknownCommand => "unknown command",
            MathErrorKind::MissingBrace => "a brace or an environment has no partner",
            MathErrorKind::MissingArgument => "an argument is missing",
            MathErrorKind::DoubleScript => "two exponents or two indices at one place",
            MathErrorKind::Syntax => "the formula cannot be read",
        })?;
        if let Some(command) = &self.command {
            write!(f, ": {command}")?;
        }
        if let Some(at) = &self.at {
            write!(f, " (at byte {})", at.start)?;
        }
        Ok(())
    }
}

impl std::error::Error for MathError {}

/// A color that the formula gives a part of itself; without one it has that of its surroundings.
pub(crate) type MathInk = Option<[f32; 4]>;

/// A step of an outline.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum MathStep {
    Move([f32; 2]),
    Line([f32; 2]),
    Quad([f32; 2], [f32; 2]),
    Cubic([f32; 2], [f32; 2], [f32; 2]),
    Close,
}

/// One thing to draw. Lengths are in the size of the letters, from the left edge and from the top
/// edge of the formula downwards.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum MathMark {
    /// A sign of a font, whose baseline starts at `at`.
    Letter {
        font: MathFont,
        sign: char,
        at: [f32; 2],
        size: f32,
        ink: MathInk,
    },
    /// A rectangle `[left, top, width, height]`.
    Area([f32; 4], MathInk),
    /// A line with gaps, from the left to the right, of a width.
    Dashes([f32; 2], f32, f32, MathInk),
    /// An outline to fill, or to follow with a thin line.
    Outline {
        steps: Vec<MathStep>,
        filled: bool,
        ink: MathInk,
    },
}

/// The font of a sign.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum MathFont {
    /// One of the fonts of KaTeX, by the name of its file.
    Own(&'static str),
    /// None of them has the sign, so it comes from the font of the surroundings.
    Around,
}

struct Set {
    tex: String,
    style: MathStyle,
    extent: MathExtent,
    marks: Vec<MathMark>,
    said: Vec<MathSaid>,
}

/// A formula that is set and can be drawn at every size. A copy of it costs nothing.
#[derive(Clone)]
pub struct Formula(Arc<Set>);

/// Two formulas are the same if they have the same text, style and drawing. A letter that the fonts
/// of formulas lack is as wide as the font around it, so one text can be set in more than one way.
impl PartialEq for Formula {
    fn eq(&self, other: &Formula) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
            || (self.0.style == other.0.style
                && self.0.tex == other.0.tex
                && self.0.marks == other.0.marks)
    }
}

impl fmt::Debug for Formula {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Formula")
            .field("tex", &self.0.tex)
            .field("style", &self.0.style)
            .field("extent", &self.0.extent)
            .finish_non_exhaustive()
    }
}

impl Formula {
    /// Sets the formula `tex`, which stands without the dollar signs around it.
    ///
    /// The notation is that of KaTeX, with `\ce` and `\pu` of mhchem. `\def` and the other
    /// commands that define commands are refused.
    ///
    /// # Errors
    ///
    /// [`MathError`] for a text that is no formula, has more than [`MOST_BYTES`] bytes, or asks
    /// for more than one formula may be.
    pub fn parse(tex: &str, style: MathStyle) -> Result<Formula, MathError> {
        Formula::parse_among(tex, style, |_| None)
    }

    /// The same, where `measure` tells the width, height and depth of a letter that the fonts of
    /// the formula lack, in the size of the text around it.
    pub(crate) fn parse_among(
        tex: &str,
        style: MathStyle,
        measure: impl Fn(char) -> Option<[f32; 3]>,
    ) -> Result<Formula, MathError> {
        check::check(tex)?;
        let nodes = ratex_parser::parse(tex).map_err(|error| check::fault(tex, &error))?;
        let options = LayoutOptions::default().with_style(match style {
            MathStyle::Text => ratex_types::MathStyle::Text,
            MathStyle::Display => ratex_types::MathStyle::Display,
        });
        let too_large = || MathError::new(MathErrorKind::TooLarge);
        let foreign = tex.chars().filter(|c| !c.is_ascii());
        let metrics = foreign.filter_map(|c| {
            let [width, height, depth] = measure(c)?.map(f64::from);
            let size = FallbackGlyphMetrics {
                width,
                height,
                depth,
            };
            Some((c, size))
        });
        let mut tree = layout_with_fallback_metrics(&nodes, &options, Arc::new(metrics.collect()));
        validate_layout(&tree).map_err(|_| too_large())?;
        roots::mark_tall(&mut tree);
        let list = to_display_list(&tree);
        let sides = [list.width, list.height + list.depth, list.height.abs()];
        // A length that is no number is not within the limit either.
        let fits = sides.iter().all(|side| (0.0..=MOST_SIDE).contains(side));
        if !fits || list.items.len() > MOST_MARKS {
            return Err(too_large());
        }
        let marks: Vec<MathMark> = marks(&list.items);
        if marks.is_empty() {
            return Err(MathError::new(MathErrorKind::Empty));
        }
        if !marks.iter().all(within) {
            return Err(too_large());
        }
        Ok(Formula(Arc::new(Set {
            tex: tex.to_owned(),
            style,
            extent: MathExtent {
                width: list.width as f32,
                height: list.height as f32,
                depth: list.depth as f32,
            },
            marks,
            said: speech::said(&nodes),
        })))
    }

    /// The text it was made from.
    pub fn tex(&self) -> &str {
        &self.0.tex
    }

    /// How it stands in its surroundings.
    pub fn style(&self) -> MathStyle {
        self.0.style
    }

    /// Its size, in the size of its letters.
    pub fn extent(&self) -> MathExtent {
        self.0.extent
    }

    /// What a voice says for it, piece by piece. The words of a language come from the texts of
    /// the library.
    pub fn said(&self) -> &[MathSaid] {
        &self.0.said
    }

    pub(crate) fn marks(&self) -> &[MathMark] {
        &self.0.marks
    }
}

fn point(x: f64, y: f64) -> [f32; 2] {
    [x as f32, y as f32]
}

fn marks(items: &[DisplayItem]) -> Vec<MathMark> {
    let next = items.iter().skip(1).map(Some).chain([None]);
    let marks = items.iter().zip(next).map(|(item, next)| {
        // The line over a root follows its sign, and the sign ends at the top of the line.
        if let Some(DisplayItem::Line { y, thickness, .. }) = next
            && let Some((steps, color)) = roots::tall(item, y - thickness / 2.0)
        {
            return MathMark::Outline {
                steps,
                filled: true,
                ink: ink(color),
            };
        }
        mark(item)
    });
    marks.collect()
}

/// Black is the color of a formula that names none.
fn ink(color: ratex_types::Color) -> MathInk {
    let color = roots::plain(color);
    let own = color != ratex_types::Color::BLACK;
    own.then_some([color.r, color.g, color.b, color.a])
}

/// The files of the fonts of KaTeX.
pub(crate) const FONTS: [&str; 20] = [
    "KaTeX_AMS-Regular.ttf",
    "KaTeX_Caligraphic-Bold.ttf",
    "KaTeX_Caligraphic-Regular.ttf",
    "KaTeX_Fraktur-Bold.ttf",
    "KaTeX_Fraktur-Regular.ttf",
    "KaTeX_Main-Bold.ttf",
    "KaTeX_Main-BoldItalic.ttf",
    "KaTeX_Main-Italic.ttf",
    "KaTeX_Main-Regular.ttf",
    "KaTeX_Math-BoldItalic.ttf",
    "KaTeX_Math-Italic.ttf",
    "KaTeX_SansSerif-Bold.ttf",
    "KaTeX_SansSerif-Italic.ttf",
    "KaTeX_SansSerif-Regular.ttf",
    "KaTeX_Script-Regular.ttf",
    "KaTeX_Size1-Regular.ttf",
    "KaTeX_Size2-Regular.ttf",
    "KaTeX_Size3-Regular.ttf",
    "KaTeX_Size4-Regular.ttf",
    "KaTeX_Typewriter-Regular.ttf",
];

fn font(name: &str) -> MathFont {
    let is = |file: &&&'static str| {
        let own = file
            .strip_prefix("KaTeX_")
            .and_then(|f| f.strip_suffix(".ttf"));
        own == Some(name)
    };
    FONTS
        .iter()
        .find(is)
        .map_or(MathFont::Around, |file| MathFont::Own(file))
}

fn mark(item: &DisplayItem) -> MathMark {
    match item {
        DisplayItem::GlyphPath {
            x,
            y,
            scale,
            font: name,
            char_code,
            color,
        } => MathMark::Letter {
            font: font(name),
            sign: char::from_u32(*char_code).unwrap_or(char::REPLACEMENT_CHARACTER),
            at: point(*x, *y),
            size: *scale as f32,
            ink: ink(*color),
        },
        DisplayItem::Line {
            x,
            y,
            width,
            thickness,
            color,
            dashed,
        } => {
            let ([left, middle], [width, thick]) = (point(*x, *y), point(*width, *thickness));
            if *dashed {
                MathMark::Dashes([left, middle], width, thick, ink(*color))
            } else {
                let area = [left, middle - thick / 2.0, width, thick];
                MathMark::Area(area, ink(*color))
            }
        }
        DisplayItem::Rect {
            x,
            y,
            width,
            height,
            color,
        } => {
            let ([left, top], [width, height]) = (point(*x, *y), point(*width, *height));
            MathMark::Area([left, top, width, height], ink(*color))
        }
        DisplayItem::Path {
            x,
            y,
            commands,
            fill,
            color,
        } => MathMark::Outline {
            steps: commands.iter().map(|c| step(c, [*x, *y])).collect(),
            filled: *fill,
            ink: ink(*color),
        },
    }
}

fn step(command: &PathCommand, [left, top]: [f64; 2]) -> MathStep {
    let at = |x: f64, y: f64| point(left + x, top + y);
    match *command {
        PathCommand::MoveTo { x, y } => MathStep::Move(at(x, y)),
        PathCommand::LineTo { x, y } => MathStep::Line(at(x, y)),
        PathCommand::QuadTo { x1, y1, x, y } => MathStep::Quad(at(x1, y1), at(x, y)),
        PathCommand::CubicTo {
            x1,
            y1,
            x2,
            y2,
            x,
            y,
        } => MathStep::Cubic(at(x1, y1), at(x2, y2), at(x, y)),
        PathCommand::Close => MathStep::Close,
    }
}

/// Whether a mark lies where a screen can show it: a formula may move its parts by any length.
fn within(mark: &MathMark) -> bool {
    let near = |values: &[f32]| values.iter().all(|v| v.abs() <= MOST_SIDE as f32);
    match mark {
        MathMark::Letter { at, size, .. } => near(at) && near(&[*size]),
        MathMark::Area(area, _) => near(area),
        MathMark::Dashes(at, width, thick, _) => near(at) && near(&[*width, *thick]),
        MathMark::Outline { steps, .. } => steps.iter().all(|step| match step {
            MathStep::Move(a) | MathStep::Line(a) => near(a),
            MathStep::Quad(a, b) => near(a) && near(b),
            MathStep::Cubic(a, b, c) => near(a) && near(b) && near(c),
            MathStep::Close => true,
        }),
    }
}
