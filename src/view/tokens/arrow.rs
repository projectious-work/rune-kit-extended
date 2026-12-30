//! `ArrowTip`: the head of an arrow, the same in charts, plans and graphs.

/// The head of an arrow at the end of a line, slender and with a notched back, after the
/// `Stealth` head of TikZ, but less notched, so that its corners do not fray on a coarse screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArrowTip {
    /// From the back to the point.
    pub length: f32,
    /// Across the back.
    pub breadth: f32,
    /// How far the middle of the back lies before its corners. The line ends there.
    pub notch: f32,
}

impl ArrowTip {
    /// The head for a line of this width: it grows with the line, so that it never looks lost at a
    /// strong one or clumsy at a fine one.
    pub fn of(width: f32) -> ArrowTip {
        let length = 4.0 + 4.0 * width.max(0.0);
        ArrowTip {
            length,
            breadth: 0.75 * length,
            notch: 0.2 * length,
        }
    }

    /// The same head smaller or larger, for a drawing that is zoomed.
    #[must_use]
    pub fn scaled(self, by: f32) -> ArrowTip {
        ArrowTip {
            length: self.length * by,
            breadth: self.breadth * by,
            notch: self.notch * by,
        }
    }
}
