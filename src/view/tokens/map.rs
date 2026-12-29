//! `MapTokens`.

use rune::Color;
use rune_kit::{Kit, KitExt};

/// Tokens of the feature `maps`. The colors of values come from the scales of `ChartTokens`.
#[derive(Clone, Debug, PartialEq)]
pub struct MapTokens {
    /// Sea and everything that is no region.
    pub sea: Color,
    /// Region without a value.
    pub land: Color,
    /// Line between regions, and around the circles of places.
    pub border: Color,
    /// Meridians and parallels.
    pub grid_line: Color,
    /// Circle of a place.
    pub place: Color,
    /// Diameter of the circle with the largest value, in points.
    pub place_size: f32,
    /// Line of a connection.
    pub link: Color,
    /// Width of the line with the largest value, in points.
    pub link_width: f32,
}

impl KitExt for MapTokens {
    fn derive(kit: &Kit) -> Self {
        let c = &kit.c;
        let chart = kit.ext::<super::ChartTokens>();
        MapTokens {
            sea: c.bg_base,
            land: c.layer_03,
            border: c.bg_base,
            grid_line: chart.grid_line,
            place: chart.series[1],
            place_size: 36.0,
            link: chart.series[3],
            link_width: 6.0,
        }
    }
}
