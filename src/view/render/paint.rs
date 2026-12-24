//! From primitives and roles to a Rune shape and colors.

use rune::{Color, LineCap, Shape, StrokeStyle};
use rune_kit::Kit;

use crate::model::plot::{MarkerShape, PaintRole, Primitive, StrokePattern};

/// The colors of all roles, resolved from a `Kit` (`paint_role`).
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
    preview: Color,
}

impl Paints {
    pub(super) fn of(kit: &Kit) -> Paints {
        let c = &kit.c;
        Paints {
            background: c.bg_base,
            grid: c.border_muted,
            axis: c.border_strong,
            series: [
                c.text_accent,
                c.info.icon,
                c.success.icon,
                c.warning.icon,
                c.danger.icon,
            ],
            gain: c.success.icon,
            loss: c.danger.icon,
            task: c.bg_accent,
            crosshair: c.text_muted,
            hover: c.text_base,
            preview: c.border_focus,
        }
    }

    pub(super) fn color(&self, role: PaintRole) -> Color {
        match role {
            PaintRole::Background => self.background,
            PaintRole::Grid => self.grid,
            PaintRole::Axis => self.axis,
            PaintRole::Series(n) => self.series[usize::from(n) % self.series.len()],
            PaintRole::Gain => self.gain,
            PaintRole::Loss => self.loss,
            PaintRole::Task => self.task,
            PaintRole::Crosshair => self.crosshair,
            PaintRole::Hover => self.hover,
            PaintRole::Preview => self.preview,
        }
    }

    /// The colors as bits: what makes a cached drawing stale besides its primitives.
    pub(super) fn bits(&self) -> [[u32; 4]; 14] {
        let [s0, s1, s2, s3, s4] = self.series;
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
            self.preview,
        ]
        .map(|c| [c.r, c.g, c.b, c.a].map(f32::to_bits))
    }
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
        },
    )
}
