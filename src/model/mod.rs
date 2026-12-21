//! Models and algorithms. This layer uses no item of Rune (`RKA-003`), so its tests need no GPU,
//! window or theme.

pub mod base;
#[cfg(feature = "charts-core")]
pub mod chart;
#[cfg(feature = "embeds")]
pub mod embed;
#[cfg(any(feature = "data-grid", feature = "export"))]
pub mod export;
#[cfg(feature = "patterns")]
pub mod form;
#[cfg(feature = "data-grid")]
pub mod grid;
#[cfg(feature = "planning")]
pub mod plan;
#[cfg(any(feature = "charts-core", feature = "planning"))]
pub mod plot;
#[cfg(any(feature = "charts-core", feature = "data-grid", feature = "planning"))]
pub mod time;
