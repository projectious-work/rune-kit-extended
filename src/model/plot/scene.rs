//! The scene step: everything a plot shows apart from the overlay (`scene.order`).

use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

use super::dash::Anchors;
use super::primitive::{AXIS, MarkerShape, PaintRole, Primitive, StrokePattern};
use super::project::Projection;
use super::scale::{SHORT_LABEL, Ticks};
use super::types::Axis;

/// How often each step of the engine has run (`RKA-031`). The fifth step, paint, is in the view.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EngineStats {
    /// Layers checked and indexed.
    pub data: u64,
    /// Layers selected and reduced for the viewport.
    pub transform: u64,
    /// Scales and ticks computed.
    pub scale: u64,
    /// Scenes built.
    pub scene: u64,
    /// Overlays built.
    pub overlay: u64,
}

/// The primitives of a plot and the ticks along its edges.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scene {
    primitives: Arc<[Primitive]>,
    x_ticks: Vec<(f32, f64)>,
    y_ticks: Vec<(f32, f64)>,
    size: (f32, f32),
    x_step: f64,
    y_step: f64,
    fingerprint: u64,
    anchors: Option<Anchors>,
}

impl Scene {
    /// Everything to draw, back to front.
    pub fn primitives(&self) -> &[Primitive] {
        &self.primitives
    }

    /// The x ticks as `(position, value)`.
    pub fn x_ticks(&self) -> &[(f32, f64)] {
        &self.x_ticks
    }

    /// The y ticks as `(position, value)`.
    pub fn y_ticks(&self) -> &[(f32, f64)] {
        &self.y_ticks
    }

    /// Width and height in points; zero until the plot has a size.
    pub fn size(&self) -> (f32, f32) {
        self.size
    }

    /// The primitives, shared, for a view that keeps them beyond the borrow of the plot.
    #[cfg(any(
        feature = "charts-base",
        feature = "node-editor-base",
        feature = "planning-base",
        feature = "special-inputs-base",
        feature = "viewers-base"
    ))]
    pub(crate) fn shared_primitives(&self) -> Arc<[Primitive]> {
        Arc::clone(&self.primitives)
    }

    /// Where the patterns of its broken lines are tied to the data.
    #[cfg(any(
        feature = "charts-base",
        feature = "node-editor-base",
        feature = "planning-base",
        feature = "special-inputs-base",
        feature = "viewers-base"
    ))]
    pub(crate) fn anchors(&self) -> Option<Anchors> {
        self.anchors
    }

    /// The tick steps of the x and the y axis.
    #[cfg(any(
        feature = "charts-base",
        feature = "node-editor-base",
        feature = "planning-base",
        feature = "special-inputs-base",
        feature = "viewers-base"
    ))]
    pub(crate) fn steps(&self) -> (f64, f64) {
        (self.x_step, self.y_step)
    }

    /// A number that differs when the primitives do, so that a view can tell without keeping the
    /// old ones.
    #[cfg(any(
        feature = "charts-base",
        feature = "node-editor-base",
        feature = "planning-base",
        feature = "special-inputs-base",
        feature = "viewers-base"
    ))]
    pub(crate) fn fingerprint(&self) -> u64 {
        self.fingerprint
    }
}

/// The ticks of both axes, with positions: the result of the scale step.
#[derive(Clone, Debug, Default)]
pub(super) struct Axes {
    x: Vec<(f32, f64)>,
    y: Vec<(f32, f64)>,
    x_step: f64,
    y_step: f64,
}

impl Axes {
    pub(super) fn of(p: &Projection) -> Axes {
        if p.is_empty() {
            return Axes::default();
        }
        let target = |length: f32, each: f32| ((length / each).floor() as u32).max(2);
        let x: Ticks = p.x.ticks(target(p.width, SHORT_LABEL));
        let y: Ticks = p.y.ticks(target(p.height, 40.0));
        Axes {
            x: x.values.iter().map(|&v| (p.px(v), v)).collect(),
            y: y.values.iter().map(|&v| (p.py(v), v)).collect(),
            x_step: x.step,
            y_step: y.step,
        }
    }
}

fn segment(from: [f32; 2], to: [f32; 2], role: PaintRole) -> Primitive {
    Primitive::Segment {
        from,
        to,
        width: 1.0,
        role,
    }
}

/// Where the upright axis lines stand.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Upright {
    #[default]
    Left,
    /// At the right, for values that run from right to left.
    #[cfg_attr(not(feature = "charts-base"), allow(dead_code))]
    Right,
    /// At both edges, for a second value axis.
    #[cfg_attr(not(feature = "charts-base"), allow(dead_code))]
    Both,
}

impl Upright {
    fn left(self) -> bool {
        self != Upright::Right
    }

    fn right(self) -> bool {
        self != Upright::Left
    }
}

/// Builds the scene: ground and grid, then what `layers` appends, then the axis lines. A band
/// axis has no grid line for its categories.
pub(super) fn build(
    p: &Projection,
    axes: &Axes,
    upright: Upright,
    layers: impl FnOnce(&mut Vec<Primitive>),
) -> Scene {
    if p.is_empty() {
        return Scene::default();
    }
    let (w, h) = (p.width, p.height);
    let mut out = vec![Primitive::Rect {
        rect: [0.0, 0.0, w, h],
        role: PaintRole::Background,
    }];
    // A band's middle can be outside the window although the band is not.
    let (band_x, band_y) = (p.x.axis() == Axis::Band, p.y.axis() == Axis::Band);
    out.extend(
        axes.x
            .iter()
            .filter(|(_, v)| !band_x && p.view.x.contains(*v))
            .map(|&(x, _)| segment([x, 0.0], [x, h], PaintRole::Grid)),
    );
    out.extend(
        axes.y
            .iter()
            .filter(|(_, v)| !band_y && p.view.y.contains(*v))
            .map(|&(y, _)| segment([0.0, y], [w, y], PaintRole::Grid)),
    );
    layers(&mut out);
    // They stand on the edges, and the plot shows their inner half.
    let lines = [
        (upright.left(), [0.0, 0.0], [0.0, h]),
        (upright.right(), [w, 0.0], [w, h]),
        (true, [0.0, h], [w, h]),
    ];
    for (_, from, to) in lines.into_iter().filter(|l| l.0) {
        out.push(Primitive::Segment {
            from,
            to,
            width: 2.0 * AXIS,
            role: PaintRole::Axis,
        });
    }
    Scene {
        fingerprint: fingerprint(&out),
        anchors: p.anchors(),
        primitives: out.into(),
        x_ticks: axes.x.clone(),
        y_ticks: axes.y.clone(),
        size: (w, h),
        x_step: axes.x_step,
        y_step: axes.y_step,
    }
}

fn hash_points(points: &[[f32; 2]], state: &mut impl Hasher) {
    for &[x, y] in points {
        x.to_bits().hash(state);
        y.to_bits().hash(state);
    }
}

fn fingerprint(primitives: &[Primitive]) -> u64 {
    let mut state = DefaultHasher::new();
    let h = &mut state;
    for primitive in primitives {
        std::mem::discriminant(primitive).hash(h);
        match primitive {
            Primitive::Rect { rect, role } => {
                rect.map(f32::to_bits).hash(h);
                role.hash(h);
            }
            Primitive::Polyline {
                points,
                width,
                pattern,
                role,
            } => {
                points.len().hash(h);
                hash_points(points, h);
                (width.to_bits(), pattern_number(*pattern), role).hash(h);
            }
            Primitive::Segment {
                from,
                to,
                width,
                role,
            } => {
                hash_points(&[*from, *to], h);
                (width.to_bits(), role).hash(h);
            }
            Primitive::Marker {
                at,
                size,
                shape,
                role,
            } => {
                hash_points(&[*at], h);
                (size.to_bits(), shape_number(*shape), role).hash(h);
            }
            Primitive::Area { points, base, role } => {
                points.len().hash(h);
                hash_points(points, h);
                (base.to_bits(), role).hash(h);
            }
            Primitive::Ribbon { upper, lower, role } => {
                upper.len().hash(h);
                hash_points(upper, h);
                hash_points(lower, h);
                role.hash(h);
            }
        }
    }
    state.finish()
}

fn pattern_number(pattern: StrokePattern) -> u8 {
    pattern as u8
}

fn shape_number(shape: MarkerShape) -> u8 {
    shape as u8
}
