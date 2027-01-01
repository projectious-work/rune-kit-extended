//! Ways over a grid of cells.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use super::NoPath;
use crate::SimError;

/// The most cells of a [`PathGrid`].
pub const MAX_CELLS: u32 = 4_194_304;

/// A cell by column and row, from 0.
pub type Cell = [u32; 2];

/// To which neighbors a walker can go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Steps {
    /// Left, right, up and down.
    Straight,
    /// Also across, unless one of the two cells beside is blocked.
    Diagonal,
}

/// The way from one cell to another, both included.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GridPath {
    /// The cells in order.
    pub cells: Vec<Cell>,
    /// What it costs: 10 for a straight step and 14 for one across, times the cost of the cell entered.
    pub cost: u64,
}

/// What it costs to enter each cell.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PathGrid {
    width: u32,
    height: u32,
    costs: Vec<u8>,
}

const STRAIGHT: u64 = 10;
const ACROSS: u64 = 14;
/// Straight ones first.
const WAYS: [(i32, i32); 8] = [
    (1, 0),
    (0, 1),
    (-1, 0),
    (0, -1),
    (1, 1),
    (-1, 1),
    (-1, -1),
    (1, -1),
];

impl PathGrid {
    /// A grid whose cells all cost 1.
    pub fn new(width: u32, height: u32) -> Result<PathGrid, SimError> {
        let count = count(width, height)?;
        Ok(PathGrid {
            width,
            height,
            costs: vec![1; count],
        })
    }

    /// A grid from the cost of each cell, row by row. 0 blocks a cell.
    pub fn from_costs(width: u32, height: u32, costs: Vec<u8>) -> Result<PathGrid, SimError> {
        if costs.len() != count(width, height)? {
            let what = "number of costs";
            return Err(SimError::InvalidNumber { what });
        }
        Ok(PathGrid {
            width,
            height,
            costs,
        })
    }

    /// Columns and rows.
    pub fn size(&self) -> [u32; 2] {
        [self.width, self.height]
    }

    /// The cost of a cell. 0 is blocked, as is everything outside.
    pub fn cost(&self, cell: Cell) -> u8 {
        let index = self.index(cell);
        index
            .and_then(|at| self.costs.get(at))
            .copied()
            .unwrap_or(0)
    }

    /// Changes the cost of a cell; 0 blocks it. Says whether the grid has the cell.
    pub fn set(&mut self, cell: Cell, cost: u8) -> bool {
        let own = self.index(cell).and_then(|at| self.costs.get_mut(at));
        own.map(|own| *own = cost).is_some()
    }

    pub(super) fn index(&self, [x, y]: Cell) -> Option<usize> {
        (x < self.width && y < self.height).then(|| y as usize * self.width as usize + x as usize)
    }

    pub(super) fn cell(&self, index: usize) -> Cell {
        let index = index as u32;
        [index % self.width, index / self.width]
    }

    pub(super) fn cost_at(&self, index: usize) -> u64 {
        u64::from(self.costs.get(index).copied().unwrap_or(0))
    }

    pub(super) fn cells(&self) -> usize {
        self.costs.len()
    }

    /// The open neighbors of a cell with the length of the step.
    pub(super) fn around(
        &self,
        [x, y]: Cell,
        steps: Steps,
    ) -> impl Iterator<Item = (usize, u64)> + '_ {
        let ways = match steps {
            Steps::Straight => 4,
            Steps::Diagonal => 8,
        };
        WAYS.into_iter().take(ways).filter_map(move |(dx, dy)| {
            let (to_x, to_y) = (x.checked_add_signed(dx)?, y.checked_add_signed(dy)?);
            if self.cost([to_x, to_y]) == 0 {
                return None;
            }
            let across = dx != 0 && dy != 0;
            if across && (self.cost([to_x, y]) == 0 || self.cost([x, to_y]) == 0) {
                return None;
            }
            let long = if across { ACROSS } else { STRAIGHT };
            Some((self.index([to_x, to_y])?, long))
        })
    }

    /// The cheapest way (*A\**).
    pub fn find(&self, from: Cell, to: Cell, steps: Steps) -> Result<GridPath, NoPath> {
        let (Some(start), Some(end)) = (self.index(from), self.index(to)) else {
            return Err(NoPath::Outside);
        };
        if self.cost(from) == 0 || self.cost(to) == 0 {
            return Err(NoPath::Outside);
        }
        let left = |index: usize| {
            let [x, y] = self.cell(index);
            let (dx, dy) = (u64::from(x.abs_diff(to[0])), u64::from(y.abs_diff(to[1])));
            match steps {
                Steps::Straight => STRAIGHT * (dx + dy),
                Steps::Diagonal => STRAIGHT * dx.abs_diff(dy) + ACROSS * dx.min(dy),
            }
        };
        // The cost so far plus one, so that 0 is a cell not seen, and where it came from.
        let mut seen: Vec<u64> = vec![0; self.cells()];
        let mut came: Vec<u32> = vec![0; self.cells()];
        let mut open = BinaryHeap::new();
        if let Some(first) = seen.get_mut(start) {
            *first = 1;
        }
        open.push(Reverse((left(start), left(start), start)));
        while let Some(Reverse((all, ahead, at))) = open.pop() {
            let so_far = all - ahead;
            if at == end {
                return Ok(GridPath {
                    cells: self.back(&came, start, end),
                    cost: so_far,
                });
            }
            if seen.get(at).is_some_and(|own| *own < so_far + 1) {
                continue;
            }
            for (next, long) in self.around(self.cell(at), steps) {
                let cost = so_far + long * self.cost_at(next);
                let (Some(own), Some(from)) = (seen.get_mut(next), came.get_mut(next)) else {
                    continue;
                };
                if *own == 0 || cost + 1 < *own {
                    *own = cost + 1;
                    *from = at as u32;
                    let ahead = left(next);
                    open.push(Reverse((cost + ahead, ahead, next)));
                }
            }
        }
        Err(NoPath::Unreachable)
    }

    fn back(&self, came: &[u32], start: usize, end: usize) -> Vec<Cell> {
        let mut cells = vec![self.cell(end)];
        let mut at = end;
        while at != start {
            at = came.get(at).map_or(start, |from| *from as usize);
            cells.push(self.cell(at));
        }
        cells.reverse();
        cells
    }

    /// Whether a straight line between the middles of two cells meets only cells that cost as much
    /// as the first one.
    pub fn sees(&self, from: Cell, to: Cell) -> bool {
        let cost = self.cost(from);
        if cost == 0 || self.cost(to) != cost {
            return false;
        }
        let same = |x: i64, y: i64| {
            let cell = u32::try_from(x).ok().zip(u32::try_from(y).ok());
            cell.is_some_and(|(x, y)| self.cost([x, y]) == cost)
        };
        let [mut x, mut y] = from.map(i64::from);
        let [end_x, end_y] = to.map(i64::from);
        let (wide, high) = ((end_x - x).abs(), (end_y - y).abs());
        let (step_x, step_y) = ((end_x - x).signum(), (end_y - y).signum());
        // How far the next border to the side is ahead of the next one up or down.
        let (mut done_x, mut done_y) = (0, 0);
        while done_x < wide || done_y < high {
            let side = (1 + 2 * done_x) * high;
            let along = (1 + 2 * done_y) * wide;
            match side.cmp(&along) {
                std::cmp::Ordering::Less => {
                    x += step_x;
                    done_x += 1;
                }
                std::cmp::Ordering::Greater => {
                    y += step_y;
                    done_y += 1;
                }
                // Exactly through a corner, which both cells beside it must leave free.
                std::cmp::Ordering::Equal => {
                    if !same(x + step_x, y) || !same(x, y + step_y) {
                        return false;
                    }
                    (x, y) = (x + step_x, y + step_y);
                    (done_x, done_y) = (done_x + 1, done_y + 1);
                }
            }
            if !same(x, y) {
                return false;
            }
        }
        true
    }

    /// Leaves out the cells of a way between which a walker can go straight, in any direction.
    pub fn straighten(&self, cells: &[Cell]) -> Vec<Cell> {
        let Some(first) = cells.first() else {
            return Vec::new();
        };
        let mut kept = vec![*first];
        let mut from = *first;
        for pair in cells.windows(2) {
            let [before, next] = pair else { continue };
            if *before != from && !self.sees(from, *next) {
                kept.push(*before);
                from = *before;
            }
        }
        if let Some(last) = cells.last().filter(|_| cells.len() > 1) {
            kept.push(*last);
        }
        kept
    }
}

fn count(width: u32, height: u32) -> Result<usize, SimError> {
    let count = u64::from(width) * u64::from(height);
    if count == 0 {
        let what = "size of the grid";
        return Err(SimError::InvalidNumber { what });
    }
    if count > u64::from(MAX_CELLS) {
        return Err(SimError::LimitExceeded {
            what: "cells",
            limit: u64::from(MAX_CELLS),
        });
    }
    Ok(count as usize)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Random;

    /// `#` is blocked, a digit costs that much, everything else 1.
    fn grid(rows: &[&str]) -> PathGrid {
        let costs = rows.iter().flat_map(|row| row.chars());
        let costs = costs.map(|c| match c {
            '#' => 0,
            c => c.to_digit(10).unwrap_or(1) as u8,
        });
        let (width, height) = (rows[0].len() as u32, rows.len() as u32);
        PathGrid::from_costs(width, height, costs.collect()).unwrap()
    }

    #[test]
    fn way001_the_way_goes_around_walls_and_not_across_their_corners() {
        let g = grid(&["...", ".#.", "..."]);
        let way = g.find([0, 1], [2, 1], Steps::Diagonal).unwrap();
        assert_eq!((way.cells.len(), way.cost), (5, 40));
        assert_eq!(way.cells.first(), Some(&[0, 1]));
        assert_eq!(way.cells.last(), Some(&[2, 1]));
        let open = grid(&["...", "...", "..."]);
        let across = open.find([0, 0], [2, 2], Steps::Diagonal).unwrap();
        assert_eq!((across.cells.len(), across.cost), (3, 28));
        let stays = open.find([1, 1], [1, 1], Steps::Straight).unwrap();
        assert_eq!((stays.cells, stays.cost), (vec![[1, 1]], 0));
    }

    #[test]
    fn way002_dear_ground_is_avoided_when_a_detour_is_cheaper() {
        let swamp = grid(&["...", "191", "..."]);
        let way = swamp.find([0, 1], [2, 1], Steps::Straight).unwrap();
        assert_eq!(way.cost, 40);
        let mud = grid(&["...", "121", "..."]);
        assert_eq!(mud.find([0, 1], [2, 1], Steps::Straight).unwrap().cost, 30);
    }

    #[test]
    fn way003_no_way_says_why() {
        let g = grid(&[".#.", ".#."]);
        let find = |from, to| g.find(from, to, Steps::Diagonal).unwrap_err();
        assert_eq!(find([0, 0], [2, 0]), NoPath::Unreachable);
        assert_eq!(find([0, 0], [1, 0]), NoPath::Outside);
        assert_eq!(find([0, 0], [9, 9]).code(), "outside");
        assert_eq!(PathGrid::new(0, 4).unwrap_err().code(), "invalid_number");
        let huge = PathGrid::new(u32::MAX, u32::MAX).unwrap_err();
        assert_eq!(huge.code(), "limit_exceeded");
        assert!(PathGrid::from_costs(2, 2, vec![1]).is_err());
    }

    /// The cheapest cost by going through all cells again and again.
    fn slow(g: &PathGrid, from: Cell, to: Cell) -> Option<u64> {
        let mut best = vec![u64::MAX; g.cells()];
        best[g.index(from)?] = 0;
        for _ in 0..g.cells() {
            for at in 0..g.cells() {
                if best[at] == u64::MAX {
                    continue;
                }
                for (next, long) in g.around(g.cell(at), Steps::Diagonal) {
                    best[next] = best[next].min(best[at] + long * g.cost_at(next));
                }
            }
        }
        Some(best[g.index(to)?]).filter(|cost| *cost != u64::MAX)
    }

    #[test]
    fn way001_every_way_is_the_cheapest_one() {
        let mut random = Random::new(5);
        for _ in 0..60 {
            let costs = (0..80).map(|_| random.below(5) as u8).collect();
            let mut g = PathGrid::from_costs(10, 8, costs).unwrap();
            g.set([0, 0], 1);
            g.set([9, 7], 1);
            let found = g.find([0, 0], [9, 7], Steps::Diagonal).ok();
            assert_eq!(found.as_ref().map(|way| way.cost), slow(&g, [0, 0], [9, 7]));
            let Some(way) = found else { continue };
            let short = g.straighten(&way.cells);
            assert!(short.len() <= way.cells.len());
            assert_eq!(
                (short.first(), short.last()),
                (way.cells.first(), way.cells.last())
            );
        }
    }

    #[test]
    fn way004_a_way_becomes_straight_where_nothing_is_between() {
        let g = grid(&[".......", "...#...", "......."]);
        let way = g.find([0, 1], [6, 1], Steps::Diagonal).unwrap();
        let short = g.straighten(&way.cells);
        assert!(short.len() < way.cells.len(), "{short:?}");
        for pair in short.windows(2) {
            let near = pair[0][0].abs_diff(pair[1][0]) <= 1 && pair[0][1].abs_diff(pair[1][1]) <= 1;
            assert!(near || g.sees(pair[0], pair[1]), "{pair:?}");
        }
        assert!(!g.sees([0, 1], [6, 1]));
        assert!(g.sees([0, 0], [6, 0]) && g.sees([6, 0], [0, 0]));
        // Through the corner of a wall.
        assert!(!g.sees([2, 1], [3, 0]));
        assert!(g.straighten(&[]).is_empty());
    }
}
