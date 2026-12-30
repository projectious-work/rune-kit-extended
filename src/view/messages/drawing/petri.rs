//! The texts of `model.drawing.petri`.

/// The German texts by the English ones.
pub(super) const GERMAN: super::Texts = &[
    (
        "Places: {places}, transitions: {transitions}, tokens: {tokens}",
        "Stellen: {places}, Transitionen: {transitions}, Marken: {tokens}",
    ),
    ("no token", "keine Marke"),
    ("one token", "eine Marke"),
    ("{count} tokens", "{count} Marken"),
    ("room for {count}", "Platz für {count}"),
    ("can fire", "kann schalten"),
    ("cannot fire", "kann nicht schalten"),
    ("takes from {names}", "nimmt von {names}"),
    ("gives to {names}", "gibt an {names}"),
    ("needs {names} to be empty", "braucht {names} leer"),
    ("{count} from {name}", "{count} von {name}"),
];
