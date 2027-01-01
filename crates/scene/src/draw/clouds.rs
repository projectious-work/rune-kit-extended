//! Clouds of points: which parts of them a view shows, and how finely.

use std::sync::Arc;

use glam::{Affine3A, Vec3};

use super::bodies::{Detail, Hull, Space};
use crate::solid::Points;

/// How a ball of a cloud is drawn: its front half as a dome that faces the camera.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Dome {
    /// Up to how many points of the view its radius may have.
    most: f32,
    pub(crate) sides: u32,
    pub(crate) rings: u32,
}

const fn dome(most: f32, sides: u32, rings: u32) -> Dome {
    Dome { most, sides, rings }
}

pub(crate) const DOMES: [Dome; 5] = [
    dome(1.0, 4, 1),
    dome(3.0, 6, 1),
    dome(8.0, 10, 2),
    dome(30.0, 16, 4),
    dome(f32::INFINITY, 40, 10),
];

/// Balls with a smaller radius in the view are drawn as fewer and larger ones.
const LEAST: f32 = 0.4;
/// How often the number of balls may be halved.
const HALVES: u32 = 8;

/// Balls of a cloud that are drawn alike.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Balls {
    /// The number of its [`Dome`].
    pub(crate) dome: usize,
    /// How much larger they are than the cloud says.
    pub(crate) grow: f32,
    pub(crate) first: u32,
    pub(crate) count: u32,
}

/// What shows of a cloud.
#[derive(Clone, Debug)]
pub(crate) struct Cloud3 {
    pub(crate) points: Arc<Points>,
    /// The number of its instance.
    pub(crate) own: u32,
    /// The camera in the coordinates of the cloud, or the direction to it with a 0 at the end.
    pub(crate) eye: [f32; 4],
    pub(crate) balls: Vec<Balls>,
}

/// The order of the points on the GPU: in blocks, and within a block so that each first part of it
/// is spread over all of it.
pub(crate) fn order(points: &Points) -> Vec<u32> {
    // An odd number has no divisor in common with the size of a block, so each place comes once.
    const STEP: usize = 633;
    let tree = points.tree();
    let (size, _) = tree.blocks();
    let blocks = tree.order.chunks(size);
    let spread = |block: &[u32]| {
        let mixed = (0..size).filter_map(|at| block.get(at * STEP % size).copied());
        mixed.collect::<Vec<u32>>()
    };
    blocks.flat_map(spread).collect()
}

/// The balls of a cloud that a view shows.
pub(crate) fn balls(
    points: &Points,
    placement: &Affine3A,
    space: &Space,
    detail: &Detail,
) -> Vec<Balls> {
    let scale = (0..3)
        .map(|axis| Vec3::from(placement.matrix3.col(axis)).length())
        .fold(0.0, f32::max);
    let (size, blocks) = points.tree().blocks();
    let total = points.places.len();
    let shown = blocks.iter().enumerate().filter_map(|(at, block)| {
        let hull = Hull::placed(block.map(Vec3::into), placement);
        space.meets(&hull).then_some((at, hull))
    });
    let mut shown: Vec<(usize, Hull)> = shown.collect();
    if detail.near > 0.0 {
        // The near ones first, so that the GPU need not color what they hide.
        let far = |hull: &Hull| hull.middle.distance_squared(detail.eye);
        shown.sort_by(|(_, a), (_, b)| far(a).total_cmp(&far(b)));
    }
    let mut all: Vec<Balls> = Vec::new();
    for (at, hull) in shown {
        let radius = detail.points(&hull) * scale * points.radius;
        let first = at * size;
        let count = size.min(total - first) as u32;
        // Half as many cover the same if each has twice the area.
        let halves = (LEAST / radius.max(1e-9)).log2() * 2.0;
        let halves = (halves.ceil().max(0.0) as u32).min(HALVES);
        let halves = halves.min(count.ilog2());
        let grow = 2.0_f32.powf(halves as f32 / 2.0);
        let dome = DOMES.iter().position(|own| radius * grow <= own.most);
        let own = Balls {
            dome: dome.unwrap_or(DOMES.len() - 1),
            grow,
            first: first as u32,
            count: count >> halves,
        };
        match all.last_mut() {
            Some(last)
                if last.first + last.count == own.first
                    && (last.dome, last.grow) == (own.dome, own.grow) =>
            {
                last.count += own.count;
            }
            _ => all.push(own),
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use glam::{Affine3A, Vec3, Vec4};

    use super::{balls, order};
    use crate::draw::bodies::{Detail, Space};
    use crate::solid::Points;

    fn points() -> Points {
        let place = |at: u32| {
            let (x, z) = ((at % 200) as f32, (at / 200) as f32);
            [x * 0.1, (x * z).sin(), z * 0.1]
        };
        Points::new((0..30_000).map(place).collect(), None, 0.05).unwrap()
    }

    fn detail(points: f32) -> Detail {
        Detail {
            eye: Vec3::ZERO,
            points,
            near: 0.0,
        }
    }

    #[test]
    fn spd013_each_ball_of_a_cloud_is_there_once() {
        let points = points();
        let mut order = order(&points);
        order.sort_unstable();
        assert!(order.into_iter().eq(0..30_000));
        let all = balls(
            &points,
            &Affine3A::IDENTITY,
            &Space::default(),
            &detail(40.0),
        );
        assert_eq!(all.len(), 1);
        assert_eq!((all[0].first, all[0].count, all[0].grow), (0, 30_000, 1.0));
    }

    #[test]
    fn spd013_a_cloud_that_is_far_away_needs_fewer_balls() {
        let points = points();
        let all = |space: &Space, detail| {
            let all = balls(&points, &Affine3A::IDENTITY, space, &detail);
            let covers = |own: &super::Balls| own.count as f32 * own.grow * own.grow;
            let count: u32 = all.iter().map(|own| own.count).sum();
            (count, all.iter().map(covers).sum::<f32>())
        };
        // A radius of a tenth of a point.
        let (count, covers) = all(&Space::default(), detail(2.0));
        assert!(count < 2_000, "{count}");
        assert!((covers - 30_000.0).abs() < 100.0, "{covers}");
        // Half of the cloud lies on the side that shows.
        let half = Space::new([Vec4::new(-1.0, 0.0, 0.0, 10.0)]);
        let (count, _) = all(&half, detail(40.0));
        assert!((15_000..25_000).contains(&count), "{count}");
    }
}
