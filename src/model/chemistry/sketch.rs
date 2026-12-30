//! `Sketch`: a finished drawing in points, which any view can draw.

/// Gives the width of a text in one line at a size in points; the last value says whether it is
/// slanted.
pub type Measure<'a> = &'a dyn Fn(&str, f32, bool) -> f32;

/// How far the middle of a line of text lies above its baseline, as a share of its size. The text
/// fonts of this library lie between 0.36 and 0.39.
pub(crate) const MIDDLE: f32 = 0.37;
/// The height of capital letters as a share of the size.
pub(super) const CAPITAL: f32 = 0.7;
/// The size of raised and lowered letters as a share of the others.
pub(super) const SMALL: f32 = 0.7;

/// What a part of a drawing means; the view picks the color.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Ink {
    /// Bonds, arrows and letters.
    #[default]
    Text,
    /// Oxygen.
    Oxygen,
    /// Nitrogen.
    Nitrogen,
    /// Sulfur and selenium.
    Sulfur,
    /// Phosphorus and boron.
    Phosphorus,
    /// Fluorine, chlorine, bromine and iodine.
    Halogen,
}

/// A line through points.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    /// Its corners.
    pub points: Vec<[f32; 2]>,
    /// Its width.
    pub width: f32,
    /// Whether it has gaps.
    pub dashed: bool,
}

/// A filled area without holes.
#[derive(Clone, Debug, PartialEq)]
pub struct Patch(pub Vec<[f32; 2]>);

/// A piece of text.
#[derive(Clone, Debug, PartialEq)]
pub struct Word {
    /// The text, in one line.
    pub text: String,
    /// Its left end on its baseline.
    pub at: [f32; 2],
    /// The width that was measured for it.
    pub width: f32,
    /// Its size.
    pub size: f32,
    /// Whether it is slanted, as names of quantities are.
    pub italic: bool,
    /// What it means.
    pub ink: Ink,
}

/// A drawing: lines, areas and words with places from its upper left corner.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sketch {
    /// Its width and height.
    pub size: [f32; 2],
    /// How far the baseline of its text lies below its upper edge; for a structure, that of a
    /// letter in its middle.
    pub baseline: f32,
    /// Bonds and arrows.
    pub lines: Vec<Line>,
    /// Wedges and tips of arrows.
    pub patches: Vec<Patch>,
    /// Letters.
    pub words: Vec<Word>,
}

impl Sketch {
    /// Moves everything.
    pub(super) fn shift(&mut self, [dx, dy]: [f32; 2]) {
        let moved = |[x, y]: &mut [f32; 2]| {
            *x += dx;
            *y += dy;
        };
        let lines = self.lines.iter_mut().flat_map(|l| &mut l.points);
        let patches = self.patches.iter_mut().flat_map(|p| &mut p.0);
        lines
            .chain(patches)
            .chain(self.words.iter_mut().map(|w| &mut w.at))
            .for_each(moved);
    }

    /// The box around everything: left, top, right, bottom.
    pub(super) fn bounds(&self) -> [f32; 4] {
        let mut out = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
        let mut add = |[x, y]: [f32; 2]| {
            out = [out[0].min(x), out[1].min(y), out[2].max(x), out[3].max(y)];
        };
        for line in &self.lines {
            let half = line.width / 2.0;
            for [x, y] in &line.points {
                add([x - half, y - half]);
                add([x + half, y + half]);
            }
        }
        for point in self.patches.iter().flat_map(|p| &p.0) {
            add(*point);
        }
        for word in &self.words {
            let [x, y] = word.at;
            add([x, y - CAPITAL * word.size]);
            // Some letters reach below the line.
            add([x + word.width, y + 0.22 * word.size]);
        }
        if out[0] > out[2] { [0.0; 4] } else { out }
    }

    /// Moves the drawing so that it begins at its upper left corner, and sets its size.
    pub(super) fn framed(mut self) -> Sketch {
        let [left, top, right, bottom] = self.bounds();
        self.shift([-left, -top]);
        self.size = [right - left, bottom - top];
        self.baseline -= top;
        self
    }
}
