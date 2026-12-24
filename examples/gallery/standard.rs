//! The standard test (`standard_test`, `GAL-035`): the same steps, data and times everywhere.

use super::plots::Scene;
use rune_kit_extended::model::plot::{Viewport, Window};

/// What a step does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Does {
    /// Nothing; it shows whether the gallery rests.
    Rest,
    /// The moves on one plot.
    Moves(Scene),
    /// Plays the clip.
    Video,
}

/// One step of `standard_test.steps`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step {
    /// The identity in the recording.
    pub id: &'static str,
    /// The page shown.
    pub page: &'static str,
    /// How long it lasts.
    pub seconds: u32,
    /// What happens.
    pub does: Does,
}

const fn moves(id: &'static str, scene: Scene) -> Step {
    Step {
        id,
        page: "plot",
        seconds: 5,
        does: Does::Moves(scene),
    }
}

/// The steps; the last one is left out where there is no player.
pub const STEPS: [Step; 6] = [
    Step {
        id: "idle",
        page: "overview",
        seconds: 3,
        does: Does::Rest,
    },
    moves("mixed", Scene::Mixed),
    moves("large", Scene::Large),
    moves("candles", Scene::Candles),
    moves("gantt", Scene::Gantt),
    Step {
        id: "video",
        page: "video",
        seconds: 5,
        does: Does::Video,
    },
];

/// What a moving step does at one instant.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Motion {
    /// Show these windows.
    Show(Viewport),
    /// Hover at this share of the plot's width, at half its height.
    Hover(f32),
}

/// The motion `seconds` after its step began (`standard_test.moves`); `full` shows all data.
pub fn motion(full: Viewport, seconds: f64) -> Option<Motion> {
    let s = seconds.fract().max(0.0);
    let all = full.x.end() - full.x.start();
    let centre = f64::midpoint(full.x.start(), full.x.end());
    let quarter = all / 4.0;
    let (width, shift) = match seconds as u32 {
        0 => (all * 4.0_f64.powf(-s), 0.0),
        1 => (quarter, s * quarter / 2.0),
        2 => (quarter, (1.0 - s) * quarter / 2.0),
        3 => (all * 4.0_f64.powf(s - 1.0), 0.0),
        _ => return Some(Motion::Hover(s as f32)),
    };
    let start = centre + shift - width / 2.0;
    let x = Window::new(start, start + width).ok()?;
    Some(Motion::Show(Viewport { x, y: full.y }))
}

/// Where a running test is.
#[derive(Clone, Copy, Debug, Default)]
pub struct Run {
    /// The step now running; `None` before the first.
    pub step: Option<usize>,
    /// Seconds of the test clock at which that step began.
    pub since: f64,
}
