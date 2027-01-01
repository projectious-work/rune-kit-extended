//! Path finding (feature `navigation`): on a grid of cells, as a field for many walkers with one
//! target, and with the feature `navigation-mesh` over ground of any form.
//!
//! The same question gives the same path on every machine, so that it may steer a simulation.
//!
//! ```
//! use rune_kit_extended_sim::navigation::{PathGrid, Steps};
//!
//! let mut hall = PathGrid::new(5, 3)?;
//! hall.set([2, 0], 0);
//! hall.set([2, 1], 0);
//! let way = hall.find([0, 0], [4, 0], Steps::Straight).unwrap();
//! assert_eq!(way.cells.len(), 9);
//! assert!(way.cells.contains(&[2, 2]));
//! # Ok::<(), rune_kit_extended_sim::SimError>(())
//! ```

mod field;
mod grid;
#[cfg(feature = "navigation-mesh")]
mod ground;
#[cfg(feature = "navigation-mesh")]
mod mesh;
#[cfg(feature = "navigation-mesh")]
mod plane;
#[cfg(feature = "navigation-mesh")]
mod route;
#[cfg(feature = "navigation-mesh")]
mod wear;

pub use field::DistanceField;
pub use grid::{Cell, GridPath, MAX_CELLS, PathGrid, Steps};
#[cfg(feature = "navigation-mesh")]
pub use ground::{Ground, MAX_TRIANGLES, Walker};
#[cfg(feature = "navigation-mesh")]
pub use mesh::{Link, MAX_LINKS, NavMesh, Query};
#[cfg(feature = "navigation-mesh")]
pub use plane::{MAX_CORNERS, PlaneMesh};
#[cfg(feature = "navigation-mesh")]
pub use route::{Place, Route, RoutePoint};

/// Why there is no path. [`NoPath::code`] never changes its text.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum NoPath {
    /// The start or the target is not on walkable ground.
    #[error("the start or the target is not on walkable ground")]
    Outside,
    /// No way leads from the start to the target.
    #[error("no way leads to the target")]
    Unreachable,
}

impl NoPath {
    /// The stable code of the kind.
    pub fn code(&self) -> &'static str {
        match self {
            NoPath::Outside => "outside",
            NoPath::Unreachable => "unreachable",
        }
    }
}
