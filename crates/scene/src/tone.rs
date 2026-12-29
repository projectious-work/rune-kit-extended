//! Colors of a scene by meaning, and the tokens that give them.

use rune::Color;
use rune_kit::{Kit, KitExt};
use rune_kit_extended::view::tokens::ChartTokens;

use crate::stage::Print;

/// What a color of an object means. The theme gives the color.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Tone {
    /// Something without a meaning of its own.
    #[default]
    Neutral,
    /// Something in the background, such as a floor or a wall.
    Quiet,
    /// The accent of the theme.
    Accent,
    /// A good state.
    Good,
    /// A state to watch.
    Warning,
    /// A bad state.
    Critical,
    /// One of the series of the charts; the sixth looks like the first.
    Series(u8),
    /// A value from 0 to 1 on the sequential ramp of the charts.
    Value(f32),
    /// The values of the mesh or of the points, on the same ramp.
    Ramp,
    /// A fixed color in sRGB from 0 to 1, such as one from a loaded model. It does not follow the theme.
    Fixed([f32; 3]),
}

/// Tokens of the scenes.
#[derive(Clone, Debug, PartialEq)]
pub struct SceneTokens {
    /// Behind the scene.
    pub background: Color,
    /// Lines of the grid.
    pub grid: Color,
    /// Every fifth line of the grid, and axes.
    pub axis: Color,
    /// Names in the scene.
    pub label: Color,
    /// Behind names in the scene.
    pub label_background: Color,
    /// Around the object under the pointer.
    pub hover: Color,
    /// Around selected objects.
    pub selection: Color,
    /// Lines of measurements and the section plane.
    pub tool: Color,
    /// The arrows along x, y and z of the move tool.
    pub directions: [Color; 3],
    /// [`Tone::Neutral`].
    pub neutral: Color,
    /// [`Tone::Quiet`].
    pub quiet: Color,
    /// [`Tone::Accent`].
    pub accent: Color,
    /// [`Tone::Good`].
    pub good: Color,
    /// [`Tone::Warning`].
    pub warning: Color,
    /// [`Tone::Critical`].
    pub critical: Color,
    /// [`Tone::Series`].
    pub series: [Color; 5],
    /// The lowest value of [`Tone::Value`] and [`Tone::Ramp`].
    pub low: Color,
    /// The highest value.
    pub high: Color,
    /// How bright a face away from the light is, from 0 to 1.
    pub shade: f32,
}

impl KitExt for SceneTokens {
    fn derive(kit: &Kit) -> Self {
        let c = &kit.c;
        let chart = kit.ext::<ChartTokens>();
        // The ramp of the charts starts at the color of a layer, which a lit scene swallows.
        let low = chart.sequential_high.mix(chart.background, 0.72);
        SceneTokens {
            background: c.bg_base,
            // Clearly behind the objects.
            grid: c.border_muted.alpha(c.border_muted.a * 0.6),
            axis: c.icon_faint.alpha(c.icon_faint.a * 0.45),
            label: c.text_base,
            label_background: c.layer_01,
            hover: c.icon_muted,
            selection: c.border_focus,
            tool: c.text_accent,
            directions: [c.danger.icon, c.success.icon, c.info.icon],
            neutral: c.icon_muted,
            quiet: c.layer_03,
            accent: chart.series[0],
            good: c.success.icon,
            warning: c.warning.icon,
            critical: c.danger.icon,
            series: chart.series,
            low,
            high: chart.sequential_high,
            shade: if kit.dark { 0.42 } else { 0.55 },
        }
    }
}

impl SceneTokens {
    /// The color of `tone` at the value 0 and at the value 1; both are the same without a ramp.
    pub fn colors(&self, tone: Tone) -> [Color; 2] {
        let one = match tone {
            Tone::Neutral => self.neutral,
            Tone::Quiet => self.quiet,
            Tone::Accent => self.accent,
            Tone::Good => self.good,
            Tone::Warning => self.warning,
            Tone::Critical => self.critical,
            Tone::Series(at) => self.series[usize::from(at) % self.series.len()],
            Tone::Value(value) => self.value(value),
            Tone::Ramp => return [self.low, self.high],
            Tone::Fixed([r, g, b]) => {
                let byte = |part: f32| (part.clamp(0.0, 1.0) * 255.0).round() as u8;
                Color::srgb_u8(byte(r), byte(g), byte(b))
            }
        };
        [one, one]
    }

    /// Mixes everything that a drawing takes from the tokens into its fingerprint.
    pub(crate) fn print(&self, print: Print) -> Print {
        let colors = [
            self.background,
            self.grid,
            self.axis,
            self.hover,
            self.selection,
            self.tool,
            self.neutral,
            self.quiet,
            self.accent,
            self.good,
            self.warning,
            self.critical,
            self.low,
            self.high,
        ];
        let colors = colors.iter().chain(&self.series).chain(&self.directions);
        colors
            .fold(print, |print, c| print.floats(&[c.r, c.g, c.b, c.a]))
            .floats(&[self.shade])
    }

    /// The color of a value from 0 to 1 on the ramp.
    pub fn value(&self, value: f32) -> Color {
        let value = if value.is_finite() { value } else { 0.0 };
        self.low.mix(self.high, value.clamp(0.0, 1.0))
    }
}

/// The color as sRGB from 0 to 1, not multiplied by its opacity.
pub(crate) fn srgb(color: Color) -> [f32; 4] {
    let [r, g, b, _] = color.alpha(1.0).premul_srgb(1.0);
    [r, g, b, color.a]
}
