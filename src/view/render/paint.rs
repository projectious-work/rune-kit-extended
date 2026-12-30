//! From primitives and roles to a Rune shape and colors.

use rune::{Color, LineCap, Shape, StrokeStyle};
use rune_kit::Kit;

use crate::model::plot::{MarkerShape, PaintRole, Primitive, StrokePattern};
use crate::view::tokens::{ChartTokens, PlanningTokens};

/// How much of its opacity an area and the selection keep.
const AREA_OPACITY: f32 = 0.25;
const SELECTION_OPACITY: f32 = 0.2;
const BAND_OPACITY: f32 = 0.2;
/// How much of its color the open part of a bar has, and that of a summary, which has no edge.
const OPEN_SHARE: f32 = 0.22;
const SUMMARY_SHARE: f32 = 0.45;
/// What is left of these shares on a dark ground, where the same share looks much brighter.
const ON_DARK: f32 = 0.5;
/// The radius of the corners of a bar.
const BAR_RADIUS: f32 = 2.0;

/// The colors of all roles, taken from the design tokens (`paint_role`).
#[derive(Clone, Copy, Debug)]
pub(super) struct Paints {
    background: Color,
    grid: Color,
    axis: Color,
    series: [Color; 5],
    gain: Color,
    loss: Color,
    task: Color,
    crosshair: Color,
    hover: Color,
    annotation: Color,
    preview: Color,
    whisker: Color,
    /// Non-working time, summary, milestone, open part, dependency, today, pending, the
    /// planned dates and what is critical.
    plan: [Color; 9],
}

fn faded(color: Color, share: f32) -> Color {
    color.alpha(color.a * share)
}

impl Paints {
    pub(super) fn of(kit: &Kit) -> Paints {
        let chart = kit.ext::<ChartTokens>();
        let planning = kit.ext::<PlanningTokens>();
        Paints {
            background: chart.background,
            grid: chart.grid_line,
            axis: chart.axis,
            series: chart.series,
            gain: chart.gain,
            loss: chart.loss,
            task: planning.task,
            crosshair: chart.crosshair,
            hover: chart.selection,
            annotation: chart.annotation,
            preview: planning.preview,
            // It lies on bars and on the ground, so it is as strong as text.
            whisker: kit.c.text_base,
            plan: [
                planning.non_working,
                planning.summary,
                planning.milestone,
                planning.open,
                planning.dependency,
                planning.today,
                planning.pending,
                planning.baseline,
                planning.conflict,
            ],
        }
    }

    fn series(&self, n: u8) -> Color {
        self.series[usize::from(n) % self.series.len()]
    }

    /// The color of the open part of a bar of the color `ink`.
    fn pale(&self, ink: Color, share: f32) -> Color {
        let ground = self.plan[3];
        let bright = |c: Color| c.r + c.g + c.b;
        let dark = bright(ground) < bright(ink);
        ground.mix(ink, if dark { share * ON_DARK } else { share })
    }

    pub(super) fn color(&self, role: PaintRole) -> Color {
        match role {
            PaintRole::Background => self.background,
            PaintRole::Grid => self.grid,
            PaintRole::Axis => self.axis,
            PaintRole::Series(n) => self.series(n),
            PaintRole::Area(n) => faded(self.series(n), AREA_OPACITY),
            PaintRole::Gain => self.gain,
            PaintRole::Loss => self.loss,
            PaintRole::Task => self.task,
            PaintRole::Crosshair => self.crosshair,
            PaintRole::Hover => self.hover,
            PaintRole::Selection => faded(self.hover, SELECTION_OPACITY),
            PaintRole::Annotation => self.annotation,
            PaintRole::Preview => self.preview,
            PaintRole::NonWorking => self.plan[0],
            PaintRole::Summary => self.plan[1],
            PaintRole::Milestone => self.plan[2],
            PaintRole::Open => self.pale(self.task, OPEN_SHARE),
            PaintRole::CriticalOpen => self.pale(self.plan[8], OPEN_SHARE),
            PaintRole::SummaryOpen => self.pale(self.plan[1], SUMMARY_SHARE),
            PaintRole::Dependency => self.plan[4],
            PaintRole::Today => self.plan[5],
            PaintRole::Pending => self.plan[6],
            PaintRole::Baseline => self.pale(self.plan[7], SUMMARY_SHARE),
            PaintRole::Critical => self.plan[8],
            PaintRole::Above => faded(self.gain, AREA_OPACITY),
            PaintRole::Below => faded(self.loss, AREA_OPACITY),
            PaintRole::Whisker => self.whisker,
        }
    }

    /// The colors as bits: what makes a cached drawing stale besides its primitives. The faded
    /// colors follow from the others.
    pub(super) fn bits(&self) -> [[u32; 4]; 25] {
        let [s0, s1, s2, s3, s4] = self.series;
        let [p0, p1, p2, p3, p4, p5, p6, p7, p8] = self.plan;
        [
            self.background,
            self.grid,
            self.axis,
            s0,
            s1,
            s2,
            s3,
            s4,
            self.gain,
            self.loss,
            self.task,
            self.crosshair,
            self.hover,
            self.annotation,
            self.preview,
            self.whisker,
            p0,
            p1,
            p2,
            p3,
            p4,
            p5,
            p6,
            p7,
            p8,
        ]
        .map(|c| [c.r, c.g, c.b, c.a].map(f32::to_bits))
    }
}

/// Adds a triangle, unless its corners lie on a line: where an area begins or ends in a point,
/// one of its two triangles is empty, and Rune fills the box around such a one.
fn facet(corners: &mut Vec<[f32; 2]>, [a, b, c]: [[f32; 2]; 3]) {
    let twice = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]);
    if twice.abs() > 1e-3 {
        corners.extend([a, b, c]);
    }
}

/// The area between a line and a height, as two triangles for each segment, or two that meet on
/// that height where the segment crosses it: a polygon around all of it would cross itself.
fn area(shape: Shape, points: &[[f32; 2]], base: f32, color: Color) -> Shape {
    let mut corners = Vec::with_capacity(points.len().saturating_sub(1) * 6);
    for pair in points.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let (a0, b0) = ([a[0], base], [b[0], base]);
        let (above_a, above_b) = (a[1] - base, b[1] - base);
        if above_a * above_b < 0.0 {
            let t = above_a / (above_a - above_b);
            let meet = [a[0] + (b[0] - a[0]) * t, base];
            facet(&mut corners, [a, meet, a0]);
            facet(&mut corners, [meet, b, b0]);
        } else {
            facet(&mut corners, [a, b, b0]);
            facet(&mut corners, [a, b0, a0]);
        }
    }
    shape.triangles(corners, [color])
}

/// The area between two lines with corners at the same x, as triangles.
fn ribbon(shape: Shape, upper: &[[f32; 2]], lower: &[[f32; 2]], color: Color) -> Shape {
    let mut corners = Vec::with_capacity(upper.len().saturating_sub(1) * 6);
    for (a, b) in upper.windows(2).zip(lower.windows(2)) {
        facet(&mut corners, [a[0], a[1], b[1]]);
        facet(&mut corners, [a[0], b[1], b[0]]);
    }
    shape.triangles(corners, [color])
}

fn polyline(
    shape: Shape,
    points: &[[f32; 2]],
    width: f32,
    pattern: StrokePattern,
    color: Color,
) -> Shape {
    let dashes: [f32; 2] = match pattern {
        StrokePattern::Solid => return shape.stroke(points.to_vec(), width, color),
        StrokePattern::Dashed => [6.0, 4.0],
        StrokePattern::Dotted => [1.5, 3.0],
    };
    // Flat ends keep the gaps at their length.
    let style = StrokeStyle::new()
        .with_cap(LineCap::Butt)
        .with_dash_array(dashes);
    shape.stroke_styled(points.to_vec(), false, width, style, color)
}

fn marker(shape: Shape, [x, y]: [f32; 2], size: f32, kind: MarkerShape, color: Color) -> Shape {
    let r = size / 2.0;
    let square = [x - r, y - r, size, size];
    match kind {
        MarkerShape::Circle => shape.rounded_rect(square, r, color),
        MarkerShape::Square => shape.rect(square, color),
        MarkerShape::Triangle => {
            shape.fill(vec![[x, y - r], [x + r, y + r], [x - r, y + r]], color)
        }
        MarkerShape::Diamond => {
            shape.fill(vec![[x, y - r], [x + r, y], [x, y + r], [x - r, y]], color)
        }
    }
}

/// The shape that draws `primitives` in order.
pub(super) fn shape(primitives: &[Primitive], paints: &Paints) -> Shape {
    primitives.iter().fold(
        Shape::with_capacity(primitives.len()),
        |shape, primitive| match primitive {
            // A reference band lies behind the data.
            Primitive::Rect {
                rect,
                role: PaintRole::Annotation,
            } => shape.rect(*rect, faded(paints.annotation, BAND_OPACITY)),
            Primitive::Rect {
                rect,
                role: role @ (PaintRole::Task | PaintRole::Critical),
            } => shape.rounded_rect(*rect, BAR_RADIUS.min(rect[2] / 2.0), paints.color(*role)),
            Primitive::Rect { rect, role } => shape.rect(*rect, paints.color(*role)),
            Primitive::Polyline {
                points,
                width,
                pattern,
                role,
            } => polyline(shape, points, *width, *pattern, paints.color(*role)),
            Primitive::Segment {
                from,
                to,
                width,
                role,
            } => shape.segment(*from, *to, *width, LineCap::Butt, paints.color(*role)),
            Primitive::Marker {
                at,
                size,
                shape: kind,
                role,
            } => marker(shape, *at, *size, *kind, paints.color(*role)),
            Primitive::Area { points, base, role } => {
                area(shape, points, *base, paints.color(*role))
            }
            Primitive::Ribbon { upper, lower, role } => {
                ribbon(shape, upper, lower, paints.color(*role))
            }
        },
    )
}

/// Rectangles in the given colors.
#[cfg(feature = "charts-statistical")]
pub(super) fn filled(rects: &[([f32; 4], Color)]) -> Shape {
    rects.iter().fold(
        Shape::with_capacity(rects.len()),
        |shape, &(rect, color)| shape.rect(rect, color),
    )
}
