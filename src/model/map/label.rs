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
    cuts.as_chunks::<2>().0.to_vec()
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

/// The middle of the widest place that some lines above each other share, in rings whose box is
/// `[left, top, right, bottom]`.
pub(super) fn spot(rings: &[Vec<[f32; 2]>], [left, top, right, bottom]: [f32; 4]) -> [f32; 2] {
    let line = |i: usize| top + (bottom - top) * (i as f32 + 0.5) / LINES as f32;
    let rows: Vec<Vec<[f32; 2]>> = (0..LINES).map(|i| chords(rings, line(i))).collect();
    let wide = |part: &[f32; 2]| part[1] - part[0];
    // Seven lines leave room above and below a name; a region with bays may share only three.
    let found = [3, 1].into_iter().find_map(|reach| {
        let parts = (reach..LINES - reach).filter_map(|at| {
            let near = rows[at - reach..=at + reach].iter();
            let common = near.fold(rows[at].clone(), |common, row| shared(&common, row));
            let widest = common
                .into_iter()
                .max_by(|a, b| wide(a).total_cmp(&wide(b)))?;
            Some((widest, line(at)))
        });
        parts.max_by(|a, b| wide(&a.0).total_cmp(&wide(&b.0)))
    });
    found.map_or(
        [f32::midpoint(left, right), f32::midpoint(top, bottom)],
        |(part, y)| [f32::midpoint(part[0], part[1]), y],
    )
}
