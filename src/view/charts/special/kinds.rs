//! The kinds of special charts, each with its drawing and its words.

#[cfg(feature = "distribution-chart")]
mod distribution;
#[cfg(feature = "dumbbell-chart")]
mod dumbbells;
#[cfg(feature = "event-chart")]
mod events;
#[cfg(feature = "field-chart")]
mod field;
#[cfg(feature = "vector-chart")]
mod flow;
#[cfg(feature = "funnel-chart")]
mod funnel;
#[cfg(feature = "gauge-chart")]
mod goals;
#[cfg(feature = "hexbin-chart")]
mod hexbin;
#[cfg(feature = "horizon-chart")]
mod horizon;
#[cfg(feature = "marimekko-chart")]
mod marimekko;
#[cfg(feature = "pie-chart")]
mod pie;
#[cfg(feature = "polar-chart")]
mod polar;
#[cfg(feature = "radar-chart")]
mod radar;
#[cfg(feature = "multivariate-chart")]
pub(super) mod records;
mod rim;
#[cfg(feature = "smith-chart")]
mod smith;
#[cfg(feature = "tally-chart")]
mod tally;
#[cfg(feature = "ternary-chart")]
mod ternary;
#[cfg(feature = "xy-chart")]
pub(super) mod xy;
