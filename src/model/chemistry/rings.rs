//! The rings of a molecule: the smallest ones from which all others follow.

use std::collections::VecDeque;

use super::structure::Bond;
use super::{ChemistryError, MAX_RINGS};

const FAR: usize = usize::MAX;

/// A walk by breadth from one atom: distances and the atom before.
fn walk(from: usize, around: &[Vec<(usize, usize)>]) -> (Vec<usize>, Vec<usize>) {
    let mut far = vec![FAR; around.len()];
    let mut before = vec![FAR; around.len()];
    far[from] = 0;
    let mut queue = VecDeque::from([from]);
    while let Some(at) = queue.pop_front() {
        for &(to, _) in &around[at] {
            if far[to] == FAR {
                far[to] = far[at] + 1;
                before[to] = at;
                queue.push_back(to);
            }
        }
    }
    (far, before)
}

/// Bonds that lie in a ring: those whose removal does not cut the molecule.
fn ring_bonds(atoms: usize, bonds: &[Bond]) -> Vec<bool> {
    // Atoms with a single neighbor are in no ring; taking them away again and again leaves the
    // rings and what lies between them.
    let mut degree = vec![0_usize; atoms];
    let mut alive = vec![true; bonds.len()];
    for end in bonds.iter().flat_map(|b| b.ends) {
        degree[end] += 1;
    }
    loop {
        let mut changed = false;
        for (at, bond) in bonds.iter().enumerate() {
            if alive[at] && bond.ends.iter().any(|e| degree[*e] == 1) {
                alive[at] = false;
                changed = true;
                for end in bond.ends {
                    degree[end] -= 1;
                }
            }
        }
        if !changed {
            return alive;
        }
    }
}

/// The path from the start of a walk to an atom.
fn path(before: &[usize], mut at: usize) -> Vec<usize> {
    let mut out = vec![at];
    while before[at] != FAR {
        at = before[at];
        out.push(at);
    }
    out.reverse();
    out
}

/// The smallest rings, each as its atoms in order.
pub(super) fn rings(atoms: usize, bonds: &[Bond]) -> Result<Vec<Vec<usize>>, ChemistryError> {
    let alive = ring_bonds(atoms, bonds);
    let mut around = vec![Vec::new(); atoms];
    let mut group: Vec<usize> = (0..atoms).collect();
    let mut wanted = 0;
    for (at, bond) in bonds.iter().enumerate().filter(|(at, _)| alive[*at]) {
        let [a, b] = bond.ends;
        around[a].push((b, at));
        around[b].push((a, at));
        let (from, to) = (group[a], group[b]);
        if from == to {
            wanted += 1;
        } else {
            for g in &mut group {
                if *g == from {
                    *g = to;
                }
            }
        }
    }
    if wanted > MAX_RINGS {
        return Err(ChemistryError::TooLarge { limit: "rings" });
    }
    if wanted == 0 {
        return Ok(Vec::new());
    }
    // Every smallest ring is an atom, a bond, and the shortest ways between them.
    let mut found: Vec<(usize, usize, usize)> = Vec::new();
    let mut walks = Vec::with_capacity(atoms);
    for from in 0..atoms {
        let (far, before) = if around[from].is_empty() {
            (Vec::new(), Vec::new())
        } else {
            walk(from, &around)
        };
        if !far.is_empty() {
            for (at, bond) in bonds.iter().enumerate().filter(|(at, _)| alive[*at]) {
                let [a, b] = bond.ends;
                if far[a] != FAR && before[a] != b && before[b] != a {
                    found.push((far[a] + far[b] + 1, from, at));
                }
            }
        }
        walks.push(before);
    }
    found.sort_unstable();
    let mut out: Vec<Vec<usize>> = Vec::new();
    let mut basis: Vec<(usize, Vec<u64>)> = Vec::new();
    for (_, from, at) in found {
        if out.len() == wanted {
            break;
        }
        let [a, b] = bonds[at].ends;
        let (one, other) = (path(&walks[from], a), path(&walks[from], b));
        if one[1..].iter().any(|atom| other[1..].contains(atom)) {
            continue;
        }
        let mut ring = one;
        ring.extend(other[1..].iter().rev());
        let bits = bits(&ring, &around, bonds.len());
        if independent(&mut basis, bits) {
            out.push(ring);
        }
    }
    Ok(out)
}

/// The bonds of a ring as bits.
fn bits(ring: &[usize], around: &[Vec<(usize, usize)>], bonds: usize) -> Vec<u64> {
    let mut out = vec![0_u64; bonds.div_ceil(64)];
    for (i, &a) in ring.iter().enumerate() {
        let b = ring[(i + 1) % ring.len()];
        for &(_, bond) in around[a].iter().filter(|(to, _)| *to == b) {
            out[bond / 64] ^= 1 << (bond % 64);
        }
    }
    out
}

/// Adds a ring to the others unless it follows from them.
fn independent(basis: &mut Vec<(usize, Vec<u64>)>, mut ring: Vec<u64>) -> bool {
    let has = |bits: &[u64], at: usize| bits[at / 64] >> (at % 64) & 1 == 1;
    for (lead, other) in basis.iter() {
        if has(&ring, *lead) {
            for (word, more) in ring.iter_mut().zip(other) {
                *word ^= more;
            }
        }
    }
    let Some(word) = ring.iter().position(|w| *w != 0) else {
        return false;
    };
    let lead = word * 64 + ring[word].trailing_zeros() as usize;
    for (_, other) in basis.iter_mut() {
        if has(other, lead) {
            for (word, more) in other.iter_mut().zip(&ring) {
                *word ^= more;
            }
        }
    }
    basis.push((lead, ring));
    true
}
