//! The way to one target from everywhere.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use super::{Cell, PathGrid, Steps};

/// How far each cell is from the nearest target. Many walkers with the same target share one, each
/// asking only for its next cell.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DistanceField {
    size: [u32; 2],
    /// Per cell the distance plus one and the next cell. 0 is a cell from which no way leads here.
    cells: Vec<(u64, u32)>,
}

impl DistanceField {
    /// The distances to the nearest of `targets`. Blocked targets do not count.
    pub fn new(
        grid: &PathGrid,
        targets: impl IntoIterator<Item = Cell>,
        steps: Steps,
    ) -> DistanceField {
        let mut cells = vec![(0_u64, 0_u32); grid.cells()];
        let mut open = BinaryHeap::new();
        for target in targets {
            let index = grid.index(target).filter(|_| grid.cost(target) > 0);
            if let Some(own) = index.and_then(|at| cells.get_mut(at).zip(Some(at))) {
                let ((distance, next), at) = own;
                if *distance == 0 {
                    (*distance, *next) = (1, at as u32);
                    open.push(Reverse((0_u64, at)));
                }
            }
        }
        while let Some(Reverse((so_far, at))) = open.pop() {
            if cells.get(at).is_some_and(|(own, _)| *own < so_far + 1) {
                continue;
            }
            // A walker goes the other way and pays for entering this cell.
            let enter = grid.cost_at(at);
            for (from, long) in grid.around(grid.cell(at), steps) {
                let cost = so_far + long * enter;
                if let Some((own, next)) = cells.get_mut(from)
                    && (*own == 0 || cost + 1 < *own)
                {
                    (*own, *next) = (cost + 1, at as u32);
                    open.push(Reverse((cost, from)));
                }
            }
        }
        DistanceField {
            size: grid.size(),
            cells,
        }
    }

    fn own(&self, [x, y]: Cell) -> Option<(u64, u32)> {
        let [width, height] = self.size;
        if x >= width || y >= height {
            return None;
        }
        let at = y as usize * width as usize + x as usize;
        self.cells.get(at).copied().filter(|(own, _)| *own > 0)
    }

    /// What the way from here costs, as in [`GridPath::cost`](super::GridPath::cost).
    pub fn cost(&self, cell: Cell) -> Option<u64> {
        self.own(cell).map(|(own, _)| own - 1)
    }

    /// The next cell on the way; the same cell at a target. `None` where no way leads to one.
    pub fn next(&self, cell: Cell) -> Option<Cell> {
        let width = self.size[0];
        self.own(cell).map(|(_, next)| [next % width, next / width])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Random;

    #[test]
    fn nav010_every_cell_knows_its_cheapest_way() {
        let mut random = Random::new(9);
        let costs = (0..400).map(|_| random.below(6) as u8).collect();
        let mut grid = PathGrid::from_costs(20, 20, costs).unwrap();
        grid.set([3, 4], 2);
        let field = DistanceField::new(&grid, [[3, 4]], Steps::Diagonal);
        for at in 0..400 {
            let cell = grid.cell(at);
            let found = grid.find(cell, [3, 4], Steps::Diagonal).ok();
            assert_eq!(field.cost(cell), found.map(|way| way.cost), "{cell:?}");
        }
        let mut walker = (0..400)
            .map(|at| grid.cell(at))
            .filter(|cell| field.cost(*cell).is_some())
            .max_by_key(|cell| field.cost(*cell))
            .unwrap();
        for _ in 0..400 {
            walker = field.next(walker).unwrap();
        }
        assert_eq!(walker, [3, 4]);
    }

    #[test]
    fn nav011_the_nearest_target_wins_and_blocked_ones_do_not_count() {
        let mut grid = PathGrid::new(9, 1).unwrap();
        grid.set([4, 0], 0);
        let field = DistanceField::new(&grid, [[0, 0], [3, 0], [4, 0], [99, 0]], Steps::Straight);
        assert_eq!(field.cost([2, 0]), Some(10));
        assert_eq!(field.next([2, 0]), Some([3, 0]));
        assert_eq!(field.cost([6, 0]), None, "behind the wall");
        assert_eq!(field.next([99, 0]), None);
    }
}
