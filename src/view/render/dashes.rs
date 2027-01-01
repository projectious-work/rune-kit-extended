//! Lines in dashes, each of them a line of its own. Where a line crosses itself often, that is less work
//! than one line with a pattern.

/// The most dashes of one line; a line with more is drawn without them.
pub(crate) const DASHES: f32 = 4_000.0;

/// How often a pattern of a length goes into a line.
pub(crate) fn count(points: &[[f32; 2]], pattern: f32) -> f32 {
    let parts = points.windows(2);
    let long: f32 = parts
        .map(|p| (p[1][0] - p[0][0]).hypot(p[1][1] - p[0][1]))
        .sum();
    long / pattern
}

/// The parts of a line between the gaps, for a length of the dashes and of the gaps.
pub(crate) fn dashed(points: &[[f32; 2]], dash: f32, gap: f32) -> Vec<Vec<[f32; 2]>> {
    let mut out = Vec::new();
    let mut now: Vec<[f32; 2]> = points.first().copied().into_iter().collect();
    let (mut on, mut rest) = (true, dash);
    for part in points.windows(2) {
        let (a, b) = (part[0], part[1]);
        let long = (b[0] - a[0]).hypot(b[1] - a[1]);
        let mut done = 0.0;
        while long - done > rest {
            done += rest;
            let t = done / long;
            let at = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
            if on {
                now.push(at);
                out.push(std::mem::take(&mut now));
            } else {
                now = vec![at];
            }
            on = !on;
            rest = if on { dash } else { gap };
        }
        rest -= long - done;
        if on {
            now.push(b);
        }
    }
    if on && now.len() > 1 {
        out.push(now);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::dashed;

    #[test]
    fn cnv012_dashes_go_around_corners() {
        let parts = dashed(&[[0.0, 0.0], [10.0, 0.0], [10.0, 10.0]], 8.0, 4.0);
        assert_eq!(
            parts,
            [
                vec![[0.0, 0.0], [8.0, 0.0]],
                vec![[10.0, 2.0], [10.0, 10.0]],
            ]
        );
    }
}
