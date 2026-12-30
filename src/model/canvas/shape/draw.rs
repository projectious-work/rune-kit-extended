//! The lines of the shapes. Angles count in full turns with the clock: 0 is right, 0.25 is below.

use std::f32::consts::TAU;

use super::Outline;
use crate::model::canvas::geometry::around;

/// The straight parts of a full turn and of one curve.
const TURN: f32 = 64.0;
const CURVE: usize = 24;
/// How deep a curve of the third degree has to pull for a wave of the height 1: the root of 12.
const PULL: f32 = 3.464_101_6;

type Points = Vec<[f32; 2]>;

/// A line that is being drawn.
#[derive(Default)]
struct Pen(Points);

impl Pen {
    fn through(points: &[[f32; 2]]) -> Pen {
        Pen(points.to_vec())
    }

    fn to(mut self, points: &[[f32; 2]]) -> Pen {
        self.0.extend_from_slice(points);
        self
    }

    /// A part of an ellipse around `middle`, with both of its ends.
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "at most a few turns"
    )]
    fn arc(mut self, middle: [f32; 2], radii: [f32; 2], from: f32, to: f32) -> Pen {
        let count = ((to - from).abs() * TURN).ceil().max(1.0) as usize;
        self.0.extend((0..=count).map(|i| {
            let at = from + (to - from) * i as f32 / count as f32;
            on(middle, radii, at)
        }));
        self
    }

    /// A curve of the third degree from the last point.
    fn curve(mut self, first: [f32; 2], second: [f32; 2], end: [f32; 2]) -> Pen {
        let start = self.0.last().copied().unwrap_or_default();
        self.0.extend((1..=CURVE).map(|i| {
            let t = i as f32 / CURVE as f32;
            let u = 1.0 - t;
            [0, 1].map(|k| {
                u * u * u * start[k]
                    + 3.0 * u * u * t * first[k]
                    + 3.0 * u * t * t * second[k]
                    + t * t * t * end[k]
            })
        }));
        self
    }

    /// A wave from the last point to one at the same height: first up, then down as seen from the right.
    fn wave(self, to_x: f32, high: f32) -> Pen {
        let [x, y] = self.0.last().copied().unwrap_or_default();
        let step = (to_x - x) / 3.0;
        let side = if to_x < x { 1.0 } else { -1.0 };
        let pull = high * PULL * side;
        self.curve([x + step, y - pull], [to_x - step, y + pull], [to_x, y])
    }

    /// The points without those that stand on the one before.
    fn done(mut self) -> Points {
        let same = |a: &[f32; 2], b: &[f32; 2]| (a[0] - b[0]).hypot(a[1] - b[1]) < 0.001;
        self.0.dedup_by(|a, b| same(a, b));
        while self.0.len() > 1 && same(&self.0[0], &self.0[self.0.len() - 1]) {
            self.0.pop();
        }
        self.0
    }
}

/// The point of an ellipse at an angle.
fn on([x, y]: [f32; 2], radii: [f32; 2], at: f32) -> [f32; 2] {
    let (sin, cos) = (at * TAU).sin_cos();
    [x + radii[0] * cos, y + radii[1] * sin]
}

/// The points stretched so that they touch all sides of the box.
fn filling(points: &[[f32; 2]], [w, h]: [f32; 2]) -> Points {
    let [x, y, wide, high] = around(points);
    let place = |p: &[f32; 2]| [(p[0] - x) / wide * w, (p[1] - y) / high * h];
    points.iter().map(place).collect()
}

fn polygon(corners: u8, from: f32) -> Points {
    let corner = |i| on([0.0; 2], [1.0; 2], from + f32::from(i) / f32::from(corners));
    (0..corners).map(corner).collect()
}

fn star() -> Points {
    let point = |i: u8| {
        let far = if i.is_multiple_of(2) { 1.0 } else { 0.42 };
        on([0.0; 2], [far; 2], -0.25 + f32::from(i) / 10.0)
    };
    (0..10).map(point).collect()
}

/// Half circles around an ellipse, uneven as those of a cloud.
fn cloud() -> Points {
    const ANCHORS: [f32; 8] = [0.03, 0.14, 0.26, 0.38, 0.49, 0.62, 0.77, 0.9];
    let at = |i: usize| on([0.0; 2], [1.0, 0.62], ANCHORS[i % ANCHORS.len()]);
    let mut pen = Pen::default();
    for i in 0..ANCHORS.len() {
        let ([ax, ay], [bx, by]) = (at(i), at(i + 1));
        let middle = [f32::midpoint(ax, bx), f32::midpoint(ay, by)];
        let from = (ay - middle[1]).atan2(ax - middle[0]) / TAU;
        let far = (ax - bx).hypot(ay - by) / 2.0;
        pen = pen.arc(middle, [far; 2], from, from + 0.5);
    }
    pen.done()
}

fn mirrored(points: Points, wide: f32) -> Points {
    points
        .into_iter()
        .rev()
        .map(|[x, y]| [wide - x, y])
        .collect()
}

/// Right becomes down; the way around stays with the clock.
fn upright(points: Points) -> Points {
    points.into_iter().rev().map(|[x, y]| [y, x]).collect()
}

fn flipped(points: Points, high: f32) -> Points {
    points
        .into_iter()
        .rev()
        .map(|[x, y]| [x, high - y])
        .collect()
}

/// How long the head of a block arrow is.
fn head([w, h]: [f32; 2]) -> f32 {
    (h * 0.6).min(w * 0.5)
}

fn arrow([w, h]: [f32; 2]) -> Points {
    let (neck, top, below) = (w - head([w, h]), h * 0.25, h * 0.75);
    vec![
        [0.0, top],
        [neck, top],
        [neck, 0.0],
        [w, h / 2.0],
        [neck, h],
        [neck, below],
        [0.0, below],
    ]
}

fn arrow_both([w, h]: [f32; 2]) -> Points {
    let head = (h * 0.6).min(w * 0.35);
    let (left, right, top, below) = (head, w - head, h * 0.25, h * 0.75);
    vec![
        [0.0, h / 2.0],
        [left, 0.0],
        [left, top],
        [right, top],
        [right, 0.0],
        [w, h / 2.0],
        [right, h],
        [right, below],
        [left, below],
        [left, h],
    ]
}

/// How deep a brace or a bracket reaches into its box.
fn depth([w, h]: [f32; 2]) -> f32 {
    (h * 0.16).min(w * 0.5)
}

fn brace(size: [f32; 2]) -> Points {
    let h = size[1];
    let deep = depth(size);
    let [rx, ry] = [deep / 2.0, h * 0.08];
    Pen::default()
        .arc([deep, h - ry], [rx, ry], 0.25, 0.5)
        .arc([0.0, h / 2.0 + ry], [rx, ry], 0.0, -0.25)
        .arc([0.0, h / 2.0 - ry], [rx, ry], 0.25, 0.0)
        .arc([deep, ry], [rx, ry], 0.5, 0.75)
        .done()
}

fn bracket(size: [f32; 2]) -> Points {
    let (deep, h) = (depth(size), size[1]);
    vec![[deep, h], [0.0, h], [0.0, 0.0], [deep, 0.0]]
}

/// The wave below a document.
fn wave_of(h: f32) -> f32 {
    h * 0.1
}

/// How far the papers of a pile stand apart.
fn pile([w, h]: [f32; 2]) -> f32 {
    w.min(h) * 0.07
}

fn documents(size: [f32; 2]) -> Points {
    let [w, h] = size;
    let d = pile(size);
    let low = h - wave_of(h);
    Pen::through(&[
        [0.0, 2.0 * d],
        [d, 2.0 * d],
        [d, d],
        [2.0 * d, d],
        [2.0 * d, 0.0],
        [w, 0.0],
        [w, low - 2.0 * d],
        [w - d, low - 2.0 * d],
        [w - d, low - d],
        [w - 2.0 * d, low - d],
        [w - 2.0 * d, low],
    ])
    .wave(0.0, wave_of(h))
    .done()
}

/// The half height of the rim of a standing cylinder.
fn rim([w, h]: [f32; 2]) -> f32 {
    (w * 0.15).min(h * 0.2)
}

/// The radius of the round end at the right of a display or a delay.
fn end([w, h]: [f32; 2]) -> f32 {
    (h / 2.0).min(w * 0.4)
}

/// The head of a person: its radius, and the half width of the neck.
fn head_of([w, h]: [f32; 2]) -> [f32; 2] {
    let r = (h * 0.24).min(w * 0.3);
    [r, r * 0.45]
}

fn person([w, h]: [f32; 2]) -> Points {
    let [r, neck] = head_of([w, h]);
    let middle = w / 2.0;
    // Where the head meets the neck, and the shoulders.
    let gap = (neck / r).asin() / TAU;
    let shoulders = [w / 2.0, h - 2.1 * r];
    let side = (neck / shoulders[0]).acos() / TAU;
    Pen::default()
        .arc([middle, h], shoulders, 0.5, 0.5 + side)
        .arc([middle, r], [r, r], 0.25 + gap, 1.25 - gap)
        .arc([middle, h], shoulders, 1.0 - side, 1.0)
        .done()
}

/// How high the box of a bubble is, above its tip.
const BUBBLE: f32 = 0.78;

fn basic(kind: Outline, size: [f32; 2]) -> Points {
    let [w, h] = size;
    let least = w.min(h);
    match kind {
        Outline::Triangle => vec![[w / 2.0, 0.0], [w, h], [0.0, h]],
        Outline::RightTriangle => vec![[0.0, 0.0], [w, h], [0.0, h]],
        Outline::Parallelogram => vec![[w * 0.2, 0.0], [w, 0.0], [w * 0.8, h], [0.0, h]],
        Outline::Trapezoid => vec![[w * 0.2, 0.0], [w * 0.8, 0.0], [w, h], [0.0, h]],
        Outline::Pentagon => filling(&polygon(5, -0.25), size),
        Outline::Hexagon => vec![
            [w * 0.2, 0.0],
            [w * 0.8, 0.0],
            [w, h / 2.0],
            [w * 0.8, h],
            [w * 0.2, h],
            [0.0, h / 2.0],
        ],
        Outline::Octagon => filling(&polygon(8, 1.0 / 16.0), size),
        Outline::Star => filling(&star(), size),
        Outline::Cross => {
            let arm = least / 3.0;
            let [l, r] = [(w - arm) / 2.0, (w + arm) / 2.0];
            let [t, b] = [(h - arm) / 2.0, (h + arm) / 2.0];
            #[rustfmt::skip]
            let corners = [
                [l, 0.0], [r, 0.0], [r, t], [w, t], [w, b], [r, b],
                [r, h], [l, h], [l, b], [0.0, b], [0.0, t], [l, t],
            ];
            corners.to_vec()
        }
        Outline::Cloud => filling(&cloud(), size),
        Outline::Cube => {
            let d = least * 0.22;
            let top = [[0.0, d], [d, 0.0], [w, 0.0]];
            let below = [[w, h - d], [w - d, h], [0.0, h]];
            top.into_iter().chain(below).collect()
        }
        Outline::Person => person(size),
        Outline::SpeechBox => {
            let b = h * BUBBLE;
            let tip = [[w * 0.38, b], [w * 0.14, h], [w * 0.18, b]];
            let mut out = vec![[0.0, 0.0], [w, 0.0], [w, b]];
            out.extend(tip);
            out.push([0.0, b]);
            out
        }
        Outline::SpeechOval => {
            let radii = [w / 2.0, h * BUBBLE / 2.0];
            Pen::default()
                .arc(radii, radii, 0.4, 1.31)
                .to(&[[w * 0.12, h]])
                .done()
        }
        Outline::FoldedPaper => {
            let c = least * 0.22;
            vec![[0.0, 0.0], [w - c, 0.0], [w, c], [w, h], [0.0, h]]
        }
        _ => flow(kind, size),
    }
}

fn flow(kind: Outline, size: [f32; 2]) -> Points {
    let [w, h] = size;
    let least = w.min(h);
    match kind {
        Outline::Terminator => {
            let r = least / 2.0;
            Pen::default()
                .arc([r, r], [r; 2], 0.5, 0.75)
                .arc([w - r, r], [r; 2], 0.75, 1.0)
                .arc([w - r, h - r], [r; 2], 0.0, 0.25)
                .arc([r, h - r], [r; 2], 0.25, 0.5)
                .done()
        }
        Outline::Document => {
            let high = wave_of(h);
            Pen::through(&[[0.0, 0.0], [w, 0.0], [w, h - high]])
                .wave(0.0, high)
                .done()
        }
        Outline::Documents => documents(size),
        Outline::PaperTape => {
            let high = wave_of(h);
            Pen::through(&[[0.0, high]])
                .wave(w, high)
                .to(&[[w, h - high]])
                .wave(0.0, high)
                .done()
        }
        Outline::Cylinder => {
            let radii = [w / 2.0, rim(size)];
            Pen::default()
                .arc([w / 2.0, radii[1]], radii, 0.5, 1.0)
                .arc([w / 2.0, h - radii[1]], radii, 0.0, 0.5)
                .done()
        }
        Outline::DirectData => upright(flow(Outline::Cylinder, [h, w])),
        Outline::StoredData => {
            let r = (w * 0.15).min(h * 0.4);
            Pen::default()
                .arc([w, h / 2.0], [r, h / 2.0], 0.75, 0.25)
                .arc([r, h / 2.0], [r, h / 2.0], 0.25, 0.75)
                .done()
        }
        Outline::PunchedCard => {
            let c = least * 0.25;
            vec![[c, 0.0], [w, 0.0], [w, h], [0.0, h], [0.0, c]]
        }
        Outline::ManualInput => vec![[0.0, h * 0.25], [w, 0.0], [w, h], [0.0, h]],
        Outline::ManualOperation => vec![[0.0, 0.0], [w, 0.0], [w * 0.84, h], [w * 0.16, h]],
        Outline::Display => {
            let (r, s) = (end(size) * 0.6, w * 0.2);
            Pen::default()
                .arc([w - r, h / 2.0], [r, h / 2.0], 0.75, 1.25)
                .to(&[[s, h]])
                .curve([s * 0.7, h], [s * 0.3, h * 0.75], [0.0, h / 2.0])
                .curve([s * 0.3, h * 0.25], [s * 0.7, 0.0], [s, 0.0])
                .done()
        }
        Outline::Delay => {
            let r = end(size);
            Pen::through(&[[0.0, 0.0]])
                .arc([w - r, h / 2.0], [r, h / 2.0], 0.75, 1.25)
                .to(&[[0.0, h]])
                .done()
        }
        Outline::LoopLimit => {
            let c = least * 0.25;
            vec![[c, 0.0], [w - c, 0.0], [w, c], [w, h], [0.0, h], [0.0, c]]
        }
        Outline::OffPage => {
            let low = h * 0.65;
            vec![[0.0, 0.0], [w, 0.0], [w, low], [w / 2.0, h], [0.0, low]]
        }
        Outline::Merge => vec![[0.0, 0.0], [w, 0.0], [w / 2.0, h]],
        Outline::Junction | Outline::Or => {
            let radii = [w / 2.0, h / 2.0];
            Pen::default().arc(radii, radii, 0.0, 1.0).done()
        }
        Outline::Collate => {
            // A narrow waist, as the edge may not cross itself.
            let (m, waist) = (w / 2.0, w * 0.02);
            let right = [[0.0, 0.0], [w, 0.0], [m + waist, h / 2.0]];
            let left = [[w, h], [0.0, h], [m - waist, h / 2.0]];
            right.into_iter().chain(left).collect()
        }
        Outline::Sort => vec![[w / 2.0, 0.0], [w, h / 2.0], [w / 2.0, h], [0.0, h / 2.0]],
        _ => vec![[0.0, 0.0], [w, 0.0], [w, h], [0.0, h]],
    }
}

/// The edge of a shape in its box.
pub(super) fn edge(kind: Outline, [w, h]: [f32; 2]) -> Points {
    // A box without a width or a height, as while one is drawn, still gives finite numbers.
    let size = [w.max(0.001), h.max(0.001)];
    let [w, h] = size;
    match kind {
        Outline::ArrowRight => arrow(size),
        Outline::ArrowLeft => mirrored(arrow(size), w),
        Outline::ArrowDown => upright(arrow([h, w])),
        Outline::ArrowUp => flipped(upright(arrow([h, w])), h),
        Outline::ArrowBoth => arrow_both(size),
        Outline::Chevron | Outline::ChevronStart => {
            let p = notch(size);
            let mut out = vec![[0.0, 0.0], [w - p, 0.0], [w, h / 2.0], [w - p, h], [0.0, h]];
            if kind == Outline::Chevron {
                out.push([p, h / 2.0]);
            }
            out
        }
        Outline::BraceLeft => brace(size),
        Outline::BraceRight => mirrored(brace(size), w),
        Outline::BracketLeft => bracket(size),
        Outline::BracketRight => mirrored(bracket(size), w),
        _ => basic(kind, size),
    }
}

/// How deep the point of a chevron is.
fn notch([w, h]: [f32; 2]) -> f32 {
    (h * 0.4).min(w * 0.3)
}

/// The lines within a shape.
pub(super) fn details(kind: Outline, size: [f32; 2]) -> Vec<Points> {
    let [w, h] = size;
    let least = w.min(h);
    match kind {
        Outline::Cube => {
            let d = least * 0.22;
            vec![
                vec![[0.0, d], [w - d, d], [w - d, h]],
                vec![[w - d, d], [w, 0.0]],
            ]
        }
        Outline::FoldedPaper => {
            let c = least * 0.22;
            vec![vec![[w - c, 0.0], [w - c, c], [w, c]]]
        }
        Outline::Subprocess => [w * 0.1, w * 0.9].map(|x| vec![[x, 0.0], [x, h]]).to_vec(),
        Outline::InternalStorage => {
            let i = least * 0.15;
            vec![vec![[i, 0.0], [i, h]], vec![[0.0, i], [w, i]]]
        }
        Outline::Documents => {
            let d = pile(size);
            let low = h - wave_of(h);
            let paper = |i: f32| {
                let right = w - (2.0 - i) * d;
                vec![
                    [(1.0 + i) * d, (2.0 - i) * d],
                    [right, (2.0 - i) * d],
                    [right, low - (1.0 + i) * d],
                ]
            };
            vec![paper(0.0), paper(1.0)]
        }
        Outline::Cylinder => {
            let radii = [w / 2.0, rim(size)];
            vec![Pen::default().arc([w / 2.0, radii[1]], radii, 0.0, 0.5).0]
        }
        Outline::DirectData => {
            let r = rim([h, w]);
            let radii = [r, h / 2.0];
            vec![Pen::default().arc([w - r, h / 2.0], radii, 0.25, 0.75).0]
        }
        Outline::Junction => {
            let radii = [w / 2.0, h / 2.0];
            let line = |at: f32| vec![on(radii, radii, at), on(radii, radii, at + 0.5)];
            vec![line(0.125), line(0.375)]
        }
        Outline::Or => vec![
            vec![[w / 2.0, 0.0], [w / 2.0, h]],
            vec![[0.0, h / 2.0], [w, h / 2.0]],
        ],
        Outline::Sort => vec![vec![[0.0, h / 2.0], [w, h / 2.0]]],
        _ => Vec::new(),
    }
}

/// Where a label stands: a box between two corners.
pub(super) fn room(kind: Outline, size: [f32; 2]) -> [f32; 4] {
    let [w, h] = size;
    let least = w.min(h);
    let between = |l: f32, t: f32, r: f32, b: f32| [l, t, (r - l).max(0.0), (b - t).max(0.0)];
    let shares = |l: f32, t: f32, r: f32, b: f32| between(w * l, h * t, w * r, h * b);
    match kind {
        Outline::Triangle => shares(0.26, 0.52, 0.74, 1.0),
        Outline::RightTriangle => shares(0.0, 0.5, 0.5, 1.0),
        Outline::Parallelogram => shares(0.2, 0.0, 0.8, 1.0),
        Outline::Trapezoid => shares(0.2, 0.0, 0.8, 1.0),
        Outline::ManualOperation => shares(0.16, 0.0, 0.84, 1.0),
        Outline::Pentagon => shares(0.18, 0.28, 0.82, 0.96),
        Outline::Hexagon => shares(0.13, 0.17, 0.87, 0.83),
        Outline::Octagon => shares(0.15, 0.15, 0.85, 0.85),
        Outline::Star => shares(0.3, 0.38, 0.7, 0.7),
        Outline::Cross => {
            let arm = least / 3.0;
            between(0.0, (h - arm) / 2.0, w, (h + arm) / 2.0)
        }
        Outline::Cloud => shares(0.16, 0.24, 0.84, 0.78),
        Outline::Cube => between(0.0, least * 0.22, w - least * 0.22, h),
        Outline::Person => {
            let top = 2.1 * head_of(size)[0];
            between(w * 0.14, h - (h - top) * 0.68, w * 0.86, h)
        }
        Outline::Terminator => between(
            least * 0.15,
            least * 0.15,
            w - least * 0.15,
            h - least * 0.15,
        ),
        Outline::Subprocess => shares(0.1, 0.0, 0.9, 1.0),
        Outline::Document => shares(0.0, 0.0, 1.0, 0.8),
        Outline::Documents => {
            let d = pile(size);
            between(0.0, 2.0 * d, w - 2.0 * d, h * 0.8)
        }
        Outline::Cylinder => between(0.0, 2.0 * rim(size), w, h - rim(size)),
        Outline::DirectData => {
            let r = rim([h, w]);
            between(r, 0.0, w - 2.0 * r, h)
        }
        Outline::StoredData => {
            let r = (w * 0.15).min(h * 0.4);
            between(r, 0.0, w - r, h)
        }
        Outline::InternalStorage => between(least * 0.15, least * 0.15, w, h),
        Outline::PaperTape => shares(0.0, 0.2, 1.0, 0.8),
        Outline::PunchedCard => between(least * 0.125, least * 0.125, w, h),
        Outline::ManualInput => shares(0.0, 0.25, 1.0, 1.0),
        Outline::Display => between(w * 0.12, h * 0.12, w - end(size) * 0.2, h * 0.88),
        Outline::Delay => {
            let r = end(size);
            between(0.0, h * 0.1, w - r * 0.42, h * 0.9)
        }
        Outline::LoopLimit => between(least * 0.125, least * 0.125, w - least * 0.125, h),
        Outline::OffPage => shares(0.0, 0.0, 1.0, 0.65),
        Outline::Merge => shares(0.26, 0.0, 0.74, 0.48),
        Outline::Junction | Outline::Or => shares(0.15, 0.15, 0.85, 0.85),
        Outline::Collate => shares(0.26, 0.0, 0.74, 0.24),
        Outline::Sort => shares(0.25, 0.25, 0.75, 0.75),
        Outline::ArrowRight => between(0.0, h * 0.25, w - head(size) / 2.0, h * 0.75),
        Outline::ArrowLeft => between(head(size) / 2.0, h * 0.25, w, h * 0.75),
        Outline::ArrowDown => between(w * 0.25, 0.0, w * 0.75, h - head([h, w]) / 2.0),
        Outline::ArrowUp => between(w * 0.25, head([h, w]) / 2.0, w * 0.75, h),
        Outline::ArrowBoth => {
            let half = (h * 0.6).min(w * 0.35) / 2.0;
            between(half, h * 0.25, w - half, h * 0.75)
        }
        Outline::Chevron => between(notch(size), 0.0, w - notch(size), h),
        Outline::ChevronStart => between(0.0, 0.0, w - notch(size), h),
        Outline::SpeechBox => shares(0.0, 0.0, 1.0, BUBBLE),
        Outline::SpeechOval => shares(0.15, 0.15 * BUBBLE, 0.85, 0.85 * BUBBLE),
        Outline::FoldedPaper => between(0.0, least * 0.22, w, h),
        Outline::BraceLeft | Outline::BracketLeft => between(depth(size), 0.0, w, h),
        Outline::BraceRight | Outline::BracketRight => between(0.0, 0.0, w - depth(size), h),
    }
}
