//! An upper bound for the work that a region costs: filling a region whose edges cross each other
//! very often would stop the window, so such a region is refused.

/// The most crossings of the edges of one region. Real borders have none, or a few by rounding.
const MOST_CROSSINGS: usize = 500;
/// The most pairs of edges that are compared for one map.
pub(super) const MOST_PAIRS: usize = 40_000_000;

fn side(a: [f64; 2], b: [f64; 2], p: [f64; 2]) -> f64 {
    (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
}

fn cross([a, b]: [[f64; 2]; 2], [c, d]: [[f64; 2]; 2]) -> bool {
    side(a, b, c) * side(a, b, d) < 0.0 && side(c, d, a) * side(c, d, b) < 0.0
}

/// Whether the edges of these rings cross each other so rarely that they can be filled. Each pair
/// that is compared is taken from `pairs`.
pub(super) fn can_be_filled<'a>(
    rings: impl Iterator<Item = &'a Vec<[f64; 2]>>,
    pairs: &mut usize,
) -> bool {
    let mut edges: Vec<[[f64; 2]; 2]> = Vec::new();
    for ring in rings {
        for (i, &a) in ring.iter().enumerate() {
            let b = ring[(i + 1) % ring.len()];
            // From west to east.
            edges.push(if a[0] <= b[0] { [a, b] } else { [b, a] });
        }
    }
    edges.sort_by(|a, b| a[0][0].total_cmp(&b[0][0]));
    let mut crossings = 0;
    for (i, &edge) in edges.iter().enumerate() {
        for &other in &edges[i + 1..] {
            if other[0][0] > edge[1][0] {
                break;
            }
            let Some(left) = pairs.checked_sub(1) else {
                return false;
            };
            *pairs = left;
            if cross(edge, other) {
                crossings += 1;
                if crossings > MOST_CROSSINGS {
                    return false;
                }
            }
        }
    }
    true
}
