//! A map of tiles as one figure.

use std::sync::Arc;

use super::Picture;
use crate::draw::flat::Edge;
use crate::error::{SceneError, check};

/// The most cells of [`Tiles`].
pub const MAX_TILES: usize = 4_194_304;

/// Cells in rows that show parts of one picture. Only what the view shows costs time, so that a map
/// may be large.
#[derive(Clone, PartialEq)]
pub struct Tiles {
    picture: Arc<Picture>,
    /// Width and height of a tile in the picture.
    tile: [u32; 2],
    /// How many tiles stand side by side in the picture.
    across: u32,
    size: [u32; 2],
    cells: Vec<u32>,
    /// Width and height of a cell in the scene.
    cell: [f32; 2],
    /// The sides of opaque cells at each line between two rows, and between two columns.
    sides: [Vec<Vec<Side>>; 2],
}

/// A straight part of the surface of opaque cells.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Side {
    /// The first and the last cell along the line, with one more where the opaque cells go on.
    from: u32,
    to: u32,
    /// Whether the opaque cells lie after the line, and not before it.
    after: bool,
}

/// The sides at the lines between `count` rows of `long` cells.
fn sides(count: u32, long: u32, opaque: impl Fn(i64, i64) -> bool) -> Vec<Vec<Side>> {
    let side = |line: i64, at: i64| {
        let (before, after) = (opaque(line - 1, at), opaque(line, at));
        (before != after).then_some(after)
    };
    let of_line = |line: i64| {
        let mut found: Vec<Side> = Vec::new();
        let mut last = None;
        for at in 0..i64::from(long) {
            let own = side(line, at);
            if let Some(after) = own {
                let row = if after { line } else { line - 1 };
                let more = |at: i64| u32::from(opaque(row, at));
                let to = at as u32 + 1 + more(at + 1);
                match found.last_mut() {
                    Some(open) if last == own => open.to = to,
                    _ => found.push(Side {
                        from: at as u32 - more(at - 1),
                        to,
                        after,
                    }),
                }
            }
            last = own;
        }
        found
    };
    (0..=i64::from(count)).map(of_line).collect()
}

impl std::fmt::Debug for Tiles {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Tiles({} x {})", self.size[0], self.size[1])
    }
}

/// How a tile lies in its cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Lies {
    /// Left and top of its part of the picture.
    pub(crate) part: [u32; 2],
    /// Left and right, top and bottom, and x and y are changed; the last one first.
    pub(crate) mirrored: bool,
    pub(crate) upside_down: bool,
    pub(crate) swapped: bool,
}

const PICTURE: u32 = (1 << 28) - 1;

impl Tiles {
    /// A map of `size` cells of `cell` units, whose picture holds tiles of `tile` pixels side by
    /// side. A cell is 0 if it is empty, else the number of its tile from 1. Bit 31 changes left
    /// and right, bit 30 top and bottom, and bit 29, which comes first, x and y. This is the form of
    /// the editor *Tiled* and of the layers of `rune-kit-extended-sim`. Numbers beyond the picture
    /// are refused.
    pub fn new(
        picture: Arc<Picture>,
        tile: [u32; 2],
        size: [u32; 2],
        cells: Vec<u32>,
        cell: [f32; 2],
    ) -> Result<Tiles, SceneError> {
        let refuse = |reason| Err(SceneError::BadShape { reason });
        check(&cell, "a map of tiles")?;
        if !cell.iter().all(|n| *n > 0.0) {
            return refuse("a figure needs a size above zero");
        }
        check(
            &[cell[0] * size[0] as f32, cell[1] * size[1] as f32],
            "a map of tiles",
        )?;
        if cells.len() > MAX_TILES {
            let (what, limit) = ("tiles", MAX_TILES);
            return Err(SceneError::TooMany { what, limit });
        }
        if size.contains(&0) || cells.len() as u64 != u64::from(size[0]) * u64::from(size[1]) {
            return refuse("a map needs one number for each cell");
        }
        let [wide, high] = picture.size();
        let (Some(across), Some(down)) = (wide.checked_div(tile[0]), high.checked_div(tile[1]))
        else {
            return refuse("a tile needs a size above zero");
        };
        let count = across.saturating_mul(down);
        if cells.iter().any(|cell| cell & PICTURE > count) {
            return refuse("the picture has no such tile");
        }
        Ok(Tiles {
            picture,
            tile,
            across,
            size,
            cells,
            cell,
            sides: [Vec::new(), Vec::new()],
        })
    }

    /// Says through which cells light cannot pass, by their numbers as given. It needs an object
    /// that [casts shadows](super::Object2::casting).
    pub fn opaque(mut self, opaque: impl FnMut(u32) -> bool) -> Tiles {
        let opaque: Vec<bool> = self.cells.iter().copied().map(opaque).collect();
        let of = |x, y| {
            let at = self.index([x, y]).and_then(|at| opaque.get(at));
            at.copied().unwrap_or(false)
        };
        let [wide, high] = self.size;
        self.sides = [
            sides(high, wide, |line, at| of(at, line)),
            sides(wide, high, of),
        ];
        self
    }

    /// Columns and rows.
    pub fn size(&self) -> [u32; 2] {
        self.size
    }

    /// Width and height of a cell in the scene.
    pub fn cell(&self) -> [f32; 2] {
        self.cell
    }

    pub(crate) fn picture(&self) -> &Arc<Picture> {
        &self.picture
    }

    pub(crate) fn tile(&self) -> [u32; 2] {
        self.tile
    }

    /// Right and bottom in the scene, from the left top corner.
    pub(crate) fn end(&self) -> [f32; 2] {
        [
            self.cell[0] * self.size[0] as f32,
            self.cell[1] * self.size[1] as f32,
        ]
    }

    fn index(&self, [x, y]: [i64; 2]) -> Option<usize> {
        let [wide, high] = self.size.map(i64::from);
        let inside = (0..wide).contains(&x) && (0..high).contains(&y);
        inside.then(|| (y * wide + x) as usize)
    }

    /// How the tile of a cell lies, if there is one.
    pub(crate) fn lies(&self, cell: [i64; 2]) -> Option<Lies> {
        let own = self
            .index(cell)
            .and_then(|at| self.cells.get(at))
            .copied()?;
        let number = (own & PICTURE).checked_sub(1)?;
        let (x, y) = (number % self.across, number / self.across);
        Some(Lies {
            part: [x * self.tile[0], y * self.tile[1]],
            mirrored: own & (1 << 31) > 0,
            upside_down: own & (1 << 30) > 0,
            swapped: own & (1 << 29) > 0,
        })
    }

    /// What stops the light of a lamp at a place that reaches this far. The first opaque cell on the
    /// way is lit, so that a wall shows, and the light ends behind it.
    pub(crate) fn blocks(&self, lamp: [f32; 2], far: f32) -> impl Iterator<Item = Edge> {
        let around = [lamp[0] - far, lamp[1] - far, lamp[0] + far, lamp[1] + far];
        let [columns, rows] = self.range(around);
        let [wide, high] = self.cell;
        let of = move |axis: usize, range: std::ops::Range<i64>, along: std::ops::Range<i64>| {
            let (own, size) = if axis == 0 {
                (lamp[1], high)
            } else {
                (lamp[0], wide)
            };
            let lines = self.sides.get(axis).map(Vec::as_slice).unwrap_or_default();
            let first = range.start as usize;
            let last = (range.end as usize + 1).min(lines.len());
            let lines = lines.get(first..last).unwrap_or_default();
            lines
                .iter()
                .zip(range.start..)
                .flat_map(move |(sides, line)| {
                    let along = along.clone();
                    let from = sides.partition_point(|side| i64::from(side.to) <= along.start);
                    let near = sides.get(from..).unwrap_or_default().iter();
                    let near = near.take_while(move |side| i64::from(side.from) < along.end);
                    near.filter_map(move |side| {
                        // Seen from within the cells it stops nothing.
                        let at = line as f32 * size;
                        let seen = if side.after { own < at } else { own > at };
                        let behind = at + if side.after { size } else { -size };
                        let (from, to) = (side.from as f32, side.to as f32);
                        seen.then_some(if axis == 0 {
                            [[from * wide, behind], [to * wide, behind]]
                        } else {
                            [[behind, from * high], [behind, to * high]]
                        })
                    })
                })
        };
        of(0, rows.clone(), columns.clone()).chain(of(1, columns, rows))
    }

    /// The cells that a box of left, top, right and bottom meets.
    pub(crate) fn range(&self, [left, top, right, bottom]: [f32; 4]) -> [std::ops::Range<i64>; 2] {
        let range = |low: f32, high: f32, cell: f32, count: u32| {
            let count = i64::from(count);
            let first = ((low / cell).floor() as i64).clamp(0, count);
            first
                ..((high / cell).floor() as i64)
                    .saturating_add(1)
                    .clamp(first, count)
        };
        [
            range(left, right, self.cell[0], self.size[0]),
            range(top, bottom, self.cell[1], self.size[1]),
        ]
    }
}
