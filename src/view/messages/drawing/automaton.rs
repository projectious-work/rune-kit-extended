//! The texts of `model.drawing.automaton`.

/// The German texts by the English ones.
pub(super) const GERMAN: super::Texts = &[
    (
        "States: {states}, transitions: {transitions}",
        "Zustände: {states}, Übergänge: {transitions}",
    ),
    ("start", "Startzustand"),
    ("accepting", "Endzustand"),
    ("active", "aktiv"),
    ("no transition leaves it", "kein Übergang führt weiter"),
    ("{label} leads to {name}", "{label} führt zu {name}"),
    ("{from} to {to}", "{from} zu {to}"),
];
