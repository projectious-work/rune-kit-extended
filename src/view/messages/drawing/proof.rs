//! The texts of `model.drawing.proof`.

/// The German texts by the English ones.
pub(super) const GERMAN: super::Texts = &[
    (
        "Proof of {words}; statements: {steps}, assumptions: {assumed}",
        "Beweis von {words}; Aussagen: {steps}, Annahmen: {assumed}",
    ),
    ("assumption", "Annahme"),
    ("axiom {rule}", "Axiom {rule}"),
    ("by {rule}", "nach {rule}"),
    ("from {names}", "aus {names}"),
];
