//! What an element is drawn with: lines and areas, as with a ruler or by hand.

mod hand;
mod hatch;
pub(super) mod path;
#[cfg(test)]
mod tests;

use std::f32::consts::TAU;

use super::element::{Connector, Course, Dashes, Element, Form, Hand, Hatch, Head, Look, PenLine};
use super::freehand;
use super::geometry::{closed, course, outline};
use super::heads::{self, Part};
use hand::{Ends, Waver};

/// Which color a stroke takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Paint {
    /// The ink of the element.
    Ink,
    /// The fill of the element.
    Fill,
}

/// One thing to draw. Places are in points from the left top corner of the element's box, before it
/// is turned.
#[derive(Clone, Debug, PartialEq)]
pub enum Stroke {
    /// A line through points.
    Line {
        /// Its points.
        points: Vec<[f32; 2]>,
        /// Its width in points.
        width: f32,
        /// Its dashes.
        dashes: Dashes,
        /// Its color.
        paint: Paint,
    },
    /// A filled area with this edge, which does not cross itself.
    Area {
        /// Its corners.
        points: Vec<[f32; 2]>,
        /// Its color.
        paint: Paint,
    },
}

/// The largest radius of a round corner, in points; [`attach`](super::attach) counts on it.
const ROUND: f32 = 32.0;
/// The largest radius of a round corner of the shapes that have an outline of their own.
const ROUND_SHAPE: f32 = 12.0;
/// The width of the lines of a hatching, as a share of that of the edge.
const HATCH: f32 = 0.5;
/// How much the lines of a hatching waver, as a share of that of the edge.
const HATCH_HAND: f32 = 0.6;
/// How much the ends of an arrow waver, as a share of that of its line.
const HEAD_HAND: f32 = 0.4;
/// Lines with more corners than this are drawn in one go.
const CORNERS: usize = 64;
/// The first lane of the lines at the ends of an arrow, and of those within a shape.
const HEADS: u32 = 1_000;
const INNER: u32 = 2_000;
/// Lines with more points than this are drawn once and not twice.
const TWICE: usize = 2_000;
/// How near the ends of a pen line are to each other when it goes around an area, in points.
const NEAR: f32 = 8.0;

/// The strokes of an element, the first one at the bottom. The same element gives the same strokes
/// each time. Texts, pictures and the names of frames are not among them. An element with places that
/// are not finite, which no drawing holds, has none.
pub fn strokes(element: &Element) -> Vec<Stroke> {
    let points: &[[f32; 2]] = match &element.form {
        Form::Text(_) | Form::Image(_) | Form::Object(_) => return Vec::new(),
        Form::Line(line) => &line.points,
        Form::Pen(line) => &line.points,
        _ => &[],
    };
    let mut numbers = points.as_flattened().iter().chain(&element.area);
    if !numbers.all(|v| v.is_finite()) || !element.look.width.is_finite() {
        return Vec::new();
    }
    let mut sketch = Sketch::new(element);
    match &element.form {
        Form::Pen(line) => sketch.pen(line),
        Form::Line(line) => sketch.connector(line),
        _ => sketch.shape(element),
    }
    sketch.out
}

/// The strokes of an element while they are found.
struct Sketch {
    look: Look,
    seed: u32,
    /// How far lines leave their way, in points.
    waver: f32,
    out: Vec<Stroke>,
}

impl Sketch {
    fn new(element: &Element) -> Sketch {
        let far = match element.look.hand {
            Hand::Ruler => 0.0,
            Hand::Calm => 1.1,
            Hand::Quick => 2.6,
        };
        // A small shape would not be known again.
        let size = element.area[2].hypot(element.area[3]);
        let mut look = element.look;
        if matches!(element.form, Form::Frame(_)) {
            (look.hand, look.fill, look.round) = (Hand::Ruler, None, false);
        }
        Sketch {
            waver: if look.hand == Hand::Ruler {
                0.0
            } else {
                far * (size / 100.0).clamp(0.25, 1.0)
            },
            look,
            seed: element.seed,
            out: Vec::new(),
        }
    }

    /// Adds a line along `points`, wavering this much, with a seed of its own for each `lane`.
    fn line(&mut self, points: &[[f32; 2]], waver: f32, lane: u32, ends: Ends, width: f32) {
        let once = waver == 0.0 || self.look.dashes != Dashes::Solid || points.len() > TWICE;
        // A second line would close the gaps between dashes.
        let ends = if self.look.dashes == Dashes::Solid {
            ends
        } else {
            Ends::Held
        };
        for pass in 0..if once { 1 } else { 2 } {
            let hand = Waver {
                seed: self.seed,
                lane: lane * 2 + pass,
                far: waver,
                most: 300.0,
            };
            self.out.push(Stroke::Line {
                points: hand.along(points, ends),
                width,
                dashes: self.look.dashes,
                paint: Paint::Ink,
            });
        }
    }

    /// Adds the edge of a shape or a line, one go from corner to corner.
    fn edge(&mut self, points: &[[f32; 2]], whole: bool, ends: Ends) {
        let (waver, width) = (self.waver, self.look.width);
        let parts = if whole || waver == 0.0 {
            vec![points]
        } else {
            path::between_corners(points, CORNERS)
        };
        let closes = parts.len() == 1 && points.len() > 2 && points.first() == points.last();
        let ends = if closes && ends == Ends::Loose {
            Ends::Around
        } else {
            ends
        };
        for (at, part) in (0..).zip(parts) {
            self.line(part, waver, at, ends, width);
        }
    }

    /// Fills the area in `points`. `simple` says that its edge does not cross itself.
    fn fill(&mut self, points: &[[f32; 2]], simple: bool) {
        if self.look.fill.is_none() {
            return;
        }
        if self.look.hatch == Hatch::Solid {
            let areas = if simple {
                vec![points.to_vec()]
            } else {
                path::loops(points)
            };
            self.out
                .extend(areas.into_iter().map(|points| Stroke::Area {
                    points,
                    paint: Paint::Fill,
                }));
            return;
        }
        let (waver, width) = (self.waver * HATCH_HAND, self.look.width);
        let inset = waver + width * HATCH / 2.0;
        for (at, line) in (0..).zip(hatch::lines(points, self.look.hatch, width, inset)) {
            let hand = Waver {
                seed: self.seed ^ 0x5bd1_e995,
                lane: at,
                far: waver,
                most: 30.0,
            };
            self.out.push(Stroke::Line {
                points: hand.along(&line, Ends::Loose),
                width: width * HATCH,
                dashes: Dashes::Solid,
                paint: Paint::Fill,
            });
        }
    }

    fn shape(&mut self, element: &Element) {
        let [x, y, w, h] = element.area;
        let least = w.min(h);
        let (points, is_closed) = if matches!(element.form, Form::Ellipse) {
            (ellipse(w, h), true)
        } else {
            let mut plain = element.clone();
            plain.angle = 0.0;
            let (points, is_closed) = outline(&plain);
            let own = points.into_iter().map(|p| [p[0] - x, p[1] - y]);
            (own.collect(), is_closed)
        };
        let mut points: Vec<[f32; 2]> = points;
        let (inner, own) = match &element.form {
            Form::Shape(shape) => (shape.details([w, h]), true),
            _ => (Vec::new(), false),
        };
        // Lines within a shape may begin at its corners, which then have to stay where they are.
        let round = self.look.round && is_closed && inner.is_empty();
        let whole = round || matches!(element.form, Form::Ellipse);
        if round && !matches!(element.form, Form::Ellipse) {
            let radius = if own {
                (least / 8.0).min(ROUND_SHAPE)
            } else {
                (least / 4.0).min(ROUND)
            };
            points = path::rounded(&points, true, radius);
        }
        if is_closed {
            self.fill(&points, true);
            points.extend(points.first().copied());
        }
        self.edge(&points, whole, Ends::Loose);
        for (at, line) in (0..).zip(inner) {
            self.line(&line, self.waver, INNER + at, Ends::Held, self.look.width);
        }
    }

    fn connector(&mut self, line: &Connector) {
        let mut way = course(&line.points, line.course);
        if line.course == Course::Elbow {
            way = path::without_repeats(&way);
            if self.look.round {
                way = path::rounded(&way, false, ROUND / 2.0);
            }
        } else if closed(&line.points) {
            self.fill(&way, false);
        }
        let width = self.look.width;
        let both = line.heads.iter().all(|head| *head != Head::None);
        let room = path::length(&way) * if both { 0.4 } else { 0.5 };
        let mut cuts = [0.0; 2];
        let mut parts = Vec::new();
        for (end, head) in line.heads.into_iter().enumerate() {
            if head == Head::None {
                continue;
            }
            if end == 0 {
                way.reverse();
            }
            let drawn = heads::head(head, &way, width, room);
            if end == 0 {
                way.reverse();
            }
            cuts[end] = drawn.cut;
            parts.extend(drawn.parts);
        }
        let way = path::cut(&way, cuts);
        let whole = line.course == Course::Curved || line.course == Course::Elbow;
        self.edge(&way, whole, Ends::Held);
        self.heads(&parts);
    }

    /// The ends of an arrow, which have no dashes.
    fn heads(&mut self, parts: &[Part]) {
        let dashes = std::mem::take(&mut self.look.dashes);
        let (waver, width) = (self.waver * HEAD_HAND, self.look.width);
        for (at, part) in (0..).zip(parts) {
            if let Part::Area(points) = part {
                self.out.push(Stroke::Area {
                    points: points.clone(),
                    paint: Paint::Ink,
                });
            }
            let (Part::Line(points) | Part::Area(points)) = part;
            let mut points = points.clone();
            if matches!(part, Part::Area(_)) {
                points.extend(points.first().copied());
            }
            let sides = if waver == 0.0 {
                vec![points.as_slice()]
            } else {
                path::between_corners(&points, CORNERS)
            };
            for (side, points) in (0..).zip(sides) {
                self.line(points, waver, HEADS + at * 16 + side, Ends::Held, width);
            }
        }
        self.look.dashes = dashes;
    }

    fn pen(&mut self, line: &PenLine) {
        if let [first, .., last] = line.points.as_slice()
            && line.points.len() > 3
            && (first[0] - last[0]).hypot(first[1] - last[1]) <= NEAR
        {
            self.fill(&line.points, false);
        }
        if self.look.dashes != Dashes::Solid && line.points.len() > 1 {
            self.out.push(Stroke::Line {
                points: line.points.clone(),
                width: self.look.width,
                dashes: self.look.dashes,
                paint: Paint::Ink,
            });
            return;
        }
        let areas = freehand::areas(line, self.look.width);
        self.out
            .extend(areas.into_iter().map(|points| Stroke::Area {
                points,
                paint: Paint::Ink,
            }));
    }
}

/// An ellipse in a box of this size, with more parts the larger it is.
fn ellipse(w: f32, h: f32) -> Vec<[f32; 2]> {
    let parts = ((w.max(h).sqrt() * 4.0) as usize).clamp(24, 256);
    let part = |i: usize| {
        let (sin, cos) = (i as f32 / parts as f32 * TAU).sin_cos();
        [(1.0 + cos) * w / 2.0, (1.0 + sin) * h / 2.0]
    };
    (0..parts).map(part).collect()
}
