//! German texts and conventions for everything that the library shows (`german-texts`).
//!
//! [`german`] turns a kit to German at once. The parts stand open, too, so that a host can replace
//! single texts: `Messages { form_submit: "Senden".into(), ..Messages::german() }`.

use rune_kit::Kit;

#[cfg(any(feature = "patterns", feature = "planning"))]
use super::Locale;
use super::Messages;
#[cfg(feature = "workbench")]
use super::WorkbenchMessages;
#[cfg(feature = "patterns")]
use super::{DateStyle, InputMessages};

mod labels;
mod library;
#[cfg(feature = "workbench")]
mod workbench;

pub use labels::german_label;

impl Messages {
    /// The same texts in German.
    pub fn german() -> Messages {
        library::texts()
    }
}

#[cfg(any(feature = "patterns", feature = "planning"))]
impl Locale {
    /// The conventions of German: `1.234,50`, and weeks from Monday.
    pub fn german() -> Locale {
        Locale::default().decimal(',').group(Some('.'))
    }
}

/// The kit with German texts, numbers and dates in every component of the library. What the host
/// set in the kit before for these types is replaced; what it sets afterwards counts.
///
/// The few words that Rune itself shows, such as the menu of a text field, belong to the whole
/// program and not to a kit; [`german_label`] has them.
///
/// ```
/// # use rune_kit_extended::rune_kit::Kit;
/// # use rune_kit_extended::view::messages::{Messages, german, german_label};
/// let kit = german(Kit::neutral(false));
/// assert_eq!(kit.ext::<Messages>().loading, "Wird geladen");
/// rune::set_labels(german_label);
/// ```
#[must_use]
pub fn german(kit: Kit) -> Kit {
    let kit = kit.with_ext(Messages::german());
    #[cfg(any(feature = "patterns", feature = "planning"))]
    let kit = kit.with_ext(Locale::german());
    #[cfg(feature = "patterns")]
    let kit = kit
        .with_ext(InputMessages::german())
        .with_ext(DateStyle::german());
    #[cfg(feature = "workbench")]
    let kit = kit.with_ext(WorkbenchMessages::german());
    kit
}
