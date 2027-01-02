//! The shapes a scene is made of. Colors appear only as roles (`RKA-030`).

/// The width of the line of a series. The strokes of a drawing are as strong as the stems of the
/// letters beside it, and data nearly twice as strong; thinner ones look weak.
pub(crate) const LINE: f32 = 2.25;
/// The width of an axis, its marks and other lines that are read with the data.
pub(crate) const AXIS: f32 = 1.25;
/// The size of a marker.
pub(crate) const MARKER: f32 = 7.0;

/// The size of a marker at the end of a connection, which is what such a chart is about.
pub(crate) const END: f32 = 12.0;
/// The width of the line between two of them, pale and strong, so that they read as one mark.
pub(crate) const JOIN: f32 = 5.0;

/// What a shape means; the view picks the color.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PaintRole {
    /// The plot's ground.
    Background,
    /// Lines at the ticks.
    Grid,
    /// The lines along the left and bottom edge.
    Axis,
    /// The n-th line, bar or scatter layer.
    Series(u8),
    /// A candle that closed at or above its opening.
    Gain,
    /// A candle that closed below its opening.
    Loss,
    /// A bar of a Gantt chart.
    Task,
    /// The lines through the pointer.
    Crosshair,
    /// The mark at the item under the pointer.
    Hover,
    /// Where a dragged item would go.
    Preview,
    /// The filling below the line of the n-th series layer.
    Area(u8),
    /// The selected range.
    Selection,
    /// Notes and reference lines; the engine itself draws none.
    Annotation,
    /// The shading of non-working days. The engine itself draws none of this role nor of the
    /// ones below; planning views do.
    NonWorking,
    /// A summary task.
    Summary,
    /// A milestone.
    Milestone,
    /// The part of a task that is still open, on its bar: its color, but pale.
    Open,
    /// The same of a critical task.
    CriticalOpen,
    /// The same of a summary task, which has no edge.
    SummaryOpen,
    /// A line between two tasks.
    Dependency,
    /// The line of the current day.
    Today,
    /// A change the host has not decided yet.
    Pending,
    /// The planned dates of a task.
    Baseline,
    /// A task or a line between tasks that delays the end, or that breaks a rule of the plan.
    Critical,
    /// The area where a line runs above the one that it is compared with.
    Above,
    /// The area where it runs below.
    Below,
    /// An error bar.
    Whisker,
    /// The line between the values of one item.
    Join,
}

/// How a line is drawn, so that series differ by more than color (`RKA-040`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum StrokePattern {
    /// Unbroken.
    Solid,
    /// Long dashes.
    Dashed,
    /// Dots.
    Dotted,
}

/// The outline of a marker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum MarkerShape {
    /// A disc.
    Circle,
    /// A square.
    Square,
    /// A triangle pointing up.
    Triangle,
    /// A square standing on a corner.
    Diamond,
}

/// One shape, in points from the plot's top-left corner.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Primitive {
    /// A filled rectangle `[x, y, width, height]`.
    Rect {
        /// Position and size.
        rect: [f32; 4],
        /// What it is.
        role: PaintRole,
    },
    /// Connected line segments.
    Polyline {
        /// The corners, in order.
        points: Vec<[f32; 2]>,
        /// The stroke width.
        width: f32,
        /// The dashing.
        pattern: StrokePattern,
        /// What it is.
        role: PaintRole,
    },
    /// One straight line.
    Segment {
        /// One end.
        from: [f32; 2],
        /// The other end.
        to: [f32; 2],
        /// The stroke width.
        width: f32,
        /// What it is.
        role: PaintRole,
    },
    /// A small shape centred on a point.
    Marker {
        /// The centre.
        at: [f32; 2],
        /// Its width and height.
        size: f32,
        /// Its outline.
        shape: MarkerShape,
        /// What it is.
        role: PaintRole,
    },
    /// The area between connected line segments and a horizontal line.
    Area {
        /// The corners of the line, their x not decreasing.
        points: Vec<[f32; 2]>,
        /// The height of the horizontal line.
        base: f32,
        /// What it is.
        role: PaintRole,
    },
    /// The area between two lines with corners at the same x.
    Ribbon {
        /// The corners of the upper line, their x not decreasing.
        upper: Vec<[f32; 2]>,
        /// The corners of the lower line, as many.
        lower: Vec<[f32; 2]>,
        /// What it is.
        role: PaintRole,
    },
}
