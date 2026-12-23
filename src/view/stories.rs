//! Module `view.stories`: the catalogue of stories that a gallery can draw with its own `Kit`
//! (`token-contract-and-stories`).

use rune::El;
use rune_kit::Kit;

// Every feature with a token group enables `patterns`.
#[cfg(feature = "patterns")]
mod design;
#[cfg(feature = "patterns")]
mod patterns;
#[cfg(feature = "patterns")]
mod specimen;

#[cfg(feature = "charts-core")]
mod charts;

/// One picture of a component in one variant. Its identity is stable; it takes every color from the
/// `Kit` it is built with.
#[derive(Clone, Copy, Debug)]
pub struct Story {
    /// Stable identity: area, component and variant, such as `tokens.grid.default`.
    pub id: &'static str,
    /// The component it shows.
    pub component: &'static str,
    /// The variant of the component.
    pub variant: &'static str,
    /// The states it shows.
    pub states: &'static [&'static str],
    /// The Cargo feature that compiles it.
    pub feature: &'static str,
    /// The data it shows.
    pub fixture: &'static str,
    /// The seed of generated data; 0 where nothing is generated.
    pub seed: u64,
    /// How to operate it by keyboard; empty for a story without controls.
    pub controls: &'static [&'static str],
    /// Roles and names that its accessibility tree holds.
    pub expected: &'static [(&'static str, &'static str)],
    /// Builds the element.
    pub build: fn(&Kit) -> El,
}

/// The stories of every enabled feature.
pub fn stories() -> Vec<Story> {
    #[cfg(feature = "patterns")]
    let all = {
        // The stories of `patterns` come first; the other specimens follow.
        let mut all = specimen::stories();
        all.splice(1..1, patterns::stories());
        #[cfg(feature = "charts-core")]
        all.extend(charts::stories());
        all.extend(design::stories());
        all
    };
    #[cfg(not(feature = "patterns"))]
    let all = Vec::new();
    all
}
