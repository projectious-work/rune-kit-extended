//! Nodes on one circle, and on rings around the node with the most links.

use std::f32::consts::TAU;

use super::arrange::Part;

type Placed = (Vec<[f32; 2]>, Vec<Vec<[f32; 2]>>);

fn diagonal([w, h]: [f32; 2]) -> f32 {
    w.hypot(h)
}

fn neighbours(part: &Part) -> Vec<Vec<usize>> {
    let mut near = vec![Vec::new(); part.nodes.len()];
    for &[a, b] in &part.ends {
        if a != b {
            near[a].push(b);
            near[b].push(a);
        }
    }
    near
}

/// The corner of a node whose middle is at this angle and distance.
fn corner(angle: f32, radius: f32, [w, h]: [f32; 2]) -> [f32; 2] {
    // The first one stands at the top, the others follow clockwise.
    let (sin, cos) = angle.sin_cos();
    [radius * sin - w / 2.0, -radius * cos - h / 2.0]
}

/// The nodes on a circle, each beside those it is linked to where that is possible.
pub(super) fn circle(part: &Part, gap: [f32; 2]) -> Placed {
    let near = neighbours(part);
    let mut order = Vec::with_capacity(near.len());
    let mut seen = vec![false; near.len()];
    let mut stack = vec![0];
    // Depth first, so that a chain or a ring keeps its order.
    while let Some(node) = stack.pop() {
        if std::mem::replace(&mut seen[node], true) {
            continue;
        }
        order.push(node);
        stack.extend(near[node].iter().rev().copied().filter(|&n| !seen[n]));
    }
    let room = |n: usize| diagonal(part.sizes[n]) + gap[0].max(gap[1]);
    let around: f32 = order.iter().map(|&n| room(n)).sum();
    // A chord is shorter than its arc, the more the wider two neighbours are.
    let widest = (0..order.len())
        .map(|at| {
            (room(order[at]) + room(order[(at + 1) % order.len()])) / 2.0 / around * TAU / 2.0
        })
        .fold(0.0, f32::max);
    let radius = if order.len() == 1 {
        0.0
    } else {
        around / TAU * (widest / widest.sin()).max(1.0) * 1.01
    };
    let mut places = vec![[0.0; 2]; order.len()];
    let mut angle = 0.0;
    for (at, &node) in order.iter().enumerate() {
        if at > 0 {
            angle += (room(order[at - 1]) + room(node)) / 2.0 / around * TAU;
        }
        places[node] = corner(angle, radius, part.sizes[node]);
    }
    (places, vec![Vec::new(); part.ends.len()])
}

/// The nodes on rings around the one with the most links, by the number of steps to it.
pub(super) fn rings(part: &Part, gap: [f32; 2]) -> Placed {
    let near = neighbours(part);
    let middle = (0..near.len())
        .max_by_key(|&n| (near[n].len(), std::cmp::Reverse(n)))
        .unwrap_or(0);
    let count = near.len();
    let mut places = vec![[0.0; 2]; count];
    let mut angle = vec![0.0_f32; count];
    let mut seen = vec![false; count];
    seen[middle] = true;
    places[middle] = corner(0.0, 0.0, part.sizes[middle]);
    let mut radius = 0.0;
    let mut thick = diagonal(part.sizes[middle]);
    let mut ring = vec![middle];
    loop {
        // Those first reached from a node stand together, in the order of the nodes inside.
        let mut next = Vec::new();
        for &node in &ring {
            for &other in &near[node] {
                if !std::mem::replace(&mut seen[other], true) {
                    next.push((other, node));
                }
            }
        }
        if next.is_empty() {
            break;
        }
        let gap = gap[0].max(gap[1]);
        let room = |n: usize| diagonal(part.sizes[n]) + gap;
        let widest = next.iter().map(|&(n, _)| room(n) - gap).fold(0.0, f32::max);
        let around: f32 = next.iter().map(|&(n, _)| room(n)).sum();
        let least = (radius + (thick + widest) / 2.0 + gap).max(widest + gap);
        radius = least.max(around / TAU * 1.1);
        thick = widest;
        // As near to their nodes inside as the room of the others allows.
        let whole = radius * TAU / 1.1;
        let wide = |n: usize| room(n) / whole * TAU;
        let mut at = f32::NEG_INFINITY;
        let mut first = 0.0;
        for (n, &(node, inside)) in next.iter().enumerate() {
            let siblings = next.iter().skip(n).take_while(|(_, i)| *i == inside);
            let wanted = if n > 0 && next[n - 1].1 == inside {
                at
            } else {
                let span: f32 = siblings.map(|&(s, _)| wide(s)).sum();
                angle[inside] - span / 2.0
            };
            let start = wanted.max(at);
            if n == 0 {
                first = start;
            }
            angle[node] = start + wide(node) / 2.0;
            at = start + wide(node);
        }
        // Past the first one again: then all share the ring evenly.
        if at > first + TAU {
            let by = TAU / (at - first);
            for &(node, _) in &next {
                angle[node] = first + (angle[node] - first) * by;
            }
            let needed = next.iter().map(|&(n, _)| wide(n)).sum::<f32>();
            if needed < TAU {
                // Even shares are never narrower than what each needs.
                let spare = (TAU - needed) / next.len() as f32;
                let mut at = first;
                for &(node, _) in &next {
                    let wide = wide(node) + spare;
                    angle[node] = at + wide / 2.0;
                    at += wide;
                }
            }
        }
        for &(node, _) in &next {
            places[node] = corner(angle[node], radius, part.sizes[node]);
        }
        ring = next.into_iter().map(|(n, _)| n).collect();
    }
    (places, vec![Vec::new(); part.ends.len()])
}
