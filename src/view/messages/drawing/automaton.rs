//! The texts of `model.drawing.automaton`.

/// The German texts by the English ones.
pub(super) const GERMAN: super::Texts = &[
    (
        "{states} states, {transitions} transitions",
        "{states} Zustände, {transitions} Übergänge",
    ),
    ("start", "Startzustand"),
    ("accepting", "Endzustand"),
    ("active", "aktiv"),
    ("no transition leaves it", "kein Übergang führt weiter"),
    ("{label} leads to {name}", "{label} führt zu {name}"),
    ("{from} to {to}", "{from} zu {to}"),
];
