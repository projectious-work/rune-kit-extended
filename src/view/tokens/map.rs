//! `MapTokens`.

use rune::Color;
use rune_kit::{Kit, KitExt};

use super::design::{blend, contrast};

/// How much of the color of the highest value the lowest one has: it has to stand out from land.
const LOWEST: f32 = 0.3;
/// The least contrast of land to the sea.
const LAND: f32 = 1.25;

/// Tokens of the feature `maps`. The two sides of a diverging scale come from `ChartTokens`.
#[derive(Clone, Debug, PartialEq)]
pub struct MapTokens {
    /// Sea and everything that is no region. It has to cover: its parts overlap, which would show in a
    /// color that lets the page through.
    pub sea: Color,
    /// Region without a value.
    pub land: Color,
    /// Region with the lowest value.
    pub value_low: Color,
    /// Region with the highest value.
    pub value_high: Color,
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
        // Regions lie above lines, so no color may let something through.
        let sea = blend(c.bg_base, c.white);
        // The quietest color that still shows where land is.
        let land = [c.layer_02, c.layer_03].map(|layer| blend(layer, sea));
        let seen = contrast(land[0], sea) >= LAND;
        let land = land[usize::from(!seen)];
        let high = blend(chart.sequential_high, sea);
        MapTokens {
            sea,
            land,
            value_low: land.mix(high, LOWEST),
            value_high: high,
            border: sea,
            // Rune cuts a line that lets something through into far more pieces.
            grid_line: blend(chart.grid_line, sea),
            place: chart.series[1],
            place_size: 36.0,
            link: chart.series[3],
            link_width: 6.0,
        }
    }
}
