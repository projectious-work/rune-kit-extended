//! Histograms, box plots, heatmaps, waterfalls and Pareto charts (`statistical-charts`).

mod chart;
mod draw;
mod input;
mod legend;
#[cfg(feature = "marks")]
mod marked;
mod shape;
mod state;
#[cfg(feature = "stories")]
mod story;
mod table;
mod text;

pub use chart::StatisticalChart;
pub(super) use draw::color as scale_color;
pub use state::{StatItem, StatisticalEvent, StatisticalState};
#[cfg(feature = "stories")]
pub(in crate::view) use story::story_statistical;
