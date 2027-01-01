//! Boxes within boxes over many small things, to find what lies on a ray or in a view.

use glam::Vec3;

/// The lowest and the highest corner of a box.
pub(crate) type Box3 = [Vec3; 2];

/// Things in one of the smallest boxes.
const LEAF: usize = 16;
/// Boxes in a box of the next level.
const WIDE: usize = 8;
/// The level whose boxes are the blocks that a view shows or leaves out.
const BLOCKS: usize = 2;

/// Things in an order in which neighbours follow each other, with the boxes around them.
#[derive(Clone, Debug)]
pub(crate) struct Tree {
    pub(crate) order: Vec<u32>,
    /// From the smallest boxes to the one around everything.
    levels: Vec<Vec<Box3>>,
}

/// Spreads ten bits so that two free ones follow each.
fn spread_bits(mut n: u32) -> u32 {
    n = (n | n << 16) & 0x0300_00ff;
    n = (n | n << 8) & 0x0300_f00f;
    n = (n | n << 4) & 0x030c_30c3;
    (n | n << 2) & 0x0924_9249
}

/// A number for a place within a box that is alike for places near to each other.
pub(crate) fn neighborhood(place: Vec3, low: Vec3, size: Vec3) -> u32 {
    // The same measure on each axis, so that the parts of a flat box are not flatter still.
    let long = size.max_element().max(1e-12);
    let part = ((place - low) / long).clamp(Vec3::ZERO, Vec3::ONE);
    let [x, y, z] = (part * 1023.0).to_array().map(|n| spread_bits(n as u32));
    x | y << 1 | z << 2
}

fn around(boxes: impl Iterator<Item = Box3>) -> Box3 {
    let nothing = [Vec3::INFINITY, Vec3::NEG_INFINITY];
    boxes.fold(nothing, |[low, high], [a, b]| [low.min(a), high.max(b)])
}

/// How many lengths of `along` lie before a box: 0 within it, nothing if the ray misses it.
pub(crate) fn enters(from: Vec3, along: Vec3, [low, high]: Box3) -> Option<f32> {
    // Without -0, so that a ray along a side is between both sides and not behind them.
    let inverse = (along + Vec3::ZERO).recip();
    let (a, b) = ((low - from) * inverse, (high - from) * inverse);
    // A ray in the plane of a side gives 0 / 0 there: it is never outside on this axis.
    let a = Vec3::select(a.is_nan_mask(), Vec3::NEG_INFINITY, a);
    let b = Vec3::select(b.is_nan_mask(), Vec3::INFINITY, b);
    let (near, far) = (a.min(b), a.max(b));
    let near = near.x.max(near.y).max(near.z).max(0.0);
    let far = far.x.min(far.y).min(far.z);
    // A box without depth is not missed because of rounding.
    (far * 1.000_001 >= near).then_some(near)
}

impl Tree {
    /// The tree over `count` things, each with its box.
    pub(crate) fn new(count: usize, item: impl Fn(usize) -> Box3) -> Tree {
        let [low, high] = around((0..count).map(&item));
        let key = |at: usize| {
            let [a, b] = item(at);
            let near = neighborhood((a + b) / 2.0, low, high - low);
            u64::from(near) << 32 | at as u64
        };
        let mut keys: Vec<u64> = (0..count).map(key).collect();
        keys.sort_unstable();
        let order: Vec<u32> = keys.into_iter().map(|key| key as u32).collect();
        let leaves = order.chunks(LEAF);
        let mut levels: Vec<Vec<Box3>> = vec![
            leaves
                .map(|leaf| around(leaf.iter().map(|at| item(*at as usize))))
                .collect(),
        ];
        while let Some(last) = levels.last().filter(|last| last.len() > 1) {
            let next = last.chunks(WIDE).map(|own| around(own.iter().copied()));
            let next = next.collect();
            levels.push(next);
        }
        Tree { order, levels }
    }

    /// How many things a block has, apart from the last one, and the boxes of all blocks.
    pub(crate) fn blocks(&self) -> (usize, &[Box3]) {
        let level = BLOCKS.min(self.levels.len().saturating_sub(1));
        let boxes = self.levels.get(level).map_or(&[][..], Vec::as_slice);
        (LEAF * WIDE.pow(level as u32), boxes)
    }

    /// The thing that a ray meets first and how many lengths of `along` lie before it. `hit` says
    /// that for one thing.
    pub(crate) fn nearest(
        &self,
        from: Vec3,
        along: Vec3,
        hit: impl Fn(usize) -> Option<f32>,
    ) -> Option<(f32, usize)> {
        let mut best: Option<(f32, usize)> = None;
        let mut open = vec![(0.0, self.levels.len().checked_sub(1)?, 0)];
        while let Some((near, level, at)) = open.pop() {
            if best.is_some_and(|(far, _)| near > far) {
                continue;
            }
            let Some(below) = level.checked_sub(1) else {
                let leaf = self.order.iter().skip(at * LEAF).take(LEAF);
                for thing in leaf.map(|own| *own as usize) {
                    if let Some(t) = hit(thing)
                        && best.is_none_or(|(far, own)| t < far || (t == far && thing < own))
                    {
                        best = Some((t, thing));
                    }
                }
                continue;
            };
            let boxes = self.levels.get(below)?;
            let first = open.len();
            let children = (at * WIDE..).zip(boxes.iter().skip(at * WIDE).take(WIDE));
            open.extend(children.filter_map(|(child, own)| {
                let near = enters(from, along, *own)?;
                Some((near, below, child))
            }));
            // The nearest one is looked at first.
            if let Some(new) = open.get_mut(first..) {
                new.sort_by(|a, b| b.0.total_cmp(&a.0));
            }
        }
        best
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec3;

    use super::{Tree, enters};

    /// A simple row of numbers that looks like chance, from -1 to 1.
    fn chance(seed: &mut u32) -> f32 {
        *seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        ((*seed >> 16) & 0x7fff) as f32 / 16_383.5 - 1.0
    }

    #[test]
    fn spd020_a_tree_finds_the_same_as_a_look_at_everything() {
        let mut seed = 3;
        let mut place = |size: f32| Vec3::from([0; 3].map(|_| chance(&mut seed) * size));
        for count in [1, 15, 17, 700, 9_000] {
            let boxes: Vec<_> = (0..count)
                .map(|_| {
                    let (at, half) = (place(10.0), place(0.3).abs());
                    [at - half, at + half]
                })
                .collect();
            let tree = Tree::new(count, |at| boxes[at]);
            let mut found = 0;
            for _ in 0..50 {
                let from = place(20.0);
                let along = place(5.0) - from;
                let hit = |at: usize| enters(from, along, boxes[at]);
                let all = (0..count).filter_map(|at| Some((hit(at)?, at)));
                let first = all.min_by(|a, b| a.0.total_cmp(&b.0));
                assert_eq!(tree.nearest(from, along, hit), first);
                found += usize::from(first.is_some());
            }
            assert!(count < 1_000 || found > 10, "{found}");
            let (size, blocks) = tree.blocks();
            assert_eq!(blocks.len(), count.div_ceil(size));
        }
        let empty = Tree::new(0, |_| [Vec3::ZERO; 2]);
        assert!(empty.nearest(Vec3::ZERO, Vec3::X, |_| Some(1.0)).is_none());
    }

    #[test]
    fn spd020_a_ray_along_the_side_of_a_box_meets_it() {
        let cube = [Vec3::splat(-0.5), Vec3::splat(0.5)];
        for zero in [0.0_f32, -0.0] {
            let along = Vec3::new(zero, -1.0, zero);
            for x in [-0.5, 0.0, 0.5] {
                for z in [-0.5, 0.0, 0.5] {
                    assert_eq!(enters(Vec3::new(x, 9.0, z), along, cube), Some(8.5));
                }
                assert!(enters(Vec3::new(x, 9.0, 0.6), along, cube).is_none());
                assert!(enters(Vec3::new(x, 9.0, -0.6), along, cube).is_none());
            }
        }
    }
}
