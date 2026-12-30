//! Where the rows and columns of a table stand.

use rune::TextStyle;

use crate::model::canvas::{CellRange, Table, TableAxis};
use crate::view::canvas::writing::Fonts;
use crate::view::render::written_size;

/// The room between the edge of a cell and its text, in points of the drawing.
pub(super) const PAD: f32 = 8.0;
/// The height of a line of text, as a share of the size of the letters.
const LINE: f32 = 1.35;
/// The weights of the letters of texts and of names.
const WEIGHT: [f32; 2] = [400.0, 600.0];
/// A difference that no one sees.
const SAME: f32 = 0.5;

pub(super) fn style(table: &Table, at: [usize; 2], fonts: &Fonts) -> TextStyle {
    use crate::model::canvas::CanvasFont;
    let family = match table.font {
        CanvasFont::Hand => fonts.hand,
        CanvasFont::Plain => fonts.plain,
        CanvasFont::Code => fonts.code,
    };
    let bold = table.is_head(at) || table.cell(at).is_some_and(|cell| cell.bold);
    TextStyle::new(table.letters, WEIGHT[usize::from(bold)])
        .family(family)
        .lh(table.letters * LINE)
}

/// The edges of the rows and columns, from 0 to the height and the width.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Lines {
    edges: [Vec<f32>; 2],
    /// Whether the rows are higher than they need to be.
    stretched: bool,
}

fn edges(sizes: impl IntoIterator<Item = f32>) -> Vec<f32> {
    let mut out = vec![0.0];
    let mut at = 0.0;
    for size in sizes {
        at += size;
        out.push(at);
    }
    out
}

impl Lines {
    /// The lines of a table in a box of this size. The columns share its width; the rows share its
    /// height, but none is lower than its texts.
    pub(super) fn new(table: &Table, size: [f32; 2], fonts: &Fonts) -> Lines {
        let widths = table.sizes(TableAxis::Columns);
        let share = size[0] / widths.iter().sum::<f32>().max(1.0);
        // Not wider or narrower because of what a sum of fractions leaves over.
        let share = if (share - 1.0).abs() * size[0] < SAME {
            1.0
        } else {
            share
        };
        let columns = edges(widths.iter().map(|w| w * share));
        let mut heights = table.sizes(TableAxis::Rows).to_vec();
        let mut tall = Vec::new();
        for at in table.all().cells() {
            let Some(cell) = table.cell(at).filter(|cell| !cell.text.is_empty()) else {
                continue;
            };
            let own = table.owner(at);
            let wide = columns[own.to[1] + 1] - columns[own.from[1]] - 2.0 * PAD;
            let need = high(&cell.text, style(table, at, fonts), wide) + 2.0 * PAD;
            if own.count(TableAxis::Rows) == 1 {
                heights[at[0]] = heights[at[0]].max(need);
            } else {
                tall.push((own, need));
            }
        }
        // What a cell over several rows needs more goes to the last of them.
        for (own, need) in tall {
            let have: f32 = heights[own.along(TableAxis::Rows)].iter().sum();
            heights[own.to[0]] += (need - have).max(0.0);
        }
        let sum: f32 = heights.iter().sum();
        let stretched = size[1] > sum + SAME;
        if stretched {
            for height in &mut heights {
                *height *= size[1] / sum;
            }
        }
        Lines {
            edges: [edges(heights), columns],
            stretched,
        }
    }

    pub(super) fn edges(&self, axis: TableAxis) -> &[f32] {
        &self.edges[axis as usize]
    }

    /// The width and the height of the table.
    pub(super) fn size(&self) -> [f32; 2] {
        [1, 0].map(|i| self.edges[i].last().copied().unwrap_or_default())
    }

    /// The box of some cells: left, top, width and height.
    pub(super) fn place(&self, range: CellRange) -> [f32; 4] {
        let [(top, bottom), (left, right)] =
            [0, 1].map(|i| (self.edges[i][range.from[i]], self.edges[i][range.to[i] + 1]));
        [left, top, right - left, bottom - top]
    }

    /// The row or column in which a place lies; beside the table, the nearest one.
    pub(super) fn line(&self, axis: TableAxis, at: f32) -> usize {
        let edges = self.edges(axis);
        let before = edges.partition_point(|edge| *edge <= at);
        before.clamp(1, edges.len() - 1) - 1
    }

    /// The number of the edge that is nearest to a place, and how far it is.
    pub(super) fn near(&self, axis: TableAxis, at: f32) -> (usize, f32) {
        let far = |edge: &f32| (edge - at).abs();
        let all = self.edges(axis).iter().map(far).enumerate();
        all.min_by(|a, b| a.1.total_cmp(&b.1)).unwrap_or_default()
    }

    /// Writes into the table the sizes with which it shows, so that it looks the same without its box.
    pub(super) fn settle(&self, table: &mut Table) {
        for axis in [TableAxis::Columns, TableAxis::Rows] {
            if axis == TableAxis::Rows && !self.stretched {
                continue;
            }
            for (at, ends) in self.edges(axis).windows(2).enumerate() {
                let size = ends[1] - ends[0];
                if (size - table.sizes(axis)[at]).abs() > 0.01 {
                    table.set_size(axis, at, size);
                }
            }
        }
    }
}

fn high(text: &str, style: TextStyle, wide: f32) -> f32 {
    // An empty line at the end has the height of a line.
    if text.ends_with('\n') {
        written_size(&format!("{text} "), style, Some(wide))[1]
    } else {
        written_size(text, style, Some(wide))[1]
    }
}

/// The size of a table that no box stretches.
pub(super) fn natural(table: &Table, fonts: &Fonts) -> [f32; 2] {
    let wide = table.sizes(TableAxis::Columns).iter().sum();
    Lines::new(table, [wide, 0.0], fonts).size()
}

/// The table and its size after its box was given another one. Columns take their share of the width,
/// rows that of the height as far as their texts let them.
pub(super) fn fitted(table: &Table, size: [f32; 2], fonts: &Fonts) -> (Table, [f32; 2]) {
    let mut out = table.clone();
    let lines = Lines::new(table, size, fonts);
    lines.settle(&mut out);
    let high = lines.size()[1];
    if size[1] + SAME < high {
        for (at, least) in table.sizes(TableAxis::Rows).iter().enumerate() {
            out.set_size(TableAxis::Rows, at, least * size[1] / high);
        }
    }
    let size = natural(&out, fonts);
    (out, size)
}
