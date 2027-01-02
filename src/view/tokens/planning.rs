//! `PlanningTokens`.

use rune::Color;
use rune_kit::{Kit, KitExt};

/// Tokens of the feature `planning`.
#[derive(Clone, Debug, PartialEq)]
pub struct PlanningTokens {
    /// Working time.
    pub working: Color,
    /// Non-working time.
    pub non_working: Color,
    /// Task names and dates.
    pub label: Color,
    /// Task bar.
    pub task: Color,
    /// Summary bar.
    pub summary: Color,
    /// Milestone.
    pub milestone: Color,
    /// Planned position before changes.
    pub baseline: Color,
    /// Part that is still open, drawn on the task bar.
    pub open: Color,
    /// Line between tasks.
    pub dependency: Color,
    /// Line of the current day.
    pub today: Color,
    /// Sign of a conflict.
    pub conflict: Color,
    /// Outline of a task being moved.
    pub preview: Color,
    /// Sign of a change the host has not decided yet.
    pub pending: Color,
    /// Height of a task bar, in points.
    pub bar_height: f32,
}

impl KitExt for PlanningTokens {
    fn derive(kit: &Kit) -> Self {
        let c = &kit.c;
        PlanningTokens {
            working: c.bg_base,
            non_working: c.layer_01,
            label: c.text_base,
            task: c.bg_accent,
            summary: c.icon_base,
            milestone: c.warning.icon,
            baseline: c.icon_faint,
            open: c.bg_base,
            dependency: c.icon_muted,
            today: c.danger.icon,
            conflict: c.danger.icon,
            preview: c.border_focus,
            pending: c.warning.icon,
            bar_height: 16.0,
        }
    }
}

/// How much of its color the ground of an entry in a calendar has, also of a chosen one.
#[cfg(feature = "planning-base")]
const TINT: f32 = 0.16;
#[cfg(feature = "planning-base")]
const STRONG_TINT: f32 = 0.28;

/// The ground of an entry of the color `ink` in a calendar. It is mixed and not translucent, so
/// that what is below, such as a weekend, does not change it.
#[cfg(feature = "planning-base")]
pub(in crate::view) fn entry_ground(kit: &Kit, ink: Color, chosen: bool) -> Color {
    let share = if chosen { STRONG_TINT } else { TINT };
    kit.c.bg_base.mix(ink, share)
}
