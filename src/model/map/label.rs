//! Where the name of a region stands: in the middle of its widest part.

/// The lines on which a place is looked for.
const LINES: usize = 24;

/// Whether a place is inside rings, holes left out.
pub(crate) fn inside(rings: &[Vec<[f32; 2]>], [x, y]: [f32; 2]) -> bool {
    let mut within = false;
    for ring in rings {
        let mut from = ring.last().copied().unwrap_or_default();
        for &to in ring {
            if (from[1] > y) != (to[1] > y) {
                let across = (to[0] - from[0]) * (y - from[1]) / (to[1] - from[1]) + from[0];
                within ^= x < across;
            }
            from = to;
        }
    }
    within
}

/// The parts of a level line that are inside the rings.
fn chords(rings: &[Vec<[f32; 2]>], y: f32) -> Vec<[f32; 2]> {
    let mut cuts = Vec::new();
    for ring in rings {
        let mut from = ring.last().copied().unwrap_or_default();
        for &to in ring {
            if (from[1] > y) != (to[1] > y) {
                cuts.push((to[0] - from[0]) * (y - from[1]) / (to[1] - from[1]) + from[0]);
            }
            from = to;
        }
    }
    cuts.sort_by(f32::total_cmp);
    cuts.chunks_exact(2)
        .map(|pair| [pair[0], pair[1]])
        .collect()
}

/// The parts that two lines share, both from left to right.
fn shared(a: &[[f32; 2]], b: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let (mut i, mut j) = (0, 0);
    let mut out = Vec::new();
    while let (Some(x), Some(y)) = (a.get(i), b.get(j)) {
        let part = [x[0].max(y[0]), x[1].min(y[1])];
        if part[1] > part[0] {
            out.push(part);
        }
        // What ends first shares nothing with what follows.
        if x[1] < y[1] {
            i += 1;
        } else {
            j += 1;
        }
    }
    out
}

/// The middle of the widest place that three lines above each other share, in rings whose box is
/// `[left, top, right, bottom]`.
pub(super) fn spot(rings: &[Vec<[f32; 2]>], [left, top, right, bottom]: [f32; 4]) -> [f32; 2] {
    let line = |i: usize| top + (bottom - top) * (i as f32 + 0.5) / LINES as f32;
    let rows: Vec<Vec<[f32; 2]>> = (0..LINES).map(|i| chords(rings, line(i))).collect();
    let mut best = (
        [f32::midpoint(left, right), f32::midpoint(top, bottom)],
        0.0,
    );
    for at in 1..LINES - 1 {
        // The parts that all three lines share.
        let shared = shared(&shared(&rows[at], &rows[at - 1]), &rows[at + 1]);
        let widest = shared
            .iter()
            .max_by(|a, b| (a[1] - a[0]).total_cmp(&(b[1] - b[0])));
        if let Some(part) = widest.filter(|p| p[1] - p[0] > best.1) {
            best = (
                [f32::midpoint(part[0], part[1]), line(at)],
                part[1] - part[0],
            );
        }
    }
    best.0
}
