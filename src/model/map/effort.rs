//! An upper bound for the work that a region costs: filling a region whose edges cross each other
//! very often would stop the window, so such a region is refused. It looks at the edges as they are on
//! the map, because edges that only come near each other on the earth can cross there.

/// The most crossings of the edges of one region. Real borders have none, or a few by rounding.
const MOST_CROSSINGS: usize = 500;
/// The most pairs of edges of one map that lie above, and that lie beside each other. The time for
/// comparing and for filling grows with them. A map of the world has about a hundredth of it.
pub(super) const MOST_PAIRS: usize = 40_000_000;

type Edge = [[f64; 2]; 2];

fn side(a: [f64; 2], b: [f64; 2], p: [f64; 2]) -> f64 {
    (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
}

fn cross([a, b]: Edge, [c, d]: Edge) -> bool {
    side(a, b, c) * side(a, b, d) < 0.0 && side(c, d, a) * side(c, d, b) < 0.0
}

/// How many pairs of edges share a part of this axis.
fn pairs_along(edges: &[Edge], axis: usize) -> usize {
    let end = |pick: fn(f64, f64) -> f64| {
        let mut ends: Vec<f64> = edges.iter().map(|e| pick(e[0][axis], e[1][axis])).collect();
        ends.sort_by(f64::total_cmp);
        ends
    };
    let (starts, ends) = (end(f64::min), end(f64::max));
    // Every edge that starts before another one ends, less those that ended before that.
    let started = |&at: &f64| starts.partition_point(|&start| start <= at);
    let pairs = ends.iter().enumerate();
    pairs.map(|(done, at)| started(at) - done - 1).sum()
}

/// Whether the edges of these rings cross each other so rarely that they can be filled. The pairs of
/// edges are taken from `left`.
pub(super) fn can_be_filled<'a>(
    rings: impl Iterator<Item = &'a Vec<[f32; 2]>>,
    left: &mut [usize; 2],
) -> bool {
    let mut edges: Vec<Edge> = Vec::new();
    let mut count = 0_usize;
    for ring in rings {
        count += 1;
        for (i, &a) in ring.iter().enumerate() {
            let (a, b) = (a.map(f64::from), ring[(i + 1) % ring.len()].map(f64::from));
            // From left to right.
            edges.push(if a[0] <= b[0] { [a, b] } else { [b, a] });
        }
    }
    for (axis, left) in left.iter_mut().enumerate() {
        // Each hole is compared with the others, too.
        match left.checked_sub(pairs_along(&edges, axis).saturating_add(count * count)) {
            Some(rest) => *left = rest,
            None => return false,
        }
    }
    edges.sort_by(|a, b| a[0][0].total_cmp(&b[0][0]));
    let mut crossings = 0;
    for (i, &edge) in edges.iter().enumerate() {
        let beside = edges[i + 1..].iter();
        let crossed = beside
            .take_while(|other| other[0][0] <= edge[1][0])
            .filter(|&&other| cross(edge, other));
        crossings += crossed.count();
        if crossings > MOST_CROSSINGS {
            return false;
        }
    }
    true
}
