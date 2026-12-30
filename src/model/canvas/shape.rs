//! More shapes: those of flow charts, and some to point at things.

/// A shape with an outline of its own. Labels, fills and arrows work as with a rectangle.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Outline {
    /// A box with slanted sides: input or output.
    #[default]
    Parallelogram,
    /// A triangle.
    Triangle,
    /// Six corners: a preparation.
    Hexagon,
}

impl Outline {
    /// The corners as shares of the box, with the clock.
    pub fn corners(self) -> &'static [[f32; 2]] {
        match self {
            Outline::Parallelogram => &[[0.2, 0.0], [1.0, 0.0], [0.8, 1.0], [0.0, 1.0]],
            Outline::Triangle => &[[0.5, 0.0], [1.0, 1.0], [0.0, 1.0]],
            Outline::Hexagon => &[
                [0.2, 0.0],
                [0.8, 0.0],
                [1.0, 0.5],
                [0.8, 1.0],
                [0.2, 1.0],
                [0.0, 0.5],
            ],
        }
    }
}
