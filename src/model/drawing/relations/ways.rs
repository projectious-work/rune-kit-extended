//! What both notations need for their lines: which boxes a line meets and where a text at it has room.

/// `[left, top, right, bottom]`.
pub(super) type Bounds = [f32; 4];

/// The room between a text and the line that it belongs to.
pub(super) const BESIDE: f32 = 4.0;

/// The area of this size around a middle.
pub(super) fn around([x, y]: [f32; 2], [w, h]: [f32; 2]) -> Bounds {
    [x - w / 2.0, y - h / 2.0, x + w / 2.0, y + h / 2.0]
}

pub(super) fn overlap(a: Bounds, b: Bounds) -> bool {
    a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]
}

/// Whether the line from `a` to `b` goes through the inside of an area.
pub(super) fn meets(a: [f32; 2], b: [f32; 2], area: Bounds) -> bool {
    let (mut from, mut to) = (0.0_f32, 1.0_f32);
    for i in 0..2 {
        let way = b[i] - a[i];
        if way.abs() < 1e-3 {
            if a[i] <= area[i] || a[i] >= area[i + 2] {
                return false;
            }
        } else {
            let (first, last) = ((area[i] - a[i]) / way, (area[i + 2] - a[i]) / way);
            from = from.max(first.min(last));
            to = to.min(first.max(last));
        }
    }
    to - from > 1e-3
}

/// Finds room for texts at lines: beside the boxes, the lines and the texts that are there already.
pub(super) struct Room<'a> {
    pub(super) boxes: &'a [Bounds],
    pub(super) lines: Vec<[[f32; 2]; 2]>,
    pub(super) texts: Vec<Bounds>,
}

impl Room<'_> {
    /// Takes the first of these middles at which the text covers least, and keeps it for the text.
    pub(super) fn take(&mut self, size: [f32; 2], middles: &[[f32; 2]]) -> [f32; 2] {
        let mut best = (usize::MAX, middles.first().copied().unwrap_or_default());
        for &middle in middles {
            let area = around(middle, size);
            let wide = around(middle, [size[0] + 4.0, size[1] + 4.0]);
            let boxes = self.boxes.iter().filter(|b| overlap(wide, **b)).count();
            let texts = self.texts.iter().filter(|b| overlap(area, **b)).count();
            let lines = self.lines.iter().filter(|[a, b]| meets(*a, *b, area));
            let cost = 4 * (boxes + texts) + lines.count();
            if cost < best.0 {
                best = (cost, middle);
            }
            if cost == 0 {
                break;
            }
        }
        self.texts.push(around(best.1, size));
        best.1
    }
}

/// Middles for a text of this size on both sides of the line from `a` to `b` and `off` it, at these
/// shares of its way.
pub(super) fn beside(
    a: [f32; 2],
    b: [f32; 2],
    size: [f32; 2],
    off: f32,
    shares: &[f32],
) -> Vec<[f32; 2]> {
    let way = [b[0] - a[0], b[1] - a[1]];
    let long = way[0].hypot(way[1]).max(1e-3);
    // Across the line, first up, or to the right of a line that goes straight up.
    let mut out = [way[1] / long, -way[0] / long];
    if out[1] > 1e-3 || (out[1].abs() <= 1e-3 && out[0] < 0.0) {
        out = [-out[0], -out[1]];
    }
    // As far as the text reaches towards the line.
    let far = off + (out[0].abs() * size[0] + out[1].abs() * size[1]) / 2.0;
    let points = shares.iter().flat_map(|share| {
        let at = [a[0] + way[0] * share, a[1] + way[1] * share];
        [far, -far].map(|far| [at[0] + out[0] * far, at[1] + out[1] * far])
    });
    points.collect()
}

/// The other axis first, where a drawing goes down instead of to the right.
pub(super) fn turned([x, y]: [f32; 2], down: bool) -> [f32; 2] {
    if down { [y, x] } else { [x, y] }
}

pub(super) fn turned_area([a, b, c, d]: Bounds, down: bool) -> Bounds {
    if down { [b, a, d, c] } else { [a, b, c, d] }
}
