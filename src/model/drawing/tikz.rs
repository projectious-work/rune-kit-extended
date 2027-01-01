//! Drawings from the code of TikZ, the usual part of it (`tikz-reader`). There is no TeX behind it: a
//! small reader draws nodes, lines and curves in the look of the library, and tells what it left out.

use std::collections::BTreeSet;
use std::ops::Range;

use super::notation::NotationError;
use super::sketch::Type;

mod aid;
mod bit;
mod calc;
mod draw;
mod place;
mod route;
mod run;
mod style;
#[cfg(test)]
mod tests;
mod words;

/// The most bytes of a text with code of TikZ.
pub const MOST_TIKZ_BYTES: usize = 100_000;
/// The most nodes and paths of a drawing from code of TikZ, after all loops.
pub const MOST_TIKZ_ITEMS: usize = 1_000;
/// The most bytes that are read until the drawing is done. A loop reads its lines again each time.
const MOST_WORK: usize = 1_500_000;
/// The most points of all lines.
const MOST_POINTS: usize = 60_000;
/// How deep loops, scopes and styles may lie within each other.
const DEEPEST: usize = 16;
/// The most places that are named as left out.
const MOST_LEFT_OUT: usize = 100;
/// How many points of the drawing a point of TeX has: its text of ten points is as large as the names
/// in a drawing.
const SIZE: f64 = 1.4;

const TOO_MUCH: &str = "This code draws too much.";
const NOTHING: &str = "Write a path, such as: \\draw (0,0) -- (2,1);";

/// Why something is not drawn.
#[derive(Debug)]
struct Fault {
    error: NotationError,
    /// Whether nothing can be drawn at all; else only this path or option is left out.
    ends: bool,
}

impl Fault {
    fn new(at: Range<usize>, words: &'static str) -> Fault {
        Fault {
            error: NotationError::new(at, words),
            ends: false,
        }
    }

    fn ends(at: Range<usize>, words: &'static str) -> Fault {
        Fault {
            ends: true,
            ..Fault::new(at, words)
        }
    }
}

/// What may still be read and drawn.
struct Work {
    bytes: usize,
    points: usize,
    items: usize,
}

impl Work {
    fn take(left: &mut usize, by: usize, at: impl FnOnce() -> Range<usize>) -> Result<(), Fault> {
        match left.checked_sub(by) {
            Some(rest) => {
                *left = rest;
                Ok(())
            }
            None => Err(Fault::ends(at(), TOO_MUCH)),
        }
    }

    fn spend(&mut self, bytes: usize, at: impl FnOnce() -> Range<usize>) -> Result<(), Fault> {
        Work::take(&mut self.bytes, bytes, at)
    }
}

/// How large a text is: its width, and how far it reaches above and below its baseline. `true` for a
/// text with formulas.
type Measure<'m> = &'m dyn Fn(&str, Type, bool) -> [f32; 3];

/// What was read, with the places that were left out.
struct Found {
    items: Vec<draw::Item>,
    left_out: Vec<NotationError>,
}

/// Reads and runs the code. The places of nodes depend on the sizes of their texts.
fn run(text: &str, measure: Measure<'_>) -> Result<Found, NotationError> {
    if text.len() > MOST_TIKZ_BYTES {
        let end = text.len()..text.len();
        return Err(NotationError::new(end, "This text is too long."));
    }
    let mut machine = run::Machine {
        measure,
        work: Work {
            bytes: MOST_WORK,
            points: MOST_POINTS,
            items: MOST_TIKZ_ITEMS,
        },
        items: Vec::new(),
        nodes: std::collections::BTreeMap::new(),
        colors: std::collections::BTreeMap::new(),
        exported: Vec::new(),
        behind: 0,
        nested: 0,
        left_out: Vec::new(),
        known: BTreeSet::new(),
    };
    let code = bit::Bit::new(bit::without_comments(text));
    machine.all(&code).map_err(|fault| fault.error)?;
    let mut left_out = machine.left_out;
    left_out.sort_by_key(|error| (error.at.start, error.at.end));
    Ok(Found {
        items: machine.items,
        left_out,
    })
}

/// A drawing from code of TikZ.
///
/// It knows `\draw`, `\fill`, `\filldraw`, `\path`, `\node`, `\coordinate`, scopes, styles, `\foreach`,
/// simple macros, and the usual parts of the libraries `positioning`, `arrows.meta`, `calc`, `automata`,
/// `quotes` and `shapes.geometric`. Colors become those of the theme, and widths of lines its steps.
/// What it does not know is left out, and [`Self::left_out`] tells where.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tikz {
    text: String,
    left_out: Vec<NotationError>,
}

impl Tikz {
    /// Reads code: a picture, or a whole document, of which the first picture is drawn.
    ///
    /// # Errors
    ///
    /// [`NotationError`] with the place for a bracket or an environment that nothing closes, a path
    /// without `;`, a text without a path, and above [`MOST_TIKZ_BYTES`], [`MOST_TIKZ_ITEMS`] or the
    /// limits for the work of loops and styles.
    pub fn parse(text: &str) -> Result<Tikz, NotationError> {
        // The sizes of a text do not change what can be read.
        let size = |words: &str, _: Type, _: bool| [7.0 * words.chars().count() as f32, 14.0, 5.0];
        let found = run(text, &size)?;
        if found.items.is_empty() {
            let first = found.left_out.into_iter().next();
            return Err(
                first.unwrap_or_else(|| NotationError::new(text.len()..text.len(), NOTHING))
            );
        }
        Ok(Tikz {
            text: text.to_owned(),
            left_out: found.left_out,
        })
    }

    /// The code.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// What the drawing does not show, in the order of the text; at most the first hundred.
    pub fn left_out(&self) -> &[NotationError] {
        &self.left_out
    }
}
