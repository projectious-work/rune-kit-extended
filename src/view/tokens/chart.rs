//! `ChartTokens`.

use rune::Color;
use rune_kit::{Kit, KitExt};

/// Tokens of the feature `charts-core`.
#[derive(Clone, Debug, PartialEq)]
pub struct ChartTokens {
    /// Plot area.
    pub background: Color,
    /// Axis lines.
    pub axis: Color,
    /// Grid lines.
    pub grid_line: Color,
    /// Axis and legend text.
    pub label: Color,
    /// Series in order, repeated after the fifth; shape or pattern tells series apart as well (RKA-040).
    pub series: [Color; 5],
    /// Lowest value of a sequential ramp.
    pub sequential_low: Color,
    /// Highest value of a sequential ramp.
    pub sequential_high: Color,
    /// Lowest value of a diverging ramp.
    pub diverging_low: Color,
    /// Middle of a diverging ramp.
    pub diverging_middle: Color,
    /// Highest value of a diverging ramp.
    pub diverging_high: Color,
    /// Rising value.
    pub gain: Color,
    /// Falling value.
    pub loss: Color,
    /// Sign of missing data.
    pub missing: Color,
    /// Crosshair.
    pub crosshair: Color,
    /// Selected or hovered item.
    pub selection: Color,
    /// Notes and reference lines.
    pub annotation: Color,
    /// Width of a series line, in points.
    pub line_width: f32,
    /// Width of a marker, in points.
    pub marker_size: f32,
}

impl KitExt for ChartTokens {
    fn derive(kit: &Kit) -> Self {
        let c = &kit.c;
        ChartTokens {
            background: c.bg_base,
            axis: c.icon_faint,
            // Half as strong as a border, so that grid lines stay clearly behind axes and data.
            grid_line: c.border_muted.alpha(c.border_muted.a * 0.5),
            label: c.text_muted,
            series: [
                c.text_accent,
                c.warning.icon,
                c.success.icon,
                c.danger.icon,
                c.info.icon,
            ],
            sequential_low: c.layer_03,
            sequential_high: c.bg_accent,
            diverging_low: c.danger.icon,
            diverging_middle: c.layer_03,
            diverging_high: c.info.icon,
            gain: c.success.icon,
            loss: c.danger.icon,
            missing: c.icon_faint,
            crosshair: c.icon_muted,
            selection: c.border_focus,
            annotation: c.warning.icon,
            line_width: 1.5,
            marker_size: 6.0,
        }
    }
}
