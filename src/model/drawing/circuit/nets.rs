//! Which terminals and wires belong together, and where a dot shows it.

use std::collections::BTreeMap;

use super::{CircuitPart, GridPoint};

pub(super) struct Found {
    pub joints: Vec<GridPoint>,
    pub nets: Vec<Vec<usize>>,
}

/// Whether `p` lies between `a` and `b`, and on neither of them.
pub(super) fn between(p: GridPoint, a: GridPoint, b: GridPoint) -> bool {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let (px, py) = (p[0] - a[0], p[1] - a[1]);
    let along = dx * px + dy * py;
    dx * py == dy * px && along > 0 && along < dx * dx + dy * dy
}

fn root(of: &mut [usize], mut at: usize) -> usize {
    while of[at] != at {
        of[at] = of[of[at]];
        at = of[at];
    }
    at
}

pub(super) fn find(parts: &[CircuitPart], wires: &[Vec<GridPoint>]) -> Found {
    // The points where something ends, and how many lines leave each.
    let mut points: BTreeMap<GridPoint, usize> = BTreeMap::new();
    let mut ways: Vec<usize> = Vec::new();
    let mut end = |point: GridPoint| {
        let next = ways.len();
        let number = *points.entry(point).or_insert(next);
        if number == next {
            ways.push(0);
        }
        ways[number] += 1;
        number
    };
    let nets: Vec<Vec<usize>> = parts
        .iter()
        .map(|part| part.terminals().into_iter().map(&mut end).collect())
        .collect();
    let ends: Vec<Option<[usize; 2]>> = wires
        .iter()
        .map(|wire| match (wire.first(), wire.last()) {
            (Some(first), Some(last)) if wire.len() > 1 => Some([end(*first), end(*last)]),
            _ => None,
        })
        .collect();
    let mut of: Vec<usize> = (0..ways.len()).collect();
    for (wire, ends) in wires.iter().zip(ends) {
        let Some([first, last]) = ends else { continue };
        let own = root(&mut of, first);
        let last = root(&mut of, last);
        of[last] = own;
        for (point, number) in &points {
            let bend = wire[1..wire.len() - 1].contains(point);
            if bend || wire.windows(2).any(|w| between(*point, w[0], w[1])) {
                ways[*number] += 2;
                let other = root(&mut of, *number);
                let own = root(&mut of, first);
                of[other] = own;
            }
        }
    }
    let joints = points
        .iter()
        .filter(|(_, number)| ways[**number] > 2)
        .map(|(point, _)| *point)
        .collect();
    let nets = nets
        .into_iter()
        .map(|nets| nets.into_iter().map(|net| root(&mut of, net)).collect())
        .collect();
    Found { joints, nets }
}
