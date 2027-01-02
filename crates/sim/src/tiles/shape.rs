//! Which picture a tile of a coherent area takes, by its neighbors.

/// How many pictures [`blob`] chooses from.
pub const BLOBS: u8 = 47;

/// The eight neighbors: up, up right, right, and so on clockwise.
const AROUND: [[i32; 2]; 8] = [
    [0, -1],
    [1, -1],
    [1, 0],
    [1, 1],
    [0, 1],
    [-1, 1],
    [-1, 0],
    [-1, -1],
];

/// The sides on which the same ground goes on, as a number from 0 to 15: 1 above, 2 on the right,
/// 4 below and 8 on the left. Enough for paths, fences and pipes. `same` is asked about the offset
/// of each neighbor.
pub fn edges(mut same: impl FnMut([i32; 2]) -> bool) -> u8 {
    let sides = AROUND.into_iter().step_by(2);
    (0..)
        .zip(sides)
        .map(|(bit, side)| u8::from(same(side)) << bit)
        .sum()
}

/// The neighbors as bits, in the order of `AROUND`. A corner counts only with both of its sides.
fn mask(mut same: impl FnMut([i32; 2]) -> bool) -> u8 {
    let all = AROUND.map(&mut same);
    let own = |at: usize| all.get(at % 8).copied().unwrap_or(false);
    let counts = |at: usize| own(at) && (at.is_multiple_of(2) || (own(at + 7) && own(at + 1)));
    (0..8).map(|at| u8::from(counts(at)) << at).sum()
}

/// The picture of 47 for a cell of an area with edges and corners, such as grass or water. The
/// pictures stand in the order of their neighbors, as numbers of eight bits: up is 1, up right 2,
/// right 4 and so on clockwise, and a corner counts only if both sides next to it do. The first
/// picture stands alone, and the last has the same ground all around.
pub fn blob(same: impl FnMut([i32; 2]) -> bool) -> u8 {
    let own = mask(same);
    let possible = |bits: &u8| {
        let has = |[x, y]: [i32; 2]| {
            let at = AROUND.iter().position(|side| *side == [x, y]);
            at.is_some_and(|at| bits & (1 << at) > 0)
        };
        mask(has) == *bits
    };
    (0..own).filter(possible).count() as u8
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn tlm010_sides_make_sixteen_and_corners_forty_seven_pictures() {
        let of = |bits: u32| {
            move |side: [i32; 2]| {
                let at = AROUND.iter().position(|own| *own == side).unwrap();
                bits & (1 << at) > 0
            }
        };
        let blobs: BTreeSet<u8> = (0..256).map(|bits| blob(of(bits))).collect();
        assert_eq!(blobs, (0..BLOBS).collect());
        let sides: BTreeSet<u8> = (0..256).map(|bits| edges(of(bits))).collect();
        assert_eq!(sides, (0..16).collect());
        assert_eq!(edges(|side| side == [0, -1]), 1);
        assert_eq!(edges(|side| side == [-1, 0]), 8);
        assert_eq!((blob(|_| false), blob(|_| true)), (0, 46));
        assert_eq!(
            blob(|side| side == [1, 1]),
            0,
            "a corner alone does not count"
        );
    }
}
