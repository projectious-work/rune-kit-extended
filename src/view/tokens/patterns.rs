//! `PatternTokens`.

use rune::Color;
use rune_kit::{Kit, KitExt};

/// Tokens of the feature `patterns`.
#[derive(Clone, Debug, PartialEq)]
pub struct PatternTokens {
    /// Label of a group of rows in an inspector or form.
    pub section_label: Color,
    /// Sign of a finished step.
    pub step_done: Color,
    /// Sign of the current step.
    pub step_current: Color,
    /// Sign of a step not reached yet.
    pub step_upcoming: Color,
    /// Sign of a step with an error.
    pub step_error: Color,
    /// Icon of an empty state.
    pub empty_icon: Color,
    /// Icon of an error state.
    pub error_icon: Color,
    /// Width of the label column of an inspector, in points.
    pub label_width: f32,
}

impl KitExt for PatternTokens {
    fn derive(kit: &Kit) -> Self {
        let c = &kit.c;
        PatternTokens {
            section_label: c.text_muted,
            step_done: c.success.icon,
            step_current: c.icon_accent,
            step_upcoming: c.icon_muted,
            step_error: c.danger.icon,
            empty_icon: c.icon_muted,
            error_icon: c.danger.icon,
            label_width: 160.0,
        }
    }
}
