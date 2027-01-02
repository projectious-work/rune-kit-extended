//! Elements that move snap to the edges and middles of others, to even distances, or to the grid.

/// A line that shows why something snapped.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum Guide {
    /// Edges or middles that lie on one line, from its start to its end.
    Line([f32; 2], [f32; 2]),
    /// An even distance between two elements, from edge to edge.
    Gap([f32; 2], [f32; 2]),
}

/// How far a moved box goes on to its place, and why.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Snapped {
    /// What to add to the place of the box.
    pub by: [f32; 2],
    /// The lines to show.
    pub guides: Vec<Guide>,
}

/// Where the box `moving` snaps to. `sides` says which of its sides move, left, top, right and bottom:
/// all of them when it is moved, some when it is resized. `others` are the boxes that stay, `reach` is
/// the farthest way in points, and `grid` the distance of the grid lines, if there is a grid.
///
/// Each axis goes the shortest way to an edge or a middle of another box, or, for a box that is moved, to
/// an even distance: between two boxes, or beside two at the distance that they have. Where nothing is
/// within reach, it goes to the next line of the grid, however far that is.
pub fn snap(
    moving: [f32; 4],
    sides: [bool; 4],
    others: &[[f32; 4]],
    reach: f32,
    grid: Option<f32>,
) -> Snapped {
    let mut by = [0.0; 2];
    let mut hits = [false; 2];
    for axis in 0..2 {
        let lines = own_lines(moving, sides, axis);
        if lines.is_empty() {
            continue;
        }
        let mut best: Option<f32> = None;
        // The first one stays where two are equally near: an edge goes before a distance.
        let mut offer = |way: f32| {
            if way.abs() <= reach && best.is_none_or(|best| way.abs() < best.abs()) {
                best = Some(way);
            }
        };
        for target in others.iter().flat_map(|other| lines_of(*other, axis)) {
            for line in &lines {
                offer(target - line);
            }
        }
        if sides == [true; 4] {
            for place in Row::of(moving, others, axis).places(moving) {
                offer(place - moving[axis]);
            }
        }
        if let Some(way) = best {
            (by[axis], hits[axis]) = (way, true);
        } else if let Some(step) = grid.filter(|step| *step > 0.0) {
            let line = lines[0];
            by[axis] = (line / step).round() * step - line;
        }
    }
    let mut placed = moving;
    for axis in 0..2 {
        let [start, end] = [sides[axis], sides[axis + 2]];
        if start {
            placed[axis] += by[axis];
        }
        if start != end {
            placed[axis + 2] += if start { -by[axis] } else { by[axis] };
        }
    }
    let mut guides = Vec::new();
    for axis in (0..2).filter(|axis| hits[*axis]) {
        show_lines(placed, sides, others, axis, &mut guides);
        if sides == [true; 4] {
            Row::of(placed, others, axis).show(placed, &mut guides);
        }
    }
    Snapped { by, guides }
}

/// Whether two numbers are the same place, as far as they can say it.
fn same(a: f32, b: f32) -> bool {
    (a - b).abs() <= 0.01_f32.max(a.abs() * 1e-6)
}

/// The two edges and the middle of a box on an axis.
fn lines_of(area: [f32; 4], axis: usize) -> [f32; 3] {
    let [from, long] = [area[axis], area[axis + 2]];
    [from, from + long / 2.0, from + long]
}

/// The lines of the moved box that can snap: the edges that move, and the middle if both do.
fn own_lines(area: [f32; 4], sides: [bool; 4], axis: usize) -> Vec<f32> {
    let [start, middle, end] = lines_of(area, axis);
    let [first, last] = [sides[axis], sides[axis + 2]];
    let some = [(first, start), (first && last, middle), (last, end)];
    let some = some.into_iter().filter(|(moves, _)| *moves);
    some.map(|(_, line)| line).collect()
}

/// A point from its place on an axis and on the other one.
fn point(axis: usize, along: f32, across: f32) -> [f32; 2] {
    if axis == 0 {
        [along, across]
    } else {
        [across, along]
    }
}

/// One line for each place at which the box and others have an edge or a middle, along all of them.
fn show_lines(
    area: [f32; 4],
    sides: [bool; 4],
    others: &[[f32; 4]],
    axis: usize,
    guides: &mut Vec<Guide>,
) {
    let cross = 1 - axis;
    let mut shown: Vec<f32> = Vec::new();
    for line in own_lines(area, sides, axis) {
        if shown.iter().any(|other| same(*other, line)) {
            continue;
        }
        shown.push(line);
        let mut span: Option<[f32; 2]> = None;
        for other in others {
            if lines_of(*other, axis).iter().any(|at| same(*at, line)) {
                let [from, to] = span.unwrap_or([area[cross], area[cross] + area[cross + 2]]);
                let end = other[cross] + other[cross + 2];
                span = Some([from.min(other[cross]), to.max(end)]);
            }
        }
        if let Some([from, to]) = span {
            guides.push(Guide::Line(point(axis, line, from), point(axis, line, to)));
        }
    }
}

/// What two boxes have in common on the axis across, if they stand side by side.
fn beside(a: [f32; 4], b: [f32; 4], axis: usize) -> Option<[f32; 2]> {
    let cross = 1 - axis;
    let from = a[cross].max(b[cross]);
    let to = (a[cross] + a[cross + 2]).min(b[cross] + b[cross + 2]);
    (from < to).then_some([from, to])
}

/// The boxes that stand in one row with the moved one, and their neighbours in it.
struct Row {
    axis: usize,
    /// Pairs of neighbours with nothing between them.
    pairs: Vec<[[f32; 4]; 2]>,
}

impl Row {
    fn of(area: [f32; 4], others: &[[f32; 4]], axis: usize) -> Row {
        let end = |area: &[f32; 4]| area[axis] + area[axis + 2];
        let in_row = others.iter().copied();
        let in_row = in_row.filter(|other| beside(area, *other, axis).is_some());
        let mut row: Vec<[f32; 4]> = in_row.collect();
        row.sort_by(|a, b| end(a).total_cmp(&end(b)));
        // The neighbour before a box is the one that ends last before it begins. What is around both,
        // such as a frame, does not end before, and does not disturb.
        let before = |next: &[f32; 4]| {
            let count = row.partition_point(|other| end(other) <= next[axis]);
            Some([*row.get(count.checked_sub(1)?)?, *next])
        };
        let pairs = row.iter().filter_map(before);
        let pairs = pairs.filter(|[a, b]| b[axis] - end(a) > 0.01).collect();
        Row { axis, pairs }
    }

    fn end(&self, area: [f32; 4]) -> f32 {
        area[self.axis] + area[self.axis + 2]
    }

    /// The room between two neighbours.
    fn gap(&self, [a, b]: &[[f32; 4]; 2]) -> f32 {
        b[self.axis] - self.end(*a)
    }

    /// Where the start of the box would have even distances.
    fn places(&self, area: [f32; 4]) -> Vec<f32> {
        let long = area[self.axis + 2];
        let mut out = Vec::new();
        for pair in &self.pairs {
            let [a, b] = *pair;
            let gap = self.gap(pair);
            if gap > long {
                out.push(self.end(a) + (gap - long) / 2.0);
            }
            if beside(a, b, self.axis).is_some() {
                out.push(self.end(b) + gap);
                out.push(a[self.axis] - gap - long);
            }
        }
        out
    }

    /// The even distances that the box has at its place.
    fn show(&self, area: [f32; 4], guides: &mut Vec<Guide>) {
        let axis = self.axis;
        let mut add = |a: [f32; 4], b: [f32; 4]| {
            if let Some([from, to]) = beside(a, b, axis) {
                let across = f32::midpoint(from, to);
                let guide = Guide::Gap(
                    point(axis, a[axis] + a[axis + 2], across),
                    point(axis, b[axis], across),
                );
                if !guides.contains(&guide) {
                    guides.push(guide);
                }
            }
        };
        for pair in &self.pairs {
            let [a, b] = *pair;
            let gap = self.gap(pair);
            let (left, right) = (area[axis] - self.end(a), b[axis] - self.end(area));
            let joined = beside(a, b, axis).is_some();
            if left > 0.0 && right > 0.0 && same(left, right) {
                add(a, area);
                add(area, b);
            } else if joined && same(area[axis] - self.end(b), gap) {
                add(a, b);
                add(b, area);
            } else if joined && same(a[axis] - self.end(area), gap) {
                add(area, a);
                add(a, b);
            }
        }
    }
}

#[cfg(test)]
mod tests;
