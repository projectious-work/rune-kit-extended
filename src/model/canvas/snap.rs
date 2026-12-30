//! Elements that move snap to the edges and middles of others, to even distances, or to the grid.

/// A line that shows why something snapped.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Guide {
    /// Edges or middles that lie on one line, from its start to its end.
    Line([f32; 2], [f32; 2]),
    /// An even distance between two elements, from edge to edge.
    Gap([f32; 2], [f32; 2]),
}

/// How far a moved box goes on to its place, and why.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Snapped {
    /// What to add to the place of the box.
    pub by: [f32; 2],
    /// The lines to show.
    pub guides: Vec<Guide>,
}

/// Where the box `moving` snaps to. `sides` says which of its sides move, left, top, right and bottom:
/// all of them when it is moved, some when it is resized. `others` are the boxes that stay, `reach` is
/// the farthest way in points, and `grid` the distance of the grid lines, if there is a grid.
pub fn snap(
    moving: [f32; 4],
    sides: [bool; 4],
    others: &[[f32; 4]],
    reach: f32,
    grid: Option<f32>,
) -> Snapped {
    let _ = (moving, sides, others, reach, grid);
    Snapped::default()
}
