//! The parts of a treemap or sunburst as they lie in the plot: what is under a place, where a
//! label fits and what is drawn.

use crate::view::tokens::Readable;
use std::borrow::Cow;
use std::f32::consts::{PI, TAU};

use rune::{Color, El, col, row, text};
use rune_kit::Kit;

use crate::model::base::effort;
use crate::model::chart::{Part, Sector, Tile};
use crate::view::render::{Patch, measure, measure_name};
use crate::view::tokens::{ChartTokens, caption, edged, measures, overline};

/// How much of its color a part keeps, so that text stays readable on it.
const FILL: f32 = 0.24;
/// The angle of one straight piece of an arc.
const ARC_STEP: f32 = PI / 60.0;
/// The distance between stripes, in points.
const STRIPE: f32 = 7.0;
/// The most stripes of one part.
const STRIPES: usize = 400;
/// How many places towards each end of a piece of a ring a label tries.
const LABEL_PLACES: usize = 12;

/// Where a part lies.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Place {
    /// `[left, top, width, height]`.
    Rect([f32; 4]),
    /// A piece of a ring: center, inner and outer radius, and the angles from the top,
    /// clockwise.
    Arc {
        center: [f32; 2],
        radii: [f32; 2],
        angles: [f32; 2],
    },
}

/// One part as laid out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Piece {
    pub(super) part: Part,
    pub(super) place: Place,
    /// 0 for a part of the focus.
    pub(super) level: usize,
    /// The place of its group among the parts of the focus.
    pub(super) group: usize,
    /// Its size in the values of the data.
    pub(super) value: f64,
}

pub(super) fn of_tile(t: &Tile) -> Piece {
    Piece {
        part: t.part,
        place: Place::Rect(t.rect.map(|v| v as f32)),
        level: t.level,
        group: t.group,
        value: t.value,
    }
}

pub(super) fn of_sector(s: &Sector, center: [f32; 2], hole: f32, ring: f32) -> Piece {
    let inner = hole + s.ring as f32 * ring;
    Piece {
        part: s.part,
        place: Place::Arc {
            center,
            radii: [inner, inner + ring],
            angles: s.turn.map(|t| t as f32 * TAU),
        },
        level: s.ring,
        group: s.group,
        value: s.value,
    }
}

/// The place at `radius` and `angle` from the top, clockwise.
fn polar([x, y]: [f32; 2], radius: f32, angle: f32) -> [f32; 2] {
    [x + radius * angle.sin(), y - radius * angle.cos()]
}

impl Place {
    pub(super) fn contains(&self, at: [f32; 2]) -> bool {
        match *self {
            Place::Rect([x, y, w, h]) => at[0] >= x && at[0] < x + w && at[1] >= y && at[1] < y + h,
            Place::Arc {
                center,
                radii,
                angles,
            } => {
                let (dx, dy) = (at[0] - center[0], at[1] - center[1]);
                let radius = dx.hypot(dy);
                let angle = dx.atan2(-dy).rem_euclid(TAU);
                radius >= radii[0] && radius < radii[1] && angle >= angles[0] && angle < angles[1]
            }
        }
    }

    /// A place in the middle, for the readout.
    pub(super) fn middle(&self) -> [f32; 2] {
        match *self {
            Place::Rect([x, y, w, h]) => [x + w / 2.0, y + h / 2.0],
            Place::Arc {
                center,
                radii,
                angles,
            } => polar(
                center,
                (radii[0] + radii[1]) / 2.0,
                (angles[0] + angles[1]) / 2.0,
            ),
        }
    }

    /// Where a text of `size` goes, if it fits (`HRC-014`): in a rectangle at its top left with
    /// `pad` beside and above it, in a piece of a ring as near to its middle as there is room.
    pub(super) fn label(&self, [wide, high]: [f32; 2], pad: [f32; 2]) -> Option<[f32; 2]> {
        match *self {
            Place::Rect([x, y, w, h]) => {
                let fits = wide + 2.0 * pad[0] <= w && high + 2.0 * pad[1] <= h;
                fits.then_some([x + pad[0], y + pad[1]])
            }
            Place::Arc {
                center,
                radii,
                angles,
            } => {
                let radius = f32::midpoint(radii[0], radii[1]);
                // From the middle towards both ends: a ring has more room at its top and bottom.
                let shares = (0..LABEL_PLACES).flat_map(|n| {
                    let off = 0.5 * n as f32 / LABEL_PLACES as f32;
                    [0.5 - off, 0.5 + off]
                });
                let mut places = shares.map(|share| {
                    let angle = angles[0] + (angles[1] - angles[0]) * share;
                    let [x, y] = polar(center, radius, angle);
                    [x - wide / 2.0, y - high / 2.0]
                });
                places.find(|&[left, top]| {
                    [0.0, 0.5, 1.0].into_iter().all(|share| {
                        let x = left + wide * share;
                        self.contains([x, top]) && self.contains([x, top + high])
                    })
                })
            }
        }
    }

    /// The outer and the inner edge of a piece of a ring.
    fn edges(center: [f32; 2], radii: [f32; 2], angles: [f32; 2]) -> [Vec<[f32; 2]>; 2] {
        let count = ((angles[1] - angles[0]) / ARC_STEP).ceil().max(1.0) as usize;
        let edge = |radius| {
            (0..=count)
                .map(|i| {
                    let share = i as f32 / count as f32;
                    polar(center, radius, angles[0] + (angles[1] - angles[0]) * share)
                })
                .collect()
        };
        [edge(radii[1]), edge(radii[0])]
    }

    fn fill(&self, color: Color) -> Patch {
        match *self {
            Place::Rect(rect) => Patch::Rect(rect, color),
            Place::Arc {
                center,
                radii,
                angles,
            } => {
                let [outer, inner] = Place::edges(center, radii, angles);
                Patch::Band(outer, inner, color)
            }
        }
    }

    pub(super) fn outline(&self, width: f32, color: Color) -> Patch {
        let points = match *self {
            Place::Rect([x, y, w, h]) => {
                // Inside the rectangle, so that the outlines of neighbours do not cover it.
                let half = width / 2.0;
                let (l, t) = (x + half, y + half);
                let (r, b) = ((x + w - half).max(l), (y + h - half).max(t));
                vec![[l, t], [r, t], [r, b], [l, b], [l, t]]
            }
            Place::Arc {
                center,
                radii,
                angles,
            } => {
                let [outer, mut inner] = Place::edges(center, radii, angles);
                inner.reverse();
                let mut points = outer;
                points.extend(inner);
                points.extend(points.first().copied());
                points
            }
        };
        Patch::Line(points, width, color)
    }

    /// Stripes: slanted for merged small parts, level for what is not assigned (`HRC-053`).
    fn stripes(&self, slanted: bool, width: f32, color: Color, out: &mut Vec<Patch>) {
        match *self {
            Place::Rect([x, y, w, h]) => {
                let span = if slanted { w + h } else { h };
                let count = ((span / STRIPE).ceil().max(0.0) as usize).min(STRIPES);
                for i in 1..count {
                    let c = i as f32 * STRIPE;
                    let (from, to) = if slanted {
                        let (a, b) = ((c - h).max(0.0), c.min(w));
                        ([x + a, y + c - a], [x + b, y + c - b])
                    } else {
                        ([x, y + c], [x + w, y + c])
                    };
                    out.push(Patch::Line(vec![from, to], width, color));
                }
            }
            Place::Arc {
                center,
                radii,
                angles,
            } => {
                if slanted {
                    let step = STRIPE / radii[1].max(1.0);
                    let count = ((angles[1] - angles[0]) / step).ceil().max(0.0) as usize;
                    for i in 1..count.min(STRIPES) {
                        let a = angles[0] + i as f32 * step;
                        let ends = vec![polar(center, radii[0], a), polar(center, radii[1], a)];
                        out.push(Patch::Line(ends, width, color));
                    }
                } else {
                    let count = ((radii[1] - radii[0]) / STRIPE).ceil().max(0.0) as usize;
                    for i in 1..count.min(STRIPES) {
                        let radius = radii[0] + i as f32 * STRIPE;
                        let [arc, _] = Place::edges(center, [radius, radius], angles);
                        out.push(Patch::Line(arc, width, color));
                    }
                }
            }
        }
    }
}

/// The last and so the topmost piece at a place.
pub(super) fn under(pieces: &[Piece], at: [f32; 2]) -> Option<usize> {
    pieces.iter().rposition(|p| p.place.contains(at))
}

/// The fills, stripes and outlines of the pieces, and the mark of the current one.
pub(super) fn patches(pieces: &[Piece], current: Option<usize>, kit: &Kit) -> Vec<Patch> {
    let tokens = kit.ext::<ChartTokens>();
    let layout = measures(kit);
    let mut out = Vec::new();
    // Quiet, so that a name on them stays readable.
    let stripe = tokens.axis.alpha(tokens.axis.a * 0.5);
    for piece in pieces {
        let series = tokens.series[piece.group % tokens.series.len()];
        let fill = match piece.part {
            Part::Node(_) => series.alpha(series.a * FILL),
            Part::Rest(_) | Part::Other { .. } => tokens.background,
        };
        out.push(piece.place.fill(fill));
        match piece.part {
            Part::Node(_) => {}
            Part::Rest(_) => piece
                .place
                .stripes(false, layout.shape.line, stripe, &mut out),
            Part::Other { .. } => piece
                .place
                .stripes(true, layout.shape.line, stripe, &mut out),
        }
        // A gap between neighbours in place of a line around each.
        out.push(piece.place.outline(layout.shape.line, tokens.background));
    }
    // A wider gap between the groups, so that they part without their colors.
    let groups = pieces.iter().filter(|p| p.level == 0);
    let wide = 1.5 * layout.shape.line_strong;
    out.extend(groups.map(|p| p.place.outline(wide, tokens.background)));
    if let Some(piece) = current.and_then(|at| pieces.iter().filter(|p| p.level == 0).nth(at)) {
        // In the color of text, which no series has.
        out.push(piece.place.outline(layout.focus_width, kit.c.text_base));
    }
    out
}

/// A name and perhaps a value, as they stand on a part.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Label {
    pub(super) name: String,
    pub(super) value: Option<String>,
    /// Whether the value stands beside the name, not below it.
    pub(super) beside: bool,
}

impl Label {
    pub(super) fn new(name: String, value: Option<String>, beside: bool) -> Label {
        let name = match effort::name(&name) {
            Cow::Owned(short) => short,
            Cow::Borrowed(_) => name,
        };
        Label {
            name,
            value,
            beside,
        }
    }

    /// The height of one line.
    pub(super) fn line(kit: &Kit) -> f32 {
        measure(kit, "0").1.ceil()
    }

    /// The width and height that it takes.
    pub(super) fn size(&self, kit: &Kit) -> [f32; 2] {
        let line = Label::line(kit);
        let name = measure_name(kit, &self.name).0.ceil();
        let Some(value) = &self.value else {
            return [name, line];
        };
        let value = measure(kit, value).0.ceil();
        if self.beside {
            [name + measures(kit).space.related + value, line]
        } else {
            [name.max(value), 2.0 * line]
        }
    }

    /// The element at a place, its letters edged with the ground where one is given.
    pub(super) fn build(self, key: String, at: [f32; 2], ground: Option<Color>, kit: &Kit) -> El {
        let [wide, _] = self.size(kit);
        let space = measures(kit).space;
        let line = Label::line(kit);
        let words = |said: String, font| {
            let write = |ink| {
                text(said.clone())
                    .readable_by(ink)
                    .font(font)
                    .color(ink)
                    .single_line()
            };
            match ground {
                Some(ground) => edged(kit.c.text_base, ground, write).h(line),
                None => write(kit.c.text_base).h(line),
            }
        };
        let frame = if self.beside {
            row().gap(space.related)
        } else {
            col()
        };
        frame
            .key(key)
            .absolute(at[0], at[1])
            // Room for what rounding adds, so that no text is cut.
            .w(wide + space.hairline)
            .a11y_hidden()
            .child(words(self.name, overline(kit)))
            .children(self.value.map(|value| words(value, caption(kit))))
    }
}
