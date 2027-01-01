//! What both notations need for their lines: which boxes a line meets and where a text at it has room.

use crate::model::graph::Arranged;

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

/// The most width, height and gap of bodies that [`arrange`](crate::model::graph::arrange) takes.
pub(super) const MOST: f32 = 9_999.0;

/// Where each body stands: below each other if they could not be arranged.
pub(super) fn places(arranged: &Arranged, cells: &[[f32; 2]]) -> Vec<[f32; 2]> {
    if arranged.places().len() == cells.len() {
        return arranged.places().to_vec();
    }
    let mut next = 0.0;
    let below = cells.iter().map(|[_, high]| {
        let at = next;
        next += high + 32.0;
        [0.0, at]
    });
    below.collect()
}

/// The least side of a square of [`Near`], and the most squares in a row.
const SQUARE: f32 = 96.0;
const SQUARES: usize = 200;

/// What stands near a place: squares that know what comes into them. So a text in a large drawing looks
/// at its neighbors only.
struct Near {
    from: [f32; 2],
    side: f32,
    count: [usize; 2],
    /// The positions of what comes into each square.
    squares: Vec<Vec<usize>>,
}

impl Near {
    /// Empty squares over this area. What lies outside belongs to those at its edge.
    fn over([l, t, r, b]: Bounds) -> Near {
        let long = [r - l, b - t].map(|v| if v.is_finite() { v.max(0.0) } else { 0.0 });
        let side = SQUARE.max(long[0].max(long[1]) / SQUARES as f32);
        let count = long.map(|v| (v / side) as usize + 1);
        Near {
            from: [l, t],
            side,
            count,
            squares: vec![Vec::new(); count[0] * count[1]],
        }
    }

    /// The square of a place on one axis.
    fn at(&self, axis: usize, v: f32) -> usize {
        (((v - self.from[axis]) / self.side).max(0.0) as usize).min(self.count[axis] - 1)
    }

    fn add(&mut self, item: usize, [l, t, r, b]: Bounds) {
        for row in self.at(1, t)..=self.at(1, b) {
            for column in self.at(0, l)..=self.at(0, r) {
                self.squares[row * self.count[0] + column].push(item);
            }
        }
    }

    /// A line comes only into the squares on its way.
    fn add_line(&mut self, item: usize, line: [[f32; 2]; 2]) {
        let squares: Vec<usize> = self.along(line).collect();
        for at in squares {
            self.squares[at].push(item);
        }
    }

    /// The squares on the way of a line, from left to right.
    fn along(&self, [a, b]: [[f32; 2]; 2]) -> impl Iterator<Item = usize> + '_ {
        let (a, b) = if a[0] <= b[0] { (a, b) } else { (b, a) };
        let high = move |x: f32| {
            let share = ((x - a[0]) / (b[0] - a[0]).max(f32::EPSILON)).clamp(0.0, 1.0);
            a[1] + (b[1] - a[1]) * share
        };
        let (first, last) = (self.at(0, a[0]), self.at(0, b[0]));
        (first..=last).flat_map(move |column| {
            let edge = |n: usize| self.from[0] + n as f32 * self.side;
            let from = if column == first {
                a[1]
            } else {
                high(edge(column))
            };
            let to = if column == last {
                b[1]
            } else {
                high(edge(column + 1))
            };
            // With a little more, because the numbers are not exact.
            let rows = self.at(1, from.min(to) - 1.0)..=self.at(1, from.max(to) + 1.0);
            rows.map(move |row| row * self.count[0] + column)
        })
    }

    /// What may come into this area. Some of it comes more than once.
    fn find(&self, [l, t, r, b]: Bounds) -> impl Iterator<Item = usize> + '_ {
        // A little more on each side for lines whose numbers are not exact.
        let columns = self.at(0, l - 1.0)..=self.at(0, r + 1.0);
        let rows = self.at(1, t)..=self.at(1, b);
        let squares = rows.flat_map(move |row| {
            let columns = columns.clone();
            columns.map(move |column| row * self.count[0] + column)
        });
        squares.flat_map(|at| self.squares[at].iter().copied())
    }
}

/// The area that holds all of these.
fn around_all(all: impl Iterator<Item = Bounds>) -> Bounds {
    let join = |a: Bounds, b: Bounds| {
        [
            a[0].min(b[0]),
            a[1].min(b[1]),
            a[2].max(b[2]),
            a[3].max(b[3]),
        ]
    };
    all.reduce(join).unwrap_or_default()
}

/// Areas that lines go around.
pub(super) struct Blocks {
    near: Near,
}

impl Blocks {
    /// Each area with this much room around it.
    pub(super) fn new(areas: impl Iterator<Item = Bounds> + Clone, room: f32) -> Blocks {
        // With a little more, because the numbers are not exact.
        let room = room + 1.0;
        let areas = areas.map(|[l, t, r, b]| [l - room, t - room, r + room, b + room]);
        let mut near = Near::over(around_all(areas.clone()));
        for (at, area) in areas.enumerate() {
            near.add(at, area);
        }
        Blocks { near }
    }

    /// The positions of all areas that the line from `a` to `b` may meet. Some come more than once.
    pub(super) fn on_way(&self, a: [f32; 2], b: [f32; 2]) -> impl Iterator<Item = usize> + '_ {
        let squares = self.near.along([a, b]);
        squares.flat_map(|at| self.near.squares[at].iter().copied())
    }
}

/// So many neighbors a text looks at, and then stays at the best place until there.
const LOOKS: usize = 8_000;

/// Finds room for texts at lines: beside the boxes, the lines and the texts that are there already.
pub(super) struct Room {
    boxes: Vec<Bounds>,
    lines: Vec<[[f32; 2]; 2]>,
    texts: Vec<Bounds>,
    /// The same by their squares.
    near: [Near; 3],
    /// For which place each line was counted last, and the number of this place.
    counted: Vec<u32>,
    place: u32,
}

impl Room {
    pub(super) fn new(boxes: Vec<Bounds>, lines: Vec<[[f32; 2]; 2]>, texts: Vec<Bounds>) -> Room {
        let all = boxes.iter().copied();
        let all = all.chain(lines.iter().map(|[a, b]| {
            let [l, r] = [a[0].min(b[0]), a[0].max(b[0])];
            [l, a[1].min(b[1]), r, a[1].max(b[1])]
        }));
        let all = around_all(all);
        let mut near = [Near::over(all), Near::over(all), Near::over(all)];
        for (at, area) in boxes.iter().enumerate() {
            near[0].add(at, *area);
        }
        for (at, line) in lines.iter().enumerate() {
            near[1].add_line(at, *line);
        }
        for (at, area) in texts.iter().enumerate() {
            near[2].add(at, *area);
        }
        Room {
            counted: vec![0; lines.len()],
            place: 0,
            boxes,
            lines,
            texts,
            near,
        }
    }

    /// Takes the first of these middles at which the text covers least, and keeps it for the text.
    pub(super) fn take(&mut self, size: [f32; 2], middles: &[[f32; 2]]) -> [f32; 2] {
        let mut best = (usize::MAX, middles.first().copied().unwrap_or_default());
        let mut looks = LOOKS;
        for &middle in middles {
            let Some(cost) = self.cost(middle, size, best.0, &mut looks) else {
                break;
            };
            if cost < best.0 {
                best = (cost, middle);
            }
            if cost == 0 {
                break;
            }
        }
        let area = around(best.1, size);
        self.near[2].add(self.texts.len(), area);
        self.texts.push(area);
        best.1
    }

    /// What a text covers at this place, or any number from `most` on if it is not less. None once
    /// there are no more `looks`.
    fn cost(
        &mut self,
        middle: [f32; 2],
        size: [f32; 2],
        most: usize,
        looks: &mut usize,
    ) -> Option<usize> {
        let area = around(middle, size);
        let wide = around(middle, [size[0] + 4.0, size[1] + 4.0]);
        let [boxes, lines, texts] = &self.near;
        let mut cost = 0;
        for (near, areas, area) in [(boxes, &self.boxes, wide), (texts, &self.texts, area)] {
            let mut covered = Vec::new();
            for at in near.find(area) {
                *looks = looks.checked_sub(1)?;
                if overlap(area, areas[at]) && !covered.contains(&at) {
                    covered.push(at);
                    cost += 4;
                    if cost >= most {
                        return Some(cost);
                    }
                }
            }
        }
        self.place += 1;
        for at in lines.find(area) {
            *looks = looks.checked_sub(1)?;
            if self.counted[at] == self.place {
                continue;
            }
            self.counted[at] = self.place;
            let [a, b] = self.lines[at];
            if meets(a, b, area) {
                cost += 1;
                // Not one more than it takes to know that another place is better.
                if cost >= most {
                    break;
                }
            }
        }
        Some(cost)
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
