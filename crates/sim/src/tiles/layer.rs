//! Tiles, what they mean, and layers of them.

use std::collections::BTreeMap;

use crate::SimError;

/// The most cells of a [`TileLayer`].
pub const MAX_TILES: u32 = 4_194_304;

/// A tile: the number of its picture, and whether it is mirrored. In one number as *Tiled* stores it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct Tile(u32);

const ACROSS: u32 = 1 << 31;
const DOWN: u32 = 1 << 30;
const SWAPPED: u32 = 1 << 29;
/// The bits of the picture, without one that *Tiled* uses for maps of hexagons.
const PICTURE: u32 = (1 << 28) - 1;

impl Tile {
    /// The tile with this picture, counted from 0 and row by row. Larger numbers than 268,435,454
    /// become that one.
    pub fn new(picture: u32) -> Tile {
        Tile(picture.min(PICTURE - 1) + 1)
    }

    /// From the form in one number; 0 is no tile.
    pub fn from_raw(raw: u32) -> Option<Tile> {
        let raw = raw & (ACROSS | DOWN | SWAPPED | PICTURE);
        (raw & PICTURE > 0).then_some(Tile(raw))
    }

    /// The form in one number: the picture plus 1, bit 31 for left and right changed, bit 30 for top
    /// and bottom, and bit 29 for x and y, which comes first.
    pub fn raw(self) -> u32 {
        self.0
    }

    /// The number of the picture.
    pub fn picture(self) -> u32 {
        (self.0 & PICTURE) - 1
    }

    /// The same tile with left and right changed.
    pub fn mirrored(self) -> Tile {
        Tile(self.0 ^ ACROSS)
    }

    /// The same tile a quarter turn further, clockwise.
    pub fn turned(self) -> Tile {
        let bits = self.0;
        let (across, down) = (bits & ACROSS > 0, bits & DOWN > 0);
        let bit = |on: bool, bit: u32| if on { bit } else { 0 };
        let rest = (bits & (PICTURE | SWAPPED)) ^ SWAPPED;
        Tile(rest | bit(!down, ACROSS) | bit(across, DOWN))
    }
}

/// What a tile means.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TileKind {
    /// Whether bodies cannot enter it.
    pub solid: bool,
    /// Whether light cannot pass it.
    pub opaque: bool,
    /// What it costs to walk over it; 0 blocks the way.
    pub cost: u8,
}

impl Default for TileKind {
    fn default() -> TileKind {
        TileKind {
            solid: false,
            opaque: false,
            cost: 1,
        }
    }
}

/// What the tiles mean, by picture. A tile without an entry is free ground.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TileSet(BTreeMap<u32, TileKind>);

impl TileSet {
    /// Says what the tiles with this picture mean.
    pub fn set(&mut self, picture: u32, kind: TileKind) -> Result<(), SimError> {
        const MOST: usize = 65_536;
        if self.0.len() >= MOST && !self.0.contains_key(&picture) {
            let (what, limit) = ("kinds of tiles", MOST as u64);
            return Err(SimError::LimitExceeded { what, limit });
        }
        self.0.insert(picture, kind);
        Ok(())
    }

    /// What a tile means.
    pub fn kind(&self, tile: Tile) -> TileKind {
        self.0.get(&tile.picture()).copied().unwrap_or_default()
    }
}

/// Cells in rows, each with a tile or empty.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TileLayer {
    /// Its name.
    pub name: String,
    width: u32,
    height: u32,
    cells: Vec<u32>,
}

impl TileLayer {
    /// An empty layer.
    pub fn new(name: impl Into<String>, width: u32, height: u32) -> Result<TileLayer, SimError> {
        let count = count(width, height)?;
        TileLayer::from_raw(name, width, height, vec![0; count])
    }

    /// A layer from its cells in the form of [`Tile::raw`], row by row.
    pub fn from_raw(
        name: impl Into<String>,
        width: u32,
        height: u32,
        mut cells: Vec<u32>,
    ) -> Result<TileLayer, SimError> {
        if cells.len() != count(width, height)? {
            let what = "number of cells";
            return Err(SimError::InvalidNumber { what });
        }
        for cell in &mut cells {
            *cell = Tile::from_raw(*cell).map_or(0, Tile::raw);
        }
        Ok(TileLayer {
            name: name.into(),
            width,
            height,
            cells,
        })
    }

    /// Columns and rows.
    pub fn size(&self) -> [u32; 2] {
        [self.width, self.height]
    }

    /// All cells in the form of [`Tile::raw`], row by row, such as for drawing them.
    pub fn raw(&self) -> &[u32] {
        &self.cells
    }

    fn index(&self, [x, y]: [u32; 2]) -> Option<usize> {
        (x < self.width && y < self.height).then(|| y as usize * self.width as usize + x as usize)
    }

    /// The tile of a cell. Outside the layer there is none.
    pub fn get(&self, cell: [u32; 2]) -> Option<Tile> {
        let own = self.index(cell).and_then(|at| self.cells.get(at));
        own.copied().and_then(Tile::from_raw)
    }

    /// Changes a cell. Says whether the layer has it.
    pub fn set(&mut self, cell: [u32; 2], tile: Option<Tile>) -> bool {
        let own = self.index(cell).and_then(|at| self.cells.get_mut(at));
        own.map(|own| *own = tile.map_or(0, Tile::raw)).is_some()
    }

    /// The cells with a tile.
    pub fn tiles(&self) -> impl Iterator<Item = ([u32; 2], Tile)> + '_ {
        let width = self.width;
        (0_u32..).zip(&self.cells).filter_map(move |(at, raw)| {
            let tile = Tile::from_raw(*raw)?;
            Some(([at % width, at / width], tile))
        })
    }

    /// What it costs to enter each cell, row by row, such as for a grid of the module `navigation`.
    /// An empty cell costs `empty`.
    pub fn costs(&self, set: &TileSet, empty: u8) -> Vec<u8> {
        let cost = |raw: &u32| Tile::from_raw(*raw).map_or(empty, |tile| set.kind(tile).cost);
        self.cells.iter().map(cost).collect()
    }

    /// Covers the cells whose tile fits with few rectangles: left, top, width and height in cells.
    /// Made for bodies, because many small ones side by side cost time and let things catch on them.
    pub fn boxes(&self, mut fits: impl FnMut(Tile) -> bool) -> Vec<[u32; 4]> {
        let mut free: Vec<bool> = self
            .cells
            .iter()
            .map(|raw| Tile::from_raw(*raw).is_some_and(&mut fits))
            .collect();
        let mut found = Vec::new();
        for y in 0..self.height {
            for x in 0..self.width {
                let row = |y: u32, wide: u32| {
                    let first = self.index([x, y])?;
                    Some(first..first + wide as usize)
                };
                let all = |free: &[bool], y: u32, wide: u32| {
                    let cells = row(y, wide).and_then(|row| free.get(row));
                    cells.is_some_and(|cells| cells.iter().all(|own| *own))
                };
                if !all(&free, y, 1) {
                    continue;
                }
                let right = (x + 1..self.width).take_while(|right| {
                    let own = self.index([*right, y]).and_then(|at| free.get(at));
                    own.copied().unwrap_or(false)
                });
                let wide = 1 + right.count() as u32;
                let below = (y + 1..self.height).take_while(|y| all(&free, *y, wide));
                let high = 1 + below.count() as u32;
                for y in y..y + high {
                    if let Some(cells) = row(y, wide).and_then(|row| free.get_mut(row)) {
                        cells.fill(false);
                    }
                }
                found.push([x, y, wide, high]);
            }
        }
        found
    }
}

fn count(width: u32, height: u32) -> Result<usize, SimError> {
    let count = u64::from(width) * u64::from(height);
    if count == 0 {
        let what = "size of the layer";
        return Err(SimError::InvalidNumber { what });
    }
    if count > u64::from(MAX_TILES) {
        let (what, limit) = ("tiles", u64::from(MAX_TILES));
        return Err(SimError::LimitExceeded { what, limit });
    }
    Ok(count as usize)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Random;

    #[test]
    fn tlm001_a_tile_keeps_its_picture_and_its_turn() {
        let tile = Tile::new(41);
        assert_eq!((tile.picture(), tile.raw()), (41, 42));
        assert_eq!(Tile::from_raw(0), None);
        assert_eq!(Tile::from_raw(ACROSS), None, "mirrored nothing");
        assert_eq!(tile.mirrored().mirrored(), tile);
        // As Tiled writes a tile turned to the right: x and y changed, then left and right.
        assert_eq!(tile.turned().raw(), 42 | SWAPPED | ACROSS);
        assert_eq!(tile.turned().turned().raw(), 42 | ACROSS | DOWN);
        assert_eq!(tile.turned().turned().turned().turned(), tile);
        assert_eq!(tile.turned().picture(), 41);
        assert_eq!(Tile::new(u32::MAX).picture(), PICTURE - 1);
    }

    #[test]
    fn tlm002_cells_outside_have_no_tile() {
        let mut layer = TileLayer::new("a", 3, 2).unwrap();
        assert!(layer.set([2, 1], Some(Tile::new(0))));
        assert!(!layer.set([3, 0], Some(Tile::new(0))));
        assert_eq!(layer.get([2, 1]), Some(Tile::new(0)));
        assert_eq!(layer.get([0, 2]), None);
        assert_eq!(layer.tiles().collect::<Vec<_>>(), [([2, 1], Tile::new(0))]);
        assert_eq!(
            TileLayer::new("a", 0, 2).unwrap_err().code(),
            "invalid_number"
        );
        assert_eq!(
            TileLayer::new("a", 9_999, 9_999).unwrap_err().code(),
            "limit_exceeded"
        );
        assert!(TileLayer::from_raw("a", 2, 2, vec![0; 3]).is_err());
        let mut set = TileSet::default();
        let cost = TileKind {
            cost: 0,
            ..TileKind::default()
        };
        set.set(0, cost).unwrap();
        assert_eq!(layer.costs(&set, 3), [3, 3, 3, 3, 3, 0]);
    }

    #[test]
    fn tlm003_boxes_cover_each_solid_cell_once() {
        let mut random = Random::new(2);
        for _ in 0..50 {
            let cells = (0..108).map(|_| random.below(3) as u32).collect();
            let layer = TileLayer::from_raw("a", 12, 9, cells).unwrap();
            let solid = Tile::new(1);
            let boxes = layer.boxes(|tile| tile == solid);
            let mut covered = [0_u8; 108];
            for [x, y, wide, high] in &boxes {
                for y in *y..y + high {
                    for x in *x..x + wide {
                        covered[(y * 12 + x) as usize] += 1;
                    }
                }
            }
            for (at, count) in covered.into_iter().enumerate() {
                assert_eq!(count, u8::from(layer.raw()[at] == solid.raw()));
            }
            assert!(boxes.len() <= layer.tiles().count());
        }
        let full = TileLayer::from_raw("a", 1_000, 1_000, vec![1; 1_000_000]).unwrap();
        assert_eq!(full.boxes(|_| true), [[0, 0, 1_000, 1_000]]);
    }
}
