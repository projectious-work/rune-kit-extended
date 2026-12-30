//! The texts of `model.drawing.fields`.

/// The German texts by the English ones.
pub(super) const GERMAN: super::Texts = &[
    (
        "Fields: {fields}, bits: {bits}",
        "Felder: {fields}, Bits: {bits}",
    ),
    (
        "Fields: {fields}, length varies",
        "Felder: {fields}, Länge veränderlich",
    ),
    ("reserved", "reserviert"),
    ("length varies", "Länge veränderlich"),
    ("{count} bits", "{count} Bit"),
    ("bit {from}", "Bit {from}"),
    (
        "bits {from} to {to}, {count} bits",
        "Bit {from} bis {to}, {count} Bit",
    ),
    ("value {value} ({hex})", "Wert {value} ({hex})"),
];
