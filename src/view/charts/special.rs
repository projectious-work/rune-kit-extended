//! Charts for special questions, each with readout, table, text summary and keyboard: gauges, bullet
//! charts, funnels and radar charts (`gauge-charts`); violins, ridges, swarms, Marimekko and horizon
//! charts (`distribution-charts`); scatter plot matrices, parallel axes, contours, spectrograms and
//! hexagons (`scientific-charts`); polar, ternary and Smith charts (`polar-charts`);
//! rings of counted things, a part shown larger and a magnifier (`tally-and-lens`).
//!
//! The host keeps a [`SpecialState`] and draws it with [`SpecialChart`], which reports each completed
//! action as one [`SpecialEvent`].

mod chart;
#[cfg(feature = "export")]
mod export;
mod input;
mod kind;
mod kinds;
mod legend;
mod lens;
#[cfg(feature = "marks")]
mod marked;
mod rail;
mod sheet;
mod state;
#[cfg(feature = "stories")]
mod story;
mod words;
mod zoom;

pub use chart::SpecialChart;
pub use rail::{MovedPart, SpecialMove};
pub use state::{SpecialEvent, SpecialItem, SpecialState};
#[cfg(feature = "stories")]
pub(in crate::view) use story::story_special;
