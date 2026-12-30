//! Wedges: which bond of an atom points toward the reader, by what SMILES says about its neighbors.

use super::place::{Point, minus};
use super::structure::{Look, Order, Structure};

/// Six times the volume between four points: its sign says how they turn.
fn volume(points: [[f32; 3]; 4]) -> f32 {
    let [a, b, c, d] = points;
    let from = |p: [f32; 3]| [p[0] - a[0], p[1] - a[1], p[2] - a[2]];
    let (b, c, d) = (from(b), from(c), from(d));
    b[0] * (c[1] * d[2] - c[2] * d[1]) - b[1] * (c[0] * d[2] - c[2] * d[0])
        + b[2] * (c[0] * d[1] - c[1] * d[0])
}

/// Gives each atom with a known turn one wedge.
pub(super) fn wedges(made: &mut Structure, in_ring: &[bool]) {
    let around = made.around();
    for atom in 0..made.atoms.len() {
        let Some(turn) = made.atoms[atom].turn.clone() else {
            continue;
        };
        let score = |bond: usize| {
            let other = made.bonds[bond].other(atom);
            let atom_beyond = &made.atoms[other];
            let mut cost = around[other].len();
            cost += 20 * usize::from(in_ring[bond]);
            cost += 40 * usize::from(atom_beyond.turn.is_some());
            cost += 2 * usize::from(atom_beyond.symbol == "C");
            cost
        };
        let free = around[atom].iter().copied().filter(|b| {
            made.bonds[*b].look == Look::Plain && made.bonds[*b].order == Order::Single
        });
        let Some(bond) = free.min_by_key(|b| score(*b)) else {
            made.unshown += 1;
            continue;
        };
        let chosen = made.bonds[bond].other(atom);
        let own = made.atoms[atom].at;
        let place = |n: &Option<usize>| match n {
            Some(n) => {
                let [x, y]: Point = minus(made.atoms[*n].at, own);
                [x, y, if *n == chosen { 1.0 } else { 0.0 }]
            }
            None => [0.0, 0.0, -1.0],
        };
        let points: Vec<[f32; 3]> = turn.around.iter().map(place).collect();
        let [a, b, c, d] = points.as_slice() else {
            continue;
        };
        let turns = volume([*a, *b, *c, *d]);
        if turns.abs() < 1e-3 {
            made.unshown += 1;
            continue;
        }
        // Seen from the first, the others go clockwise when the volume is positive.
        let toward = (turns > 0.0) == turn.clockwise;
        let bond = &mut made.bonds[bond];
        bond.look = if toward { Look::Wedge } else { Look::Hashed };
        if bond.ends[1] == atom {
            bond.ends.swap(0, 1);
            bond.pieces.swap(0, 1);
        }
    }
}
