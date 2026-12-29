//! Where a floating group is drawn: always inside the area, whatever the layout says.

use super::layout::FloatPlace;

/// The least width and height of a group, in points.
pub(super) const SMALLEST: f32 = 160.0;

/// How far an arrow key moves or resizes a floating group, in points.
pub(super) const STEP: f32 = 16.0;

/// The size of a group that starts to float, in points.
const FIRST: [f32; 2] = [420.0, 300.0];

/// Stands for the area until it was drawn once, in points: larger than a screen, so that a
/// sensible place stays as it is, and small enough to draw.
const LARGEST: [f32; 2] = [16_384.0, 16_384.0];

/// The distance that further floating groups keep from the one before, in points.
const CASCADE: f32 = 32.0;

impl FloatPlace {
    /// The place inside `area`: smaller where the area is, and moved in from its edges.
    pub(super) fn inside(self, area: Option<[f32; 2]>) -> FloatPlace {
        let [across, down] = area.unwrap_or(LARGEST);
        let width = self.width.max(SMALLEST).min(across);
        let height = self.height.max(SMALLEST).min(down);
        FloatPlace {
            x: self.x.clamp(0.0, (across - width).max(0.0)),
            y: self.y.clamp(0.0, (down - height).max(0.0)),
            width,
            height,
        }
    }

    /// Where the group number `count` starts to float.
    pub(super) fn first(count: usize, area: Option<[f32; 2]>) -> FloatPlace {
        let step = CASCADE * (1 + count % 6) as f32;
        let place = FloatPlace {
            x: step,
            y: step,
            width: FIRST[0],
            height: FIRST[1],
        };
        place.inside(area)
    }

    pub(super) fn moved(self, by: [f32; 2]) -> FloatPlace {
        FloatPlace {
            x: self.x + by[0],
            y: self.y + by[1],
            ..self
        }
    }

    pub(super) fn grown(self, by: [f32; 2]) -> FloatPlace {
        FloatPlace {
            width: (self.width + by[0]).max(SMALLEST),
            height: (self.height + by[1]).max(SMALLEST),
            ..self
        }
    }
}

/// Where a further group starts to float.
pub(super) fn place_for(
    layout: &super::layout::DockingLayout,
    area: Option<[f32; 2]>,
) -> FloatPlace {
    FloatPlace::first(layout.floating.len(), area)
}
