//! The newer inputs: a list with columns (`record-picker`), stars, masked texts, one-time codes
//! and signatures (`special-inputs`), and barcodes to show (`barcodes`).

#[cfg(feature = "special-inputs")]
mod barcode;
#[cfg(feature = "special-inputs")]
mod masked;
#[cfg(feature = "special-inputs")]
mod rating;
mod record_picker;
#[cfg(feature = "special-inputs")]
mod signature;
#[cfg(all(feature = "special-inputs", feature = "stories"))]
mod story_inputs;

#[cfg(feature = "special-inputs")]
pub use barcode::Barcode;
#[cfg(feature = "special-inputs")]
pub use masked::{CodeDraft, CodeEvent, CodeInput, MaskDraft, MaskEvent, MaskedInput};
#[cfg(feature = "special-inputs")]
pub use rating::{Rating, RatingValue};
#[cfg(feature = "stories")]
pub(in crate::view) use record_picker::story_records;
pub use record_picker::{RecordDraft, RecordEvent, RecordPicker};
#[cfg(feature = "special-inputs")]
pub use signature::{SignatureDraft, SignaturePad, SignatureValue};
#[cfg(all(feature = "special-inputs", feature = "stories"))]
pub(in crate::view) use story_inputs::{
    story_barcodes, story_codes, story_rating, story_signature,
};

/// A number with one place after the sign that the locale takes for it.
#[cfg(feature = "special-inputs")]
fn decimal(kit: &rune_kit::Kit, value: f32) -> String {
    let sign = kit.ext::<crate::view::messages::Locale>().decimal;
    format!("{value:.1}").replace('.', &sign.to_string())
}
