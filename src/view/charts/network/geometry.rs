//! The parts of a treemap or sunburst as they lie in the plot: what is under a place, where a
//! label fits and what is drawn.

use std::f32::consts::{PI, TAU};

use rune::Color;
use rune_kit::Kit;

use crate::model::chart::{Part, Sector, Tile};
use crate::view::render::{Patch, measure};
use crate::view::tokens::{ChartTokens, measures};

/// How much of its color a part keeps, so that text stays readable on it.
const FILL: f32 = 0.22;
/// The angle of one straight piece of an arc.
const ARC_STEP: f32 = PI / 60.0;
/// The distance between stripes, in points.
const STRIPE: f32 = 7.0;
/// The most stripes of one part.
const STRIPES: usize = 400;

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
    /// `pad` around it, in a piece of a ring about its middle.
    pub(super) fn label(&self, [wide, high]: [f32; 2], pad: f32) -> Option<[f32; 2]> {
        match *self {
            Place::Rect([x, y, w, h]) => {
                (wide + 2.0 * pad <= w && high <= h).then_some([x + pad, y])
            }
            Place::Arc { .. } => {
                let [cx, cy] = self.middle();
                let (left, top) = (cx - wide / 2.0, cy - high / 2.0);
                let corners = [
                    [left, top],
                    [left + wide, top],
                    [left, top + high],
                    [left + wide, top + high],
                    [cx, top],
                    [cx, top + high],
                ];
                corners
                    .iter()
                    .all(|&c| self.contains(c))
                    .then_some([left, top])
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
                .stripes(false, layout.shape.line, tokens.axis, &mut out),
            Part::Other { .. } => {
                piece
                    .place
                    .stripes(true, layout.shape.line, tokens.axis, &mut out)
            }
        }
        out.push(piece.place.outline(layout.shape.line, series));
        if piece.level == 0 {
            // A gap between the groups, so that they part without their colors.
            out.push(
                piece
                    .place
                    .outline(layout.shape.line_strong, tokens.background),
            );
        }
    }
    if let Some(piece) = current.and_then(|at| pieces.iter().filter(|p| p.level == 0).nth(at)) {
        // In the color of text, which no series has, and wider than any outline of a part.
        let width = layout.focus_width + layout.shape.line;
        out.push(piece.place.outline(width, kit.c.text_base));
    }
    out
}

/// The size of the widest of `lines` and the height of all of them.
pub(super) fn block(lines: &[String], kit: &Kit) -> [f32; 2] {
    let line = measure(kit, "0").1.ceil();
    let wide = lines.iter().map(|l| measure(kit, l).0).fold(0.0, f32::max);
    [wide.ceil(), line * lines.len() as f32]
}
