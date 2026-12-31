//! `Scheme`: structures, formulas and arrows beside each other, as in a reaction.

use super::equation::{ArrowKind, Equation, Part};
use super::sketch::{CAPITAL, Ink, Measure, Sketch, Word};
use super::structure::{Structure, StructureLook};
use super::typeset;

/// The room beside a structure, below a line and above a name, in sizes of the letters.
const BESIDE: f32 = 0.5;
const BELOW: f32 = 1.4;
const NAME: f32 = 1.5;
/// The size of a name as a share of the others.
const NAME_SIZE: f32 = 0.86;

#[derive(Clone, Debug, PartialEq)]
enum Step {
    Structure(Structure, Option<String>),
    Formula(Equation),
    /// A plus sign or an arrow.
    Sign(Part),
}

/// A reaction scheme: structures and formulas with plus signs and arrows between them.
///
/// ```
/// use rune_kit_extended::model::chemistry::{ArrowKind, Equation, Scheme, Structure};
///
/// let scheme = Scheme::new()
///     .named(Structure::from_smiles("OC(=O)c1ccccc1O")?, "Salicylic acid")
///     .formula(Equation::parse("CH3OH")?)
///     .arrow(ArrowKind::Forward, Some(Equation::parse("H2SO4")?), None)
///     .named(Structure::from_smiles("COC(=O)c1ccccc1O")?, "Methyl salicylate")
///     .formula(Equation::parse("H2O")?);
/// assert_eq!(
///     scheme.text(),
///     "Salicylic acid (C₇H₆O₃) + CH₃OH → (H₂SO₄) Methyl salicylate (C₈H₈O₃) + H₂O"
/// );
/// # Ok::<(), rune_kit_extended::model::chemistry::ChemistryError>(())
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scheme {
    steps: Vec<Step>,
}

impl Scheme {
    /// A scheme without substances.
    pub fn new() -> Scheme {
        Scheme::default()
    }

    /// The same with a further substance as a structure. A plus sign stands between two substances
    /// without an arrow between them.
    #[must_use]
    pub fn structure(self, structure: Structure) -> Scheme {
        self.substance(Step::Structure(structure, None))
    }

    /// The same with a further substance as a structure that has its name below it.
    #[must_use]
    pub fn named(self, structure: Structure, name: impl Into<String>) -> Scheme {
        self.substance(Step::Structure(structure, Some(name.into())))
    }

    /// The same with a further substance as a formula, which may have an amount.
    #[must_use]
    pub fn formula(self, formula: Equation) -> Scheme {
        self.substance(Step::Formula(formula))
    }

    /// The same with an arrow and what stands above and below it.
    #[must_use]
    pub fn arrow(
        mut self,
        kind: ArrowKind,
        above: Option<Equation>,
        below: Option<Equation>,
    ) -> Scheme {
        let [above, below] = [above, below].map(|e| e.map(|e| e.parts).unwrap_or_default());
        self.steps
            .push(Step::Sign(Part::Arrow { kind, above, below }));
        self
    }

    fn substance(mut self, step: Step) -> Scheme {
        if self
            .steps
            .last()
            .is_some_and(|s| !matches!(s, Step::Sign(_)))
        {
            self.steps.push(Step::Sign(Part::Plus));
        }
        self.steps.push(step);
        self
    }

    /// Whether it has no substances and arrows.
    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }

    /// The structures with their names, from left to right.
    pub fn structures(&self) -> impl Iterator<Item = (&Structure, Option<&str>)> {
        self.steps.iter().filter_map(|step| match step {
            Step::Structure(structure, name) => Some((structure, name.as_deref())),
            _ => None,
        })
    }

    /// What [`Structure::unshown`] says about all its structures.
    pub fn unshown(&self) -> usize {
        self.structures().map(|(s, _)| s.unshown()).sum()
    }

    /// The scheme in one line of plain text: names and molecular formulas instead of drawings.
    pub fn text(&self) -> String {
        let words = self.steps.iter().map(|step| match step {
            Step::Formula(formula) => formula.text(),
            Step::Sign(part) => typeset::text(std::slice::from_ref(part)),
            Step::Structure(structure, name) => {
                let formula = structure.formula_text();
                match (name, formula) {
                    (Some(name), Some(formula)) => format!("{name} ({formula})"),
                    (Some(name), None) => name.clone(),
                    (None, Some(formula)) => formula,
                    (None, None) => "?".into(),
                }
            }
        });
        words.collect::<Vec<_>>().join(" ")
    }

    /// The drawing in one line, with letters of `size` points.
    pub fn sketch(&self, size: f32, look: StructureLook, measure: Measure<'_>) -> Sketch {
        self.sketch_within(f32::INFINITY, size, look, measure)
    }

    /// The drawing in as many lines as it needs to stay below `width` points: a line ends before an
    /// arrow or a plus sign.
    pub fn sketch_within(
        &self,
        width: f32,
        size: f32,
        look: StructureLook,
        measure: Measure<'_>,
    ) -> Sketch {
        let size = typeset::sound(size);
        let mut rows: Vec<Vec<Block>> = Vec::new();
        let mut used = 0.0;
        let mut blocks = self
            .steps
            .iter()
            .map(|s| Block::new(s, size, look, measure))
            .peekable();
        while let Some(block) = blocks.next() {
            // A sign stays with the substance behind it.
            let sign = block.sign;
            let mut piece = vec![block];
            if sign && blocks.peek().is_some_and(|next| !next.sign) {
                piece.extend(blocks.next());
            }
            let wide: f32 = piece.iter().map(|b| b.width + 2.0 * BESIDE * size).sum();
            match rows.last_mut() {
                Some(row) if used + wide <= width => row.append(&mut piece),
                _ => {
                    used = 0.0;
                    rows.push(piece);
                }
            }
            used += wide;
        }
        let mut out = Sketch::default();
        for row in rows {
            let top = if out.size[1] > 0.0 {
                out.size[1] + BELOW * size
            } else {
                0.0
            };
            set_row(&mut out, row, top, size);
        }
        out
    }
}

/// One substance or sign, drawn on its own.
struct Block {
    drawn: Sketch,
    /// How far the axis of the row lies below its upper edge.
    axis: f32,
    width: f32,
    name: Option<Word>,
    sign: bool,
}

impl Block {
    fn new(step: &Step, size: f32, look: StructureLook, measure: Measure<'_>) -> Block {
        let line = |parts: &[Part]| {
            let drawn = typeset::draw(parts, size, measure);
            let axis = drawn.baseline - CAPITAL * size / 2.0;
            (drawn, axis)
        };
        let (drawn, axis) = match step {
            Step::Structure(structure, _) => {
                let drawn = structure.sketch(size, look, measure);
                let axis = drawn.size[1] / 2.0;
                (drawn, axis)
            }
            Step::Formula(formula) => line(&formula.parts),
            Step::Sign(part) => line(std::slice::from_ref(part)),
        };
        let name = match step {
            Step::Structure(_, Some(name)) => {
                let size = NAME_SIZE * size;
                Some(Word {
                    text: name.clone(),
                    at: [0.0; 2],
                    width: measure(name, size, false),
                    size,
                    italic: false,
                    ink: Ink::Text,
                })
            }
            _ => None,
        };
        let width = name.as_ref().map_or(0.0, |n| n.width).max(drawn.size[0]);
        Block {
            drawn,
            axis,
            width,
            name,
            sign: matches!(step, Step::Sign(_)),
        }
    }
}

/// Puts a row below `top` with all axes at one height and all names on one line.
fn set_row(out: &mut Sketch, row: Vec<Block>, top: f32, size: f32) {
    let above = row.iter().map(|b| b.axis).fold(0.0, f32::max);
    let below = row
        .iter()
        .map(|b| b.drawn.size[1] - b.axis)
        .fold(0.0, f32::max);
    let mut bottom = top + above + below;
    let names = bottom + NAME * size;
    if row.iter().any(|b| b.name.is_some()) {
        bottom = names + 0.25 * size;
    }
    if top == 0.0 {
        out.baseline = above + CAPITAL * size / 2.0;
    }
    let mut x = 0.0;
    for (at, block) in row.into_iter().enumerate() {
        // An arrow brings its own room to the right.
        x += if at == 0 { 0.0 } else { BESIDE * size };
        let mut drawn = block.drawn;
        drawn.shift([
            x + (block.width - drawn.size[0]) / 2.0,
            top + above - block.axis,
        ]);
        out.lines.append(&mut drawn.lines);
        out.patches.append(&mut drawn.patches);
        out.words.append(&mut drawn.words);
        if let Some(mut name) = block.name {
            name.at = [x + (block.width - name.width) / 2.0, names];
            out.words.push(name);
        }
        x += block.width;
        out.size[0] = out.size[0].max(x);
        x += BESIDE * size;
    }
    out.size[1] = bottom;
}
